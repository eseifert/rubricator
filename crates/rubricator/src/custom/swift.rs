// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `SwiftLexer.get_tokens_unprocessed`.

use crate::Token;
use crate::engine::Cx;

/// A name or class name of Cocoa's interfaces, protocols and primitives
/// (`words[0]`) is a pseudo builtin.
pub(crate) fn cocoa(
    cx: &mut Cx<'_>,
    b: &[u8],
    base: usize,
    token: Token,
    start: usize,
    end: usize,
    words: &[&super::Words],
) {
    let cocoa = words.first().copied().unwrap_or(&super::Words::NONE);
    let token = if matches!(token, Token::Name | Token::NameClass)
        && super::is_word(cocoa, b, start, end)
    {
        Token::NameBuiltinPseudo
    } else {
        token
    };
    super::keep(cx, base, token, start, end);
}
