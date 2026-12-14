// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `SnowballLexer`: strings, whose escapes start
//! and end with the characters that `stringescapes` sets (`'` until then).

use super::{Call, Context as Shared};
use crate::Token;
use crate::engine::span;

/// The characters that start and end escapes in strings (Pygments keeps
/// them in the lexer, and resets them for each text).
pub(crate) struct Context {
    start: char,
    end: char,
}

impl Default for Context {
    fn default() -> Self {
        Context {
            start: '\'',
            end: '\'',
        }
    }
}

/// `_stringescapes`: `stringescapes` and its two characters (groups 3 and
/// 5), which it keeps; the groups as `bygroups` gives them.
pub(crate) fn stringescapes(c: &mut Call<'_, '_>) {
    let char_of = |i| {
        span(c.s, i)
            .and_then(|(a, e)| c.t.get(a..e))
            .and_then(|s| s.chars().next())
    };
    if let (Shared::Snowball(ctx), Some(start), Some(end)) = (&mut *c.ctx, char_of(3), char_of(5)) {
        ctx.start = start;
        ctx.end = end;
    }
    for (i, token) in [
        (1, Token::KeywordReserved),
        (2, Token::Whitespace),
        (3, Token::StringEscape),
        (4, Token::Whitespace),
        (5, Token::StringEscape),
    ] {
        if let Some((a, e)) = span(c.s, i)
            && a < e
        {
            c.cx.push(token, c.base + a, c.base + e);
        }
    }
    if let Some((_, end)) = span(c.s, 0) {
        *c.pos = end;
    }
}

/// Python's `re.match(r'([^X]*)(.)', text, pos)`: the end of group 1 and
/// of group 2 (a character other than a line end), if it matches.
fn upto(text: &str, pos: usize, x: char) -> Option<(usize, usize)> {
    let rest = text.get(pos..)?;
    if let Some(i) = rest.find(x).filter(|_| x != '\n') {
        return Some((pos + i, pos + i + x.len_utf8()));
    }
    // To the end; then back to the last character that is no line end.
    let (i, c) = rest.char_indices().rev().find(|&(_, c)| c != '\n')?;
    Some((pos + i, pos + i + c.len_utf8()))
}

/// `_string(do_string_first)`: a string up to its end or an escape (the
/// match, which ends in `'`): its text, escapes, and the `'` that ends it
/// (then the state is popped), or an escape that goes on past the match
/// (then the state is `escape`).
pub(crate) fn string(c: &mut Call<'_, '_>) {
    let mut do_string = c.flag(0);
    let Some((s, e)) = span(c.s, 0) else {
        return;
    };
    let (start, end) = if let Shared::Snowball(ctx) = &*c.ctx {
        (ctx.start, ctx.end)
    } else {
        ('\'', '\'')
    };
    let text = c.t.get(s..e).unwrap_or_default();
    let base = c.base + s;
    let mut pos = 0;
    let mut last = 0;
    while pos < text.len() {
        if do_string {
            let Some((g1, g2)) = upto(text, pos, start) else {
                break;
            };
            c.cx.push(Token::StringSingle, base + pos, base + g1);
            last = g2;
            if text.get(g1..g2) == Some("'") {
                c.cx.push(Token::StringSingle, base + g1, base + g2);
                c.stack.pop();
                break;
            }
            c.cx.push(Token::StringEscape, base + g1, base + g2);
            pos = g2;
        }
        let Some((g1, g2)) = upto(text, pos, end) else {
            break;
        };
        c.cx.push(Token::StringEscape, base + pos, base + g2);
        last = g2;
        if text.get(g1..).and_then(|r| r.chars().next()) != Some(end) {
            if let (Some(top), Some(escape)) = (c.stack.last_mut(), c.g.state("escape")) {
                *top = escape;
            }
            break;
        }
        pos = g2;
        do_string = true;
    }
    *c.pos = s + last;
}

/// The callback of this function's name (after `snowball::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "string" => Some(f(string)),
        "stringescapes" => Some(f(stringescapes)),
        _ => None,
    }
}
