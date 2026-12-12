// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `XsltLexer.get_tokens_unprocessed`.

use std::ops::Range;

use crate::Token;
use crate::data::Grammar;
use crate::engine::Cx;

/// A tag whose name after `<xsl:` or `</xsl:` (up to a `>`, as Pygments'
/// `</?xsl:([^>]*)/?>?` takes it) is one of XSLT's elements (`words[0]`)
/// is a keyword.
pub(crate) fn xslt(cx: &mut Cx<'_>, g: &Grammar, tokens: Vec<(Token, Range<usize>)>) {
    let keywords = g.words.first();
    let source = cx.source();
    for (token, Range { start, end }) in tokens {
        let text = source.get(start..end).unwrap_or_default();
        let element = text
            .strip_prefix('<')
            .map(|t| t.strip_prefix('/').unwrap_or(t))
            .and_then(|t| t.strip_prefix("xsl:"))
            .and_then(|t| t.split('>').next());
        let token = match element {
            Some(element) if token == Token::NameTag && super::is_word(keywords, element) => {
                Token::Keyword
            }
            _ => token,
        };
        cx.push(token, start, end);
    }
}
