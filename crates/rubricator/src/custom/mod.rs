// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! What Pygments' lexers do in Python beyond their rules, by hand, as the
//! override files (`grammars/NAME.override.toml`) name them: filters, which
//! the generated lexers call for each token of their rules (as the lexers'
//! own `get_tokens_unprocessed` change them) with the lists of words the
//! snapshots hold, callbacks, which get the groups of a rule's match, and
//! whole lexers in place of those Pygments writes in Python.

use std::ops::Range;

use crate::Token;
use crate::engine::{Cx, LexFn, Spliced};

#[cfg(any(feature = "c", feature = "cpp"))]
pub(crate) mod c_family;
#[cfg(feature = "json")]
pub(crate) mod json;
#[cfg(feature = "lua")]
pub(crate) mod lua;
#[cfg(feature = "make")]
pub(crate) mod make;
#[cfg(any(feature = "markdown", feature = "restructuredtext"))]
pub(crate) mod markup;
#[cfg(feature = "php")]
pub(crate) mod php;
#[cfg(feature = "ruby")]
pub(crate) mod ruby;
#[cfg(any(feature = "console", feature = "pycon"))]
pub(crate) mod sessions;
#[cfg(feature = "swift")]
pub(crate) mod swift;
#[cfg(feature = "yaml")]
pub(crate) mod yaml;

/// Python's `str.isspace()`.
fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

/// The ends of the lines of `text` as Python's `str.splitlines(True)` splits
/// it (after `\n`, `\r`, `\r\n`, `\v`, `\f`, `\x1c` to `\x1e`, `\x85`,
/// `\u2028` and `\u2029`).
fn line_ends(text: &str) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let mut end = i + c.len_utf8();
        match c {
            '\r' => {
                if let Some(&(_, '\n')) = chars.peek() {
                    chars.next();
                    end += 1;
                }
            }
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}'
            | '\u{2029}' => {}
            _ => continue,
        }
        ends.push(end);
    }
    if ends.last().copied().unwrap_or(0) < text.len() {
        ends.push(text.len());
    }
    ends
}

/// Lexes the spliced code with `lex` and adds its tokens and insertions (as
/// `do_insertions` puts them together); if that nests too deep, the code is
/// plain text.
fn splice_into(cx: &mut Cx<'_>, base: usize, code: &Spliced, lex: LexFn) {
    for (token, range) in splice(cx, code, lex) {
        cx.out.push(token, base + range.start, base + range.end);
    }
}

/// The tokens of the spliced code (by `lex`) and its insertions, in the text.
fn splice(cx: &mut Cx<'_>, code: &Spliced, lex: LexFn) -> Vec<(Token, Range<usize>)> {
    let found = cx
        .tokens_of(lex, &code.code)
        .unwrap_or_else(|| vec![(Token::Text, 0..code.code.len())]);
    code.splice(found)
}

/// `DelegatingLexer.get_tokens_unprocessed` on the tokens (in `t`) of the
/// language lexer: those of type `needle` go together to `root`, the
/// others in between, as they are.
fn delegated(
    cx: &mut Cx<'_>,
    t: &str,
    tokens: Vec<(Token, Range<usize>)>,
    needle: Token,
    root: LexFn,
) -> Vec<(Token, Range<usize>)> {
    let mut code = Spliced::default();
    for (token, range) in tokens {
        if token == needle {
            code.push(t, range.start, range.end);
        } else {
            code.insert(token, range.start, range.end);
        }
    }
    splice(cx, &code, root)
}

/// Pygments' `DelegatingLexer`: lexes `t` (at `base` in the code) with
/// `language`, and what it makes `needle` of with `root`.
pub(crate) fn delegate(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    root: LexFn,
    language: LexFn,
    needle: Token,
) {
    let Some(tokens) = cx.tokens_of(language, t) else {
        cx.out.push(Token::Text, base, base + t.len());
        return;
    };
    for (token, range) in delegated(cx, t, tokens, needle, root) {
        cx.out.push(token, base + range.start, base + range.end);
    }
}

/// Whether the text of `b` from `start` to `end` is one of `words` (sorted).
fn is_word(words: &[&str], b: &[u8], start: usize, end: usize) -> bool {
    let text = b.get(start..end).unwrap_or_default();
    words.binary_search_by(|w| w.as_bytes().cmp(text)).is_ok()
}

/// Adds the token unchanged.
fn keep(cx: &mut Cx<'_>, base: usize, token: Token, start: usize, end: usize) {
    cx.out.push(token, base + start, base + end);
}
