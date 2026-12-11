// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `CFamilyLexer.get_tokens_unprocessed` (C and C++).

use crate::Token;
use crate::engine::Cx;

/// A name that is a type of the standard library, C99, C11's atomics or
/// Linux (`words[0]`, with Pygments' default options) is a type.
pub(crate) fn types(
    cx: &mut Cx<'_>,
    b: &[u8],
    base: usize,
    token: Token,
    start: usize,
    end: usize,
    words: &[&super::Words],
) {
    let types = words.first().copied().unwrap_or(&super::Words::NONE);
    let token = if token == Token::Name && super::is_word(types, b, start, end) {
        Token::KeywordType
    } else {
        token
    };
    super::keep(cx, base, token, start, end);
}
