// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `EmailHeaderLexer`, which the e-mail lexer
//! gives the headers that MIME does not lex.

use super::Call;
use crate::Token;
use crate::engine::span;

/// `get_x_header_tokens` (without the option `highlight-X-header`): an
/// `X-` header's field (group 1) and value (group 2), low-lighted.
pub(crate) fn x_header(c: &mut Call<'_, '_>) {
    if let Some((a, e)) = span(c.s, 1) {
        c.cx.push(Token::CommentSpecial, c.base + a, c.base + e);
    }
    if let Some((a, e)) = span(c.s, 2) {
        c.cx.push(Token::CommentMultiline, c.base + a, c.base + e);
    }
}

/// The callback of this function's name (after `email::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "x_header" => Some(f(x_header)),
        _ => None,
    }
}
