// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `Dasm16Lexer`: identifiers that are registers.

use super::Call;
use crate::Token;
use crate::engine::span;

/// `guess_identifier`: a variable if the identifier, in uppercase, is a
/// register (the data's list of words), else a label.
pub(crate) fn guess_identifier(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let upper = c.t.get(start..end).unwrap_or_default().to_uppercase();
    let register =
        c.g.words
            .first()
            .is_some_and(|w| w.contains(upper.as_bytes()));
    let token = if register {
        Token::NameVariable
    } else {
        Token::NameLabel
    };
    c.cx.push(token, c.base + start, c.base + end);
}

/// The callback of this function's name (after `asm::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "guess_identifier" => Some(f(guess_identifier)),
        _ => None,
    }
}
