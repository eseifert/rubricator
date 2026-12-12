// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `LuaLexer.get_tokens_unprocessed`.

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

