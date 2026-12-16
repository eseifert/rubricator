// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' PostgreSQL lexers (`language_callback`):
//! dollar-quoted strings, whose content is code in the language that a
//! `LANGUAGE` clause near them names.

use super::Call;
use crate::Token;
use crate::engine::{Info, span, word};

/// Whether `c` is a word character (Python's `\w`).
fn is_word(c: char) -> bool {
    word(Some(u32::from(c)), false)
}

/// `re.compile(r"\s+LANGUAGE\s+'?(\w+)'?", re.IGNORECASE)` at `at` of
/// `text`: the end of the match and the language's name, if it matches.
fn language_at(text: &str, at: usize) -> Option<(usize, &str)> {
    let rest = text.get(at..)?;
    let after_space = rest.trim_start_matches(super::is_space);
    if after_space.len() == rest.len() {
        return None;
    }
    let keyword = after_space.get(..8)?;
    if !keyword.eq_ignore_ascii_case("language") {
        return None;
    }
    let rest2 = after_space.get(8..)?;
    let after_space2 = rest2.trim_start_matches(super::is_space);
    if after_space2.len() == rest2.len() {
        return None;
    }
    let quoted = after_space2.starts_with('\'');
    let name_from = if quoted {
        after_space2.get(1..)?
    } else {
        after_space2
    };
    let name_len = name_from
        .find(|c: char| !is_word(c))
        .unwrap_or(name_from.len());
    if name_len == 0 {
        return None;
    }
    let name = name_from.get(..name_len)?;
    let mut end = text.len() - name_from.len() + name_len;
    if text.get(end..).is_some_and(|r| r.starts_with('\'')) {
        end += 1;
    }
    Some((end, name))
}

/// The last match of the language pattern in `text` (`finditer`).
fn last_language(text: &str) -> Option<&str> {
    let mut found = None;
    let mut at = 0;
    while at < text.len() {
        if let Some((end, name)) = language_at(text, at) {
            found = Some(name);
            at = end.max(at + 1);
        } else {
            at += text
                .get(at..)
                .and_then(|r| r.chars().next())
                .map_or(1, char::len_utf8);
        }
    }
    found
}

/// Whether `re.search(r'\bDO\b', text, re.IGNORECASE)` finds a match.
fn has_do(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    chars.windows(2).enumerate().any(|(i, pair)| {
        pair.iter()
            .zip(['d', 'o'])
            .all(|(c, want)| c.eq_ignore_ascii_case(&want))
            && (i == 0 || !chars.get(i - 1).copied().is_some_and(is_word))
            && !chars.get(i + 2).copied().is_some_and(is_word)
    })
}

/// `PostgresBase._get_lexer`: the lexer of a language's name (PostgreSQL's
/// for `sql`), also without a `pl` before it or a `u` after it, if built.
fn lexer_of(lang: &str) -> Option<&'static Info> {
    let by_name = |name: &str| crate::generated::by_alias(&name.to_lowercase());
    if lang.to_lowercase() == "sql" {
        return by_name("postgresql");
    }
    let mut tries = vec![lang];
    let without_pl = lang.strip_prefix("pl");
    let without_u = lang.strip_suffix('u');
    tries.extend(without_pl);
    tries.extend(without_u);
    if let Some(inner) = without_pl.and_then(|l| l.strip_suffix('u')) {
        tries.push(inner);
    }
    tries.into_iter().find_map(by_name)
}

/// The byte offsets of `n` characters after `at` in `text`, and before.
fn chars_after(text: &str, at: usize, n: usize) -> usize {
    let rest = text.get(at..).unwrap_or_default();
    at + rest.char_indices().nth(n).map_or(rest.len(), |(i, _)| i)
}

fn chars_before(text: &str, at: usize, n: usize) -> usize {
    let head = text.get(..at).unwrap_or_default();
    head.char_indices().rev().nth(n - 1).map_or(0, |(i, _)| i)
}

/// `language_callback`: a dollar-quoted string (groups 1 to 3: `$`, tag,
/// `$`; 4 the content; 5 to 7 the closing ones). The content is lexed by the
/// lexer of the language that a `LANGUAGE` clause names in the 100
/// characters after the string, else the last one in the 100 before it, or
/// PL/pgSQL after a `DO` in the 25 before it; else it is a string.
pub(crate) fn language(c: &mut Call<'_, '_>) {
    let t = c.t;
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let after = t.get(end..chars_after(t, end, 100)).unwrap_or_default();
    let before = |n| t.get(chars_before(t, start, n)..start).unwrap_or_default();
    let lexer = match language_at(after, 0) {
        Some((_, name)) => lexer_of(name),
        None => match last_language(before(100)) {
            Some(name) => lexer_of(name),
            None => has_do(before(25)).then(|| lexer_of("plpgsql")).flatten(),
        },
    };
    group(c, 1, Token::String);
    group(c, 2, Token::StringDelimiter);
    group(c, 3, Token::String);
    if let Some((a, e)) = span(c.s, 4) {
        match lexer {
            // `get_lexer_by_name(name, **self.options)`.
            Some(lexer) => c.cx.using_with_options(lexer, t, c.base, (a, e), &[]),
            None => c.cx.push(Token::String, c.base + a, c.base + e),
        }
    }
    group(c, 5, Token::String);
    group(c, 6, Token::StringDelimiter);
    group(c, 7, Token::String);
}

/// The token of group `i`, as Pygments yields it (even if empty).
fn group(c: &mut Call<'_, '_>, i: usize, token: Token) {
    if let Some((a, e)) = span(c.s, i) {
        c.cx.push(token, c.base + a, c.base + e);
    }
}

/// The callback of this function's name (after `sql::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "language" => Some(f(language)),
        _ => None,
    }
}
