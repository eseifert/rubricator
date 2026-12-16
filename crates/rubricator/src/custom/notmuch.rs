// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `NotmuchLexer`: the content of a message's
//! part, lexed by the lexer its option names or Pygments guesses.

use super::{Call, is_space};
use crate::Token;
use crate::engine::span;
use crate::generated::by_alias;

/// `_highlight_code`: the content (group 1), lexed by the lexer the option
/// `body_lexer` names, else by the lexer `guess_lexer` picks for it
/// without the space around it, if built; else plain text.
pub(crate) fn highlight_code(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 1) else {
        return;
    };
    let code = c.t.get(start..end).unwrap_or_default();
    let named = c.cx.options.text("body_lexer");
    let lexer = match named.filter(|name| !name.is_empty()) {
        Some(name) => by_alias(&name.to_lowercase()),
        None => crate::analyse::guess(code.trim_matches(is_space)).and_then(by_alias),
    };
    match lexer {
        Some(lexer) => c.cx.using(lexer, c.t, c.base, (start, end), &[]),
        None => c.cx.push(Token::Text, c.base + start, c.base + end),
    }
}

/// The callback of this function's name (after `notmuch::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "highlight_code" => Some(f(highlight_code)),
        _ => None,
    }
}
