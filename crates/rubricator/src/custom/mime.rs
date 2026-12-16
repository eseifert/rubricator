// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `MIMELexer`: headers, of which `Content-Type`
//! and `Content-Transfer-Encoding` are lexed and remembered, and the body,
//! whose parts (between the boundaries of a multipart message) go to the
//! lexer of the content type.

use super::{Call, Context as Shared, is_space};
use crate::Token;
use crate::engine::span;
use crate::interp;
use crate::options::Options;

/// What the lexer keeps from the headers (Pygments keeps it in the lexer):
/// the content type, the boundary of a multipart message, and the content
/// transfer encoding; and how deep parts may still nest.
pub(crate) struct Context {
    content_type: String,
    boundary: Option<String>,
    encoding: Option<String>,
    /// Parts are lexed only if not 0, by a MIME lexer with one less (no
    /// limit if negative).
    levels: i64,
}

impl Context {
    /// The context a lex starts with: what the options say (the lexer's
    /// `Content_Type`, `Multipart-Boundary`, `Content_Transfer_Encoding`,
    /// `MIME-max-level`), else `text/plain` and no limit.
    pub(crate) fn new(options: &Options) -> Context {
        Context {
            content_type: options
                .text("Content_Type")
                .unwrap_or("text/plain")
                .to_owned(),
            boundary: options.text("Multipart-Boundary").map(str::to_owned),
            encoding: options.text("Content_Transfer_Encoding").map(str::to_owned),
            levels: options.int("MIME-max-level").unwrap_or(-1),
        }
    }
}

/// `get_header_tokens`: a header (group 1 its field, 2 space, 3 its
/// value). The value of `Content-Type` and `Content-Transfer-Encoding` is
/// lexed on its own from the state of the field's name (in lowercase), the
/// others are comments.
pub(crate) fn header(c: &mut Call<'_, '_>) {
    let (Some((start, end)), Some((field, colon)), Some((space, value)), Some((_, value_end))) =
        (span(c.s, 0), span(c.s, 1), span(c.s, 2), span(c.s, 3))
    else {
        return;
    };
    let name = c.t.get(field..colon).unwrap_or_default().to_lowercase();
    let state = match name.as_str() {
        "content-type" | "content-transfer-encoding" => c.g.state(&name),
        _ => None,
    };
    let Some(state) = state else {
        c.cx.push(Token::Comment, c.base + start, c.base + end);
        return;
    };
    // The field with its `:`.
    c.cx.push(Token::NameTag, c.base + field, c.base + colon + 1);
    c.cx.push(Token::Whitespace, c.base + space, c.base + value);
    let mut stack = vec![c.g.state("root").unwrap_or(0), state];
    let text = c.t.get(value..value_end).unwrap_or_default();
    interp::run(
        c.g,
        text,
        c.base + value,
        &mut 0,
        text.len(),
        &mut stack,
        c.ctx,
        c.cx,
    );
}

/// `store_content_type`: the content type (group 1: its type, 2, and
/// subtype, 3), after the space before it.
pub(crate) fn content_type(c: &mut Call<'_, '_>) {
    let (Some((start, _)), Some((a, e)), Some((kind, kind_end)), Some((sub, sub_end))) =
        (span(c.s, 0), span(c.s, 1), span(c.s, 2), span(c.s, 3))
    else {
        return;
    };
    if let Shared::Mime(ctx) = &mut *c.ctx {
        c.t.get(a..e)
            .unwrap_or_default()
            .clone_into(&mut ctx.content_type);
    }
    let base = c.base;
    c.cx.push(Token::Whitespace, base + start, base + a);
    c.cx.push(Token::NameLabel, base + kind, base + kind_end);
    c.cx.push(Token::StringDelimiter, base + kind_end, base + sub);
    c.cx.push(Token::NameLabel, base + sub, base + sub_end);
}

/// `get_content_type_subtokens`: a parameter of the content type (groups 1
/// to 5: `;`, space, name, `=`, value); a `boundary` is kept, without
/// quotes around it.
pub(crate) fn content_type_parameter(c: &mut Call<'_, '_>) {
    let base = c.base;
    for (i, token) in [
        (1, Token::Text),
        (2, Token::Whitespace),
        (3, Token::NameAttribute),
        (4, Token::Operator),
        (5, Token::String),
    ] {
        if let Some((a, e)) = span(c.s, i) {
            c.cx.push(token, base + a, base + e);
        }
    }
    let group = |i| {
        span(c.s, i)
            .and_then(|(a, e)| c.t.get(a..e))
            .unwrap_or_default()
    };
    if group(3).to_lowercase() == "boundary"
        && let Shared::Mime(ctx) = &mut *c.ctx
    {
        let value = group(5).trim_matches(is_space);
        // A lone `"` is quotes around nothing. (Pygments raises on an empty
        // value; it is an empty boundary here, which makes no parts.)
        let value = match value.strip_prefix('"').map(|v| v.strip_suffix('"')) {
            Some(Some(inner)) => inner,
            Some(None) if value == "\"" => "",
            _ => value,
        };
        ctx.boundary = Some(value.to_owned());
    }
}

