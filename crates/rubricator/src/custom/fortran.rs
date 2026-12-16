// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `FortranFixedLexer`: the code of a line,
//! lexed as free-form Fortran.

use super::Call;
use crate::generated::FORTRAN;

/// `_lex_fortran`: the match and a line end, lexed by the Fortran lexer,
/// without the line end and without empty tokens.
pub(crate) fn lex_fortran(c: &mut Call<'_, '_>) {
    let Some((start, end)) = crate::engine::span(c.s, 0) else {
        return;
    };
    let mut code = c.t.get(start..end).unwrap_or_default().to_owned();
    code.push('\n');
    // Pygments makes it with its defaults.
    let Some(tokens) =
        c.cx.with_default_options(|cx| cx.tokens_of(&FORTRAN, &code, &[]))
    else {
        c.cx.push(crate::Token::Text, c.base + start, c.base + end);
        return;
    };
    let len = end - start;
    for (token, range) in tokens.ranges() {
        let (a, e) = (range.start.min(len), range.end.min(len));
        if a < e {
            c.cx.push(token, c.base + start + a, c.base + start + e);
        }
    }
}

/// The callback of this function's name (after `fortran::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "lex_fortran" => Some(f(lex_fortran)),
        _ => None,
    }
}
