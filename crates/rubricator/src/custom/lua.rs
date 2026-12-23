// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `LuaLexer.get_tokens_unprocessed` and
//! `LuauLexer.get_tokens_unprocessed`.

use crate::Token;
use crate::custom::Words;

/// A builtin name that is not a function of Lua's standard modules
/// (`words[0]`, as the lexer's own options make it) is a name; if it has a dot,
/// it is a name, the dot (punctuation) and a name. (Pygments' rules make
/// builtin names of at most one dot; with more, Pygments fails, and this
/// splits at the first.)
pub(crate) fn functions(
    words: &[Words],
    _: &mut u32,
    token: Token,
    text: &str,
    parts: &mut Vec<(Token, usize)>,
) -> Option<Token> {
    if token != Token::NameBuiltin || super::is_word(words.first(), text) {
        return Some(token);
    }
    let Some(dot) = text.find('.') else {
        return Some(Token::Name);
    };
    parts.extend([
        (Token::Name, dot),
        (Token::Punctuation, 1),
        (Token::Name, text.len() - dot - 1),
    ]);
    None
}

/// Pygments' `LuauLexer.get_tokens_unprocessed`: a name (`Name`, or
/// `Name.Other` before a call) splits at its dots; its longest start of
/// whole parts that is a builtin (`words[0]`) is a builtin name (and the
/// dot after it punctuation), the other parts variables (the last one a
/// function in a call) with the dots between them punctuation.
#[cfg(feature = "lexers-scripting")]
pub(crate) fn luau(
    words: &[Words],
    _: &mut u32,
    token: Token,
    text: &str,
    parts: &mut Vec<(Token, usize)>,
) -> Option<Token> {
    if token != Token::Name && token != Token::NameOther {
        return Some(token);
    }
    let builtins = words.first();
    // Only starts as long as the longest builtin can be builtins, which
    // keeps this linear (Pygments limits their number of parts).
    let longest = builtins.map_or(0, Words::longest);
    let builtin = text
        .match_indices('.')
        .map(|(i, _)| i)
        .chain([text.len()])
        .take_while(|&i| i <= longest)
        .filter(|&e| super::is_word(builtins, text.get(..e).unwrap_or_default()))
        .last();
    let mut rest = text;
    if let Some(e) = builtin {
        parts.push((Token::NameBuiltin, e));
        if e == text.len() {
            return None;
        }
        parts.push((Token::Punctuation, 1));
        rest = text.get(e + 1..).unwrap_or_default();
    }
    let last = if token == Token::Name {
        Token::NameVariable
    } else {
        Token::NameFunction
    };
    let mut names = rest.split('.').peekable();
    while let Some(name) = names.next() {
        if names.peek().is_none() {
            parts.push((last, name.len()));
        } else {
            parts.extend([(Token::NameVariable, name.len()), (Token::Punctuation, 1)]);
        }
    }
    None
}
