// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `Modula2Lexer.get_tokens_unprocessed` (with the default
//! options).

use std::ops::Range;

use crate::Token;
use crate::data::Grammar;
use crate::engine::Cx;

/// Pygments' dialects, in its order (the lists of words of each follow
/// each other in it).
const DIALECTS: [&str; 9] = [
    "unknown",
    "m2pim",
    "m2iso",
    "m2r10",
    "objm2",
    "m2iso+aglet",
    "m2pim+gm2",
    "m2iso+p1",
    "m2iso+xds",
];

/// The lists of words of each dialect, in their order.
const LISTS: usize = 10;
const REJECT: usize = 0;

/// The types of names in the lists after the lexemes to reject (reserved
/// words, builtins, pseudo-builtins, ADTs, modules, types, procedures,
/// variables, constants), the first list a name is in giving its type.
const NAMES: [Token; 9] = [
    Token::KeywordReserved,
    Token::NameBuiltin,
    Token::NameBuiltinPseudo,
    Token::NameBuiltinPseudo,
    Token::NameNamespace,
    Token::NameClass,
    Token::NameFunction,
    Token::NameVariable,
    Token::NameConstant,
];

/// Names get their types from the dialect's lists, lexemes it rejects are
/// errors, and so are numbers and comments it does not have; the first
/// special comment that names a dialect (`(*!m2pim*)`) sets it.
pub(crate) fn modula2(cx: &mut Cx<'_>, g: &Grammar, tokens: Vec<(Token, Range<usize>)>) {
    let source = cx.source();
    let mut dialect = 0;
    let mut set_by_tag = false;
    for (token, Range { start, end }) in tokens {
        let text = source.get(start..end).unwrap_or_default();
        if !set_by_tag
            && token == Token::CommentSpecial
            && let Some(d) = tag(text)
        {
            dialect = d;
            set_by_tag = true;
        }
        let name = DIALECTS.get(dialect).copied().unwrap_or_default();
        let list = |i: usize| g.words.get(dialect * LISTS + i);
        let new = if token == Token::Name {
            NAMES
                .iter()
                .enumerate()
                .find(|&(i, _)| super::is_word(list(REJECT + 1 + i), text))
                .map_or(token, |(_, &t)| t)
        } else if token.is_in("literal.number") {
            number(name, token, text)
        } else if token.is_in("comment") {
            comment(name, token, text)
        } else if super::is_word(list(REJECT), text) {
            Token::Error
        } else {
            token
        };
        cx.push(new, start, end);
    }
}

/// The dialect a special comment names (`(*!m2pim*)`), if it names one but
/// the unknown dialect.
fn tag(text: &str) -> Option<usize> {
    let indicator = text.strip_prefix("(*!")?.strip_suffix("*)")?;
    if text.len() <= 5 {
        return None;
    }
    DIALECTS
        .iter()
        .skip(1)
        .position(|&d| d == indicator)
        .map(|i| i + 1)
}

/// The type of a number in the dialect.
fn number(dialect: &str, token: Token, text: &str) -> Token {
    let modern = matches!(dialect, "m2r10" | "objm2");
    if dialect != "unknown" && !modern {
        let prefix = text.chars().take(2).collect::<String>();
        if text.contains('\'') || matches!(prefix.as_str(), "0b" | "0x" | "0u") {
            return Token::Error;
        }
    } else if modern
        && (token == Token::NumberOct
            || token == Token::NumberHex && text.contains('H')
            || token == Token::NumberFloat && text.contains('E'))
    {
        return Token::Error;
    }
    token
}

/// The type of a comment in the dialect.
fn comment(dialect: &str, token: Token, text: &str) -> Token {
    let pim = dialect.starts_with("m2pim");
    let single = token == Token::CommentSingle && !matches!(dialect, "unknown" | "m2r10" | "objm2");
    let iso_pragma = token == Token::CommentPreproc && text.starts_with("<*") && pim;
    if single || iso_pragma {
        Token::Error
    } else if token == Token::CommentPreproc
        && text.starts_with("(*$")
        && dialect != "unknown"
        && !pim
    {
        Token::CommentMultiline
    } else {
        token
    }
}
