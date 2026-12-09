// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! What Pygments' lexers do in Python beyond their rules, by hand, as the
//! override files (`grammars/NAME.override.toml`) name them: filters, which
//! the generated lexers call for each token of their rules (as the lexers'
//! own `get_tokens_unprocessed` change them) with the lists of words the
//! snapshots hold, callbacks, which get the groups of a rule's match, and
//! whole lexers in place of those Pygments writes in Python.

use crate::Token;
use crate::engine::Cx;

#[cfg(any(feature = "c", feature = "cpp"))]
pub(crate) mod c_family;
#[cfg(feature = "json")]
pub(crate) mod json;
#[cfg(feature = "lua")]
pub(crate) mod lua;
#[cfg(any(feature = "markdown", feature = "restructuredtext"))]
pub(crate) mod markup;
#[cfg(feature = "php")]
pub(crate) mod php;
#[cfg(feature = "swift")]
pub(crate) mod swift;

/// Whether the text of `b` from `start` to `end` is one of `words` (sorted).
fn is_word(words: &[&str], b: &[u8], start: usize, end: usize) -> bool {
    let text = b.get(start..end).unwrap_or_default();
    words.binary_search_by(|w| w.as_bytes().cmp(text)).is_ok()
}

/// Adds the token unchanged.
fn keep(cx: &mut Cx<'_>, base: usize, token: Token, start: usize, end: usize) {
    cx.out.push(token, base + start, base + end);
}
