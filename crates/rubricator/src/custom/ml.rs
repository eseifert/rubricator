// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `SMLLexer`: identifiers that are reserved
//! words (the data's lists of words: `alphanumid_reserved`, then
//! `symbolicid_reserved`).

use super::Call;
use crate::Token;
use crate::engine::span;

/// Whether `text` is in the lexer's list of words `i`.
fn reserved(c: &Call<'_, '_>, i: usize, text: &[u8]) -> bool {
    c.g.words.get(i).is_some_and(|w| w.contains(text))
}

/// Group 1 of the match as `token` gives its type (from the reserved word
/// lists, alphanumeric and symbolic), and what follows: group 2 as
/// punctuation, if `rest`.
fn id(c: &mut Call<'_, '_>, token: fn(bool, bool) -> Token, rest: bool) {
    let Some((start, end)) = span(c.s, 1) else {
        return;
    };
    let text = c.t.as_bytes().get(start..end).unwrap_or_default();
    let found = token(reserved(c, 0, text), reserved(c, 1, text));
    c.cx.push(found, c.base + start, c.base + end);
    if rest && let Some((a, e)) = span(c.s, 2) {
        c.cx.push(Token::Punctuation, c.base + a, c.base + e);
    }
}

/// `id_callback`.
pub(crate) fn id_callback(c: &mut Call<'_, '_>) {
    id(
        c,
        |alpha, symbolic| {
            if alpha {
                Token::KeywordReserved
            } else if symbolic {
                Token::Punctuation
            } else {
                Token::Name
            }
        },
        false,
    );
}

/// `end_id_callback`.
pub(crate) fn end_id_callback(c: &mut Call<'_, '_>) {
    id(
        c,
        |alpha, symbolic| {
            if alpha || symbolic {
                Token::Error
            } else {
                Token::Name
            }
        },
        false,
    );
}

/// `long_id_callback`: a structure's name and its dot.
pub(crate) fn long_id_callback(c: &mut Call<'_, '_>) {
    id(
        c,
        |alpha, _| {
            if alpha {
                Token::Error
            } else {
                Token::NameNamespace
            }
        },
        true,
    );
}

/// The callback of this function's name (after `ml::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "id_callback" => Some(f(id_callback)),
        "end_id_callback" => Some(f(end_id_callback)),
        "long_id_callback" => Some(f(long_id_callback)),
        _ => None,
    }
}
