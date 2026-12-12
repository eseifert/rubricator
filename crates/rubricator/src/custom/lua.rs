// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `LuaLexer.get_tokens_unprocessed` and
//! `LuauLexer.get_tokens_unprocessed`.

use std::ops::Range;

use crate::Token;
use crate::data::Grammar;
use crate::engine::Cx;

/// A builtin name that is not a function of Lua's standard modules
/// (`words[0]`, with Pygments' default options) is a name; if it has a dot,
/// it is a name, the dot (punctuation) and a name. (Pygments' rules make
/// builtin names of at most one dot; with more, Pygments fails, and this
/// splits at the first.)
pub(crate) fn functions(cx: &mut Cx<'_>, g: &Grammar, tokens: Vec<(Token, Range<usize>)>) {
    let functions = g.words.first();
    let source = cx.source();
    for (token, Range { start, end }) in tokens {
        if token != Token::NameBuiltin {
            cx.push(token, start, end);
            continue;
        }
        let text = source.get(start..end).unwrap_or_default();
        if super::is_word(functions, text) {
            cx.push(token, start, end);
            continue;
        }
        match text.find('.') {
            Some(i) => {
                let dot = start + i;
                cx.push(Token::Name, start, dot);
                cx.push(Token::Punctuation, dot, dot + 1);
                cx.push(Token::Name, dot + 1, end);
            }
            None => cx.push(Token::Name, start, end),
        }
    }
}

/// Pygments' `LuauLexer.get_tokens_unprocessed`: a name (`Name`, or
/// `Name.Other` before a call) splits at its dots; its longest start of
/// whole parts that is a builtin (`words[0]`) is a builtin name (and the
/// dot after it punctuation), the other parts variables (the last one a
/// function in a call) with the dots between them punctuation.
pub(crate) fn luau(cx: &mut Cx<'_>, g: &Grammar, tokens: Vec<(Token, Range<usize>)>) {
    let builtins = g.words.first();
    // Only starts as long as the longest builtin can be builtins (which
    // keeps this linear: Pygments tries every start).
    let longest = builtins.map_or(0, |w| w.list().iter().map(String::len).max().unwrap_or(0));
    let source = cx.source();
    let mut ends = Vec::new();
    for (token, Range { start, end }) in tokens {
        if token != Token::Name && token != Token::NameOther {
            cx.push(token, start, end);
            continue;
        }
        let text = source.get(start..end).unwrap_or_default();
        ends.clear();
        ends.extend(
            text.match_indices('.')
                .map(|(i, _)| i)
                .chain([text.len()])
                .take_while(|&i| i <= longest),
        );
        let builtin = ends
            .iter()
            .rev()
            .copied()
            .find(|&e| super::is_word(builtins, text.get(..e).unwrap_or_default()));
        let mut at = start;
        if let Some(e) = builtin {
            cx.push(Token::NameBuiltin, start, start + e);
            at = start + e;
            if at == end {
                continue;
            }
            cx.push(Token::Punctuation, at, at + 1);
            at += 1;
        }
        let last = if token == Token::Name {
            Token::NameVariable
        } else {
            Token::NameFunction
        };
        let rest = source.get(at..end).unwrap_or_default();
        let mut parts = rest.split('.').peekable();
        while let Some(part) = parts.next() {
            let part_end = at + part.len();
            if parts.peek().is_none() {
                cx.push(last, at, part_end);
            } else {
                cx.push(Token::NameVariable, at, part_end);
                cx.push(Token::Punctuation, part_end, part_end + 1);
            }
            at = part_end + 1;
        }
    }
}
