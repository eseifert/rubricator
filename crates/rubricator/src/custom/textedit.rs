// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `VimLexer.get_tokens_unprocessed`.

use crate::Token;
use crate::custom::Words;

/// A word (`Name.Other`) that abbreviates one of Vim's commands
/// (`words[0]`) is a keyword, one that abbreviates an option or an
/// autocommand event (`words[1]`, `words[2]`) a builtin name, any other
/// plain text.
#[allow(clippy::unnecessary_wraps)] // The signature of a filter.
pub(crate) fn vim(
    words: &[Words],
    _: &mut u32,
    token: Token,
    text: &str,
    _: &mut Vec<(Token, usize)>,
) -> Option<Token> {
    if token != Token::NameOther {
        return Some(token);
    }
    Some(if abbreviates(words.first(), text) {
        Token::Keyword
    } else if abbreviates(words.get(1), text) || abbreviates(words.get(2), text) {
        Token::NameBuiltin
    } else {
        Token::Text
    })
}

/// Pygments' `VimLexer.is_in`: whether `w` abbreviates one of the words of
/// the list (each its shortest abbreviation and the word, with a space
/// between them, sorted as pairs) next to where it would be in it, that is
/// starts with its shortest abbreviation and starts the word.
fn abbreviates(list: Option<&Words>, w: &str) -> bool {
    let Some(list) = list else {
        return false;
    };
    let entries = list.list();
    let p = entries.partition_point(|e| pair(e).0 < w);
    let fits = |e: &String| {
        let (short, word) = pair(e);
        w.starts_with(short) && word.starts_with(w)
    };
    p.checked_sub(1)
        .and_then(|before| entries.get(before))
        .is_some_and(fits)
        || entries.get(p).is_some_and(fits)
}

/// The abbreviation and the word of an entry of a list.
fn pair(entry: &str) -> (&str, &str) {
    entry.split_once(' ').unwrap_or((entry, entry))
}

#[cfg(test)]
mod tests {
    use super::{Words, abbreviates};

    #[test]
    fn abbreviations_between_the_shortest_and_the_whole_word() {
        let list = Words::new(
            ["a a", "ab abbreviate", "abc abclear", "fu function"]
                .map(str::to_owned)
                .to_vec(),
        );
        for word in [
            "a",
            "ab",
            "abb",
            "abbrev",
            "abbreviate",
            "abc",
            "abcl",
            "fu",
            "func",
        ] {
            assert!(abbreviates(Some(&list), word), "{word}");
        }
        for word in ["", "abbreviates", "abcx", "f", "functions", "x", "zz"] {
            assert!(!abbreviates(Some(&list), word), "{word}");
        }
        assert!(!abbreviates(None, "a"));
    }
}
