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

/// A list of words of a lexer's Python code, with a hash table of them
/// that is built when compiling.
pub(crate) struct Words {
    pub(crate) list: &'static [&'static str],
    /// A power of two of slots, each 0 or 1 + the index of a word in `list`
    /// (in the slot of its hash or, probing, in one of the next ones).
    pub(crate) slots: &'static [u16],
}

/// The hash of a word: of its length and its first and last eight bytes.
const fn hash(text: &[u8]) -> u64 {
    let n = text.len();
    let k = if n < 8 { n } else { 8 };
    let (mut head, mut tail) = (0u64, 0u64);
    let mut i = 0;
    while i < k {
        // Evaluated when compiling, or within the text's length.
        #[allow(clippy::indexing_slicing)]
        {
            head |= (text[i] as u64) << (8 * i);
            tail |= (text[n - k + i] as u64) << (8 * i);
        }
        i += 1;
    }
    (head ^ tail.rotate_left(31) ^ n as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32
}

/// The slots of `Words` for a list of fewer than `u16::MAX` words, with
/// `N` (a power of two) more than the words.
// Evaluated when compiling: indexing out of bounds or a list too long would
// not build.
#[allow(clippy::indexing_slicing, clippy::panic)]
pub(crate) const fn word_slots<const N: usize>(list: &[&str]) -> [u16; N] {
    assert!(N.is_power_of_two() && list.len() < N && list.len() < u16::MAX as usize);
    let mut slots = [0; N];
    let mut w = 0;
    while w < list.len() {
        let mut i = hash(list[w].as_bytes()) as usize & (N - 1);
        while slots[i] != 0 {
            i = (i + 1) & (N - 1);
        }
        slots[i] = w as u16 + 1;
        w += 1;
    }
    slots
}

impl Words {
    /// No words.
    pub(crate) const NONE: Words = Words {
        list: &[],
        slots: &[0],
    };

    /// Whether the text is one of the words.
    fn contains(&self, text: &[u8]) -> bool {
        let mask = self.slots.len().wrapping_sub(1);
        let mut i = hash(text) as usize & mask;
        // At most as many probes as slots.
        for _ in 0..self.slots.len() {
            match self.slots.get(i) {
                Some(&slot) if slot != 0 => {
                    if self
                        .list
                        .get(usize::from(slot) - 1)
                        .is_some_and(|w| w.as_bytes() == text)
                    {
                        return true;
                    }
                }
                _ => return false,
            }
            i = (i + 1) & mask;
        }
        false
    }
}

/// Whether the text of `b` from `start` to `end` is one of `words`.
fn is_word(words: &Words, b: &[u8], start: usize, end: usize) -> bool {
    words.contains(b.get(start..end).unwrap_or_default())
}

/// Adds the token unchanged.
fn keep(cx: &mut Cx<'_>, base: usize, token: Token, start: usize, end: usize) {
    cx.out.push(token, base + start, base + end);
}

#[cfg(test)]
mod tests {
    use super::{Words, word_slots};

    const LIST: &[&str] = &["DIR", "FILE", "int8_t", "int16_t", "size_t", "u8", "u16"];
    static WORDS: Words = Words {
        list: LIST,
        slots: &word_slots::<16>(LIST),
    };

    #[test]
    fn words_are_found_and_others_not() {
        for word in LIST {
            assert!(WORDS.contains(word.as_bytes()), "{word}");
        }
        for other in ["", "D", "DIRS", "file", "int32_t", "size", "u", "u32", "ü"] {
            assert!(!WORDS.contains(other.as_bytes()), "{other}");
        }
        assert!(!Words::NONE.contains(b"DIR"));
    }

    #[test]
    fn a_full_table_ends_probing() {
        static FULL: Words = Words {
            list: &["a", "b", "c"],
            slots: &word_slots::<4>(&["a", "b", "c"]),
        };
        assert!(FULL.contains(b"c"));
        assert!(!FULL.contains(b"d"));
    }
}
