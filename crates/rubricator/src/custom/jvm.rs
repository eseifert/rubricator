// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `AspectJLexer.get_tokens_unprocessed`.

use std::ops::Range;

use crate::Token;
use crate::data::Grammar;
use crate::engine::Cx;

/// A label that is one of the inter-type declarations of `AspectJ`
/// (`words[0]`, as `parents:`) is a keyword and an operator (its last
/// character). (Its changes of names to keywords are remaps.)
pub(crate) fn aspectj(cx: &mut Cx<'_>, g: &Grammar, tokens: Vec<(Token, Range<usize>)>) {
    let inter_type = g.words.first();
    let source = cx.source();
    for (token, Range { start, end }) in tokens {
        let text = source.get(start..end).unwrap_or_default();
        match text.char_indices().last() {
            Some((last, _)) if token == Token::NameLabel && super::is_word(inter_type, text) => {
                cx.push(Token::Keyword, start, start + last);
                cx.push(Token::Operator, start + last, end);
            }
            _ => cx.push(token, start, end),
        }
    }
}
