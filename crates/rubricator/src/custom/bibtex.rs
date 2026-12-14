// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `BibTeXLexer`: the brace that opens an
//! entry, and the one that closes it, which is an error if it does not
//! match.

use super::{Call, Context as Shared};
use crate::Token;
use crate::engine::span;

/// The brace that opened the entry (Pygments keeps it in the context).
#[derive(Default)]
pub(crate) struct Context {
    opening: Option<u8>,
}

/// `open_brace_callback`.
pub(crate) fn open_brace(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    if let Shared::Bibtex(ctx) = &mut *c.ctx {
        ctx.opening = c.t.as_bytes().get(start).copied();
    }
    c.cx.push(Token::Punctuation, c.base + start, c.base + end);
    *c.pos = end;
}

/// `close_brace_callback`: an error if it does not close the brace that
/// opened the entry.
pub(crate) fn close_brace(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let closing = c.t.as_bytes().get(start).copied();
    let opening = if let Shared::Bibtex(ctx) = &mut *c.ctx {
        ctx.opening.take()
    } else {
        None
    };
    let token = match (opening, closing) {
        (Some(b'{'), Some(c)) if c != b'}' => Token::Error,
        (Some(b'('), Some(c)) if c != b')' => Token::Error,
        _ => Token::Punctuation,
    };
    c.cx.push(token, c.base + start, c.base + end);
    *c.pos = end;
}

/// The callback of this function's name (after `bibtex::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "open_brace" => Some(f(open_brace)),
        "close_brace" => Some(f(close_brace)),
        _ => None,
    }
}
