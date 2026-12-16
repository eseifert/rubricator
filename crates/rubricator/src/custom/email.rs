// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `EmailHeaderLexer`, which the e-mail lexer
//! gives the headers that MIME does not lex.

use super::Call;
use crate::Token;
use crate::engine::span;

/// `get_x_header_tokens`: an `X-` header's field (group 1) and value
/// (group 2), low-lighted, or with the option `highlight-X-header` as the
/// other headers are (the value lexed alone from `root` and `header`).
pub(crate) fn x_header(c: &mut Call<'_, '_>) {
    let highlight = c.cx.options.switch("highlight-X-header", false);
    let (field, value) = if highlight {
        (Token::NameTag, None)
    } else {
        (Token::CommentSpecial, Some(Token::CommentMultiline))
    };
    if let Some((a, e)) = span(c.s, 1) {
        c.cx.push(field, c.base + a, c.base + e);
    }
    let Some(range) = span(c.s, 2) else {
        return;
    };
    if let Some(token) = value {
        c.cx.push(token, c.base + range.0, c.base + range.1);
    } else {
        let stack: Vec<u16> = ["root", "header"]
            .iter()
            .filter_map(|s| c.g.state(s))
            .collect();
        c.cx.using_grammar(c.g, c.t, c.base, range, &stack);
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
