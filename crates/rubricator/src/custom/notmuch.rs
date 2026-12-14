// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `NotmuchLexer`: the content of a message's
//! part, lexed by the lexer Pygments guesses for it.

use super::{Call, is_space};
use crate::Token;
use crate::engine::span;

/// `_highlight_code` (without the option `body_lexer`): the content (group
/// 1), lexed by the lexer `guess_lexer` picks for it without the space
/// around it, if built; else plain text.
pub(crate) fn highlight_code(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 1) else {
        return;
    };
    let code = c.t.get(start..end).unwrap_or_default();
    let lexer =
        crate::analyse::guess(code.trim_matches(is_space)).and_then(crate::generated::by_alias);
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
