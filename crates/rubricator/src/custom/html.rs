// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `XsltLexer.get_tokens_unprocessed`.

use crate::Token;
use crate::custom::Words;

/// A tag whose name after `<xsl:` or `</xsl:` (up to a `>`, as Pygments'
/// `</?xsl:([^>]*)/?>?` takes it) is one of XSLT's elements (`words[0]`)
/// is a keyword.
#[allow(clippy::unnecessary_wraps)] // The signature of a filter.
pub(crate) fn xslt(
    words: &[Words],
    _: &mut u32,
    token: Token,
    text: &str,
    _: &mut Vec<(Token, usize)>,
) -> Option<Token> {
    if token != Token::NameTag {
        return Some(token);
    }
    let element = text
        .strip_prefix('<')
        .map(|t| t.strip_prefix('/').unwrap_or(t))
        .and_then(|t| t.strip_prefix("xsl:"))
        .and_then(|t| t.split('>').next());
    match element {
        Some(element) if super::is_word(words.first(), element) => Some(Token::Keyword),
        _ => Some(token),
    }
}
