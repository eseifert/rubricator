// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `LuaLexer.get_tokens_unprocessed`.

use crate::Token;
use crate::engine::Cx;

/// A builtin name that is not a function of Lua's standard modules
/// (`words[0]`, with Pygments' default options) is a name; if it has a dot,
/// it is a name, the dot (punctuation) and a name. (Pygments' rules make
/// builtin names of at most one dot; with more, Pygments fails, and this
/// splits at the first.)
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
    if token != Token::NameBuiltin || super::is_word(functions, b, start, end) {
        super::keep(cx, base, token, start, end);
        return;
    }
    let dot = b
        .get(start..end)
        .and_then(|text| text.iter().position(|&c| c == b'.'));
    match dot {
        Some(i) => {
            let dot = start + i;
            cx.out.push(Token::Name, base + start, base + dot);
            cx.out.push(Token::Punctuation, base + dot, base + dot + 1);
            cx.out.push(Token::Name, base + dot + 1, base + end);
        }
        None => cx.out.push(Token::Name, base + start, base + end),
    }
}
