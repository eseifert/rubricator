// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `ArturoLexer`: strings annotated with a
//! language (`{!python ...}`), whose content that language's lexer lexes.

use super::Call;
use crate::Token;
use crate::engine::span;

/// `handle_annotated_strings`: the opening (group 1), `!` and the language
/// (2, 3), a space (4), the code (5), lexed by the language's lexer if it
/// is built and the option `handle_annotateds` is on (else a string), and
/// the closing (6).
pub(crate) fn annotated_string(c: &mut Call<'_, '_>) {
    let (t, base, s) = (c.t, c.base, c.s);
    let mut group = |i: usize, token: Token| {
        if let Some((a, e)) = span(s, i) {
            c.cx.push(token, base + a, base + e);
        }
    };
    group(1, Token::StringDouble);
    group(2, Token::StringInterpol);
    group(3, Token::StringInterpol);
    group(4, Token::Whitespace);
    if let Some((a, e)) = span(s, 5) {
        let lang =
            span(s, 3).and_then(|lang| super::block_lexer(c.cx, "handle_annotateds", t, lang));
        match lang {
            Some(lexer) => c.cx.using(lexer, t, base, (a, e), &[]),
            None => c.cx.push(Token::String, base + a, base + e),
        }
    }
    if let Some((a, e)) = span(s, 6) {
        c.cx.push(Token::StringDouble, base + a, base + e);
    }
}

/// The callback of this function's name (after `arturo::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "annotated_string" => Some(f(annotated_string)),
        _ => None,
    }
}
