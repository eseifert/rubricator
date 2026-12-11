// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `PhpLexer.get_tokens_unprocessed`.

use crate::Token;
use crate::engine::Cx;

/// A name that is one of PHP's builtin functions (`words[0]`, with Pygments'
/// default options) is a builtin.
pub(crate) fn functions(
    cx: &mut Cx<'_>,
    b: &[u8],
    base: usize,
    token: Token,
    start: usize,
    end: usize,
    words: &[&super::Words],
) {
    let functions = words.first().copied().unwrap_or(&super::Words::NONE);
    let token = if token == Token::NameOther && super::is_word(functions, b, start, end) {
        Token::NameBuiltin
    } else {
        token
    };
    super::keep(cx, base, token, start, end);
}
