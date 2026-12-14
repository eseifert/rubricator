// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' REBOL and Red lexers: the type of a word is
//! that of the first of a chain of patterns that matches it (`re.match`);
//! the data has the patterns, in order (`word_1`, `word_2`, ...).

use super::Call;
use crate::Token;
use crate::engine::span;

/// The names of the patterns of a chain, in order.
const PATTERNS: [&str; 15] = [
    "word_1", "word_2", "word_3", "word_4", "word_5", "word_6", "word_7", "word_8", "word_9",
    "word_10", "word_11", "word_12", "word_13", "word_14", "word_15",
];

/// The word (the match): the token of the first pattern of the chain that
/// matches it, else `other`.
fn word(c: &mut Call<'_, '_>, chain: &[Token], other: Token) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let word = c.t.as_bytes().get(start..end).unwrap_or_default();
    let g = c.g;
    let token = chain
        .iter()
        .zip(PATTERNS)
        .find(|&(_, name)| {
            g.pattern(name)
                .is_some_and(|p| crate::interp::pattern(g, p, word, 0, c.cx, &mut []).is_some())
        })
        .map_or(other, |(&token, _)| token);
    c.cx.push(token, c.base + start, c.base + end);
}

/// `RebolLexer.word_callback`.
pub(crate) fn rebol_word(c: &mut Call<'_, '_>) {
    word(
        c,
        &[
            Token::GenericSubheading,
            Token::NameBuiltin,
            Token::NameFunction,
            Token::KeywordNamespace,
            Token::NameException,
            Token::GenericHeading,
            Token::Keyword,
            Token::Operator,
            Token::Keyword,
            Token::KeywordType,
            Token::NameVariableInstance,
            Token::NameLabel,
            Token::NameDecorator,
        ],
        Token::NameVariable,
    );
}

/// `RedLexer.word_callback`.
pub(crate) fn red_word(c: &mut Call<'_, '_>) {
    word(
        c,
        &[
            Token::GenericSubheading,
            Token::NameBuiltin,
            Token::NameFunction,
            Token::NameBuiltinPseudo,
            Token::KeywordNamespace,
            Token::NameException,
            Token::Keyword,
            Token::KeywordNamespace,
            Token::Keyword,
            Token::Operator,
            Token::KeywordType,
            Token::NameVariableInstance,
            Token::NameLabel,
            Token::NameDecorator,
            Token::GenericSubheading,
        ],
        Token::NameVariable,
    );
}

/// The callback of this function's name (after `rebol::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "rebol_word" => Some(f(rebol_word)),
        "red_word" => Some(f(red_word)),
        _ => None,
    }
}
