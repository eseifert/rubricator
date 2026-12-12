// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `LuaLexer.get_tokens_unprocessed`.

use crate::Token;
use crate::data::Grammar;
use crate::engine::Cx;

/// A builtin name that is not a function of Lua's standard modules
/// (`words[0]`, with Pygments' default options) is a name; if it has a dot,
/// it is a name, the dot (punctuation) and a name. (Pygments' rules make
/// builtin names of at most one dot; with more, Pygments fails, and this
/// splits at the first.)
pub(crate) fn functions(
    cx: &mut Cx<'_>,
    g: &Grammar,
    b: &[u8],
    base: usize,
    token: Token,
    start: usize,
    end: usize,
) {
    let functions = g.words.first();
    if token != Token::NameBuiltin || super::is_word(functions, b, start, end) {
        super::keep(cx, g, b, base, token, start, end);
        return;
    }
    let dot = b
        .get(start..end)
        .and_then(|text| text.iter().position(|&c| c == b'.'));
    match dot {
        Some(i) => {
            let dot = start + i;
            super::keep(cx, g, b, base, Token::Name, start, dot);
            super::keep(cx, g, b, base, Token::Punctuation, dot, dot + 1);
            super::keep(cx, g, b, base, Token::Name, dot + 1, end);
        }
        None => super::keep(cx, g, b, base, Token::Name, start, end),
    }
}
