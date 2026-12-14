// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `SlashLanguageLexer`, the lexer that Slash
//! templates delegate to.

use super::Call;
use crate::Token;
use crate::engine::span;

/// `right_angle_bracket`: a closing brace, which ends an interpolation
/// (`#{...}`) in a string: back in the string if the state below is one.
pub(crate) fn right_angle_bracket(c: &mut Call<'_, '_>) {
    let n = c.stack.len();
    if n > 1 && c.stack.get(n - 2).copied() == c.g.state("string") {
        c.stack.pop();
    }
    if let Some((start, end)) = span(c.s, 0) {
        c.cx.push(Token::StringInterpol, c.base + start, c.base + end);
        *c.pos = end;
    }
}

/// The callback of this function's name (after `slash::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "right_angle_bracket" => Some(f(right_angle_bracket)),
        _ => None,
    }
}
