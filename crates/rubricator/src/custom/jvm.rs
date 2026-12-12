// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `AspectJLexer.get_tokens_unprocessed`.

use crate::Token;
use crate::custom::Words;

/// A label that is one of the inter-type declarations of `AspectJ`
/// (`words[0]`, as `parents:`) is a keyword and an operator (its last
/// character). (Its changes of names to keywords are remaps.)
pub(crate) fn aspectj(
    words: &[Words],
    _: &mut u32,
    token: Token,
    text: &str,
    parts: &mut Vec<(Token, usize)>,
) -> Option<Token> {
    if token != Token::NameLabel || !super::is_word(words.first(), text) {
        return Some(token);
    }
    let (last, _) = text.char_indices().last()?;
    parts.extend([(Token::Keyword, last), (Token::Operator, text.len() - last)]);
    None
}