/// `store_content_transfer_encoding`.
pub(crate) fn transfer_encoding(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    if let Shared::Mime(ctx) = &mut *c.ctx {
        ctx.encoding = Some(c.t.get(start..end).unwrap_or_default().to_lowercase());
    }
    c.cx.push(Token::NameConstant, c.base + start, c.base + end);
}

/// The end of a boundary line (`--BOUNDARY`, maybe `--`, and a line end) at
/// `at` in `body`, a line start. The comparison takes from the budget of
/// steps (a boundary may span folded lines).
fn boundary_end(c: &mut Call<'_, '_>, body: &str, at: usize, boundary: &str) -> Option<usize> {
    let rest = body.get(at..)?;
    c.cx.fuel = c.cx.fuel.saturating_sub(boundary.len().min(rest.len()));
    let after = rest.strip_prefix("--")?.strip_prefix(boundary)?;
    let end = at + 2 + boundary.len();
    if after.starts_with("--\n") {
        Some(end + 3)
    } else if after.starts_with('\n') {
        Some(end + 1)
    } else {
        None
    }
}

/// `get_body_tokens`: the body (the match, from the empty line after the
/// headers): its first line end, then, for a multipart message with a
/// boundary, the text before the first boundary, the parts between the
/// boundaries, the boundaries, and the text after the last (all of it as
/// text without a boundary line); else all of it as one part.
pub(crate) fn body(c: &mut Call<'_, '_>) {
    let Some((mut start, end)) = span(c.s, 0) else {
        return;
    };
    if c.t.as_bytes().get(start) == Some(&b'\n') {
        c.cx.push(Token::Whitespace, c.base + start, c.base + start + 1);
        start += 1;
    }
    let (multipart, boundary) = if let Shared::Mime(ctx) = &*c.ctx {
        (
            ctx.content_type.starts_with("multipart"),
            ctx.boundary.clone().filter(|b| !b.is_empty()),
        )
    } else {
        (false, None)
    };
    let Some(boundary) = boundary.filter(|_| multipart) else {
        part(c, start, end);
        return;
    };
    let t = c.t;
    let body = t.get(start..end).unwrap_or_default();
    // The boundaries at line starts, in order.
    let mut first = true;
    let mut part_start = 0;
    let mut line = 0;
    while line < body.len() {
        let next = body
            .get(line..)
            .and_then(|r| r.find('\n'))
            .map_or(body.len(), |i| line + i + 1);
        if let Some(e) = boundary_end(c, body, line, &boundary) {
            if first {
                // The text before the first boundary (even if empty).
                c.cx.push(Token::Text, c.base + start, c.base + start + line);
            } else {
                part(c, start + part_start, start + line);
            }
            c.cx.push(
                Token::StringDelimiter,
                c.base + start + line,
                c.base + start + e,
            );
            first = false;
            part_start = e;
            line = e;
        } else {
            line = next;
        }
    }
    // The text after the last boundary (all of it without one).
    if part_start < body.len() {
        c.cx.push(Token::Text, c.base + start + part_start, c.base + end);
    }
}

/// `get_bodypart_tokens`: a part (`start..end` of the text), lexed by the
/// lexer of the message's content type, unless it is blank, its transfer
/// encoding is not readable, parts may not nest deeper, or there is no
/// such lexer (built); then it is `Other`. A MIME lexer for it may nest
/// parts one level less deep.
fn part(c: &mut Call<'_, '_>, start: usize, end: usize) {
    let text = c.t.get(start..end).unwrap_or_default();
    let (lexer, levels) = if let Shared::Mime(ctx) = &*c.ctx {
        let readable = ctx
            .encoding
            .as_deref()
            .is_none_or(|e| e.is_empty() || ["8bit", "7bit", "quoted-printable"].contains(&e));
        let blank = text.trim_matches(is_space).is_empty();
        let lexer = (readable && !blank && !ctx.content_type.is_empty() && ctx.levels != 0)
            .then(|| crate::Lexer::for_mimetype(&ctx.content_type))
            .flatten();
        (lexer, ctx.levels)
    } else {
        (None, -1)
    };
    match lexer {
        // Pygments makes the lexer with its defaults, then sets it one
        // level less to nest; one less than no limit (negative) is none.
        Some(lexer) if levels > 0 && std::ptr::eq(lexer.0, &raw const crate::generated::MIME) => {
            let options = Options::new().with_int("MIME-max-level", levels - 1);
            c.cx.using_with(lexer.0, c.t, c.base, (start, end), &options);
        }
        Some(lexer) => c.cx.using(lexer.0, c.t, c.base, (start, end), &[]),
        None => c.cx.push(Token::Other, c.base + start, c.base + end),
    }
}

/// The callback of this function's name (after `mime::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "header" => Some(f(header)),
        "body" => Some(f(body)),
        "content_type" => Some(f(content_type)),
        "content_type_parameter" => Some(f(content_type_parameter)),
        "transfer_encoding" => Some(f(transfer_encoding)),
        _ => None,
    }
}
