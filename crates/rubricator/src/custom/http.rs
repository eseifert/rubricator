// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `HttpLexer`: headers, of which it keeps the
//! content type, and the content, which goes to the lexer of that type.

use super::{Call, Context as Shared, is_space};
use crate::Token;
use crate::engine::span;

/// The content type of the message (Pygments keeps it in the lexer, and
/// resets it for each text).
#[derive(Default)]
pub(crate) struct Context {
    content_type: Option<String>,
}

/// `header_callback`: a header (groups 1 to 6: name, space, `:`, space,
/// value, line end); the value of `Content-Type`, up to a `;`, is kept.
pub(crate) fn header(c: &mut Call<'_, '_>) {
    let group = |i| {
        span(c.s, i)
            .and_then(|(a, e)| c.t.get(a..e))
            .unwrap_or_default()
    };
    if group(1).to_lowercase() == "content-type"
        && let Shared::Http(ctx) = &mut *c.ctx
    {
        let value = group(5).trim_matches(is_space);
        let value = value
            .split(';')
            .next()
            .unwrap_or_default()
            .trim_matches(is_space);
        ctx.content_type = Some(value.to_owned());
    }
    for (i, token) in [
        (1, Token::NameAttribute),
        (2, Token::Text),
        (3, Token::Operator),
        (4, Token::Text),
        (5, Token::Literal),
        (6, Token::Text),
    ] {
        if let Some((a, e)) = span(c.s, i) {
            c.cx.push(token, c.base + a, c.base + e);
        }
    }
}

/// `continuous_header_callback`: a folded line of a header's value.
pub(crate) fn continuous_header(c: &mut Call<'_, '_>) {
    for (i, token) in [(1, Token::Text), (2, Token::Literal), (3, Token::Text)] {
        if let Some((a, e)) = span(c.s, i) {
            c.cx.push(token, c.base + a, c.base + e);
        }
    }
}

/// The general type of a content type with a suffix (`application/xml` of
/// `application/calendar+xml`), as `re.sub(r'^(.*)/.*\+(.*)$', r'\1/\2',
/// content_type)` makes it.
fn general_type(content_type: &str) -> String {
    let plus = content_type.rfind('+');
    let slash = plus.and_then(|p| content_type.get(..p)?.rfind('/'));
    match (slash, plus) {
        (Some(s), Some(p)) if !content_type.contains('\n') => format!(
            "{}/{}",
            content_type.get(..s).unwrap_or_default(),
            content_type.get(p + 1..).unwrap_or_default()
        ),
        _ => content_type.to_owned(),
    }
}

/// `content_callback`: the content (the match), lexed by the lexer of the
/// content type (or of its general type), if built, else text.
pub(crate) fn content(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let content_type = if let Shared::Http(ctx) = &*c.ctx {
        ctx.content_type.clone().filter(|t| !t.is_empty())
    } else {
        None
    };
    if let Some(content_type) = content_type {
        let mut types = vec![content_type.clone()];
        if content_type.contains('+') {
            types.push(general_type(&content_type));
        }
        if let Some(lexer) = types.iter().find_map(|t| crate::Lexer::for_mimetype(t)) {
            c.cx.using(lexer.0, c.t, c.base, (start, end), &[]);
            return;
        }
    }
    c.cx.push(Token::Text, c.base + start, c.base + end);
}

/// The callback of this function's name (after `http::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "header" => Some(f(header)),
        "continuous_header" => Some(f(continuous_header)),
        "content" => Some(f(content)),
        _ => None,
    }
}
