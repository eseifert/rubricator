// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Highlights arbitrary text with a lexer (chosen by the first two bytes:
//! there are more than 256) and checks that the tokens, put together, are
//! the text as the lexers prepare it (line ends turned into `\n`, without
//! blank lines at the start and the end, but for the last line end after an
//! empty last token), and that the tokens as Pygments gives them are that
//! text with its line end, and joined as docutils joins them, the
//! highlighted tokens. Any panic, hang or excessive allocation is a bug.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rubricator::{Lexer, Token};

fuzz_target!(|data: &[u8]| {
    let Some(([a, b], rest)) = data.split_first_chunk() else {
        return;
    };
    let Ok(code) = std::str::from_utf8(rest) else {
        return;
    };
    let lexers: Vec<Lexer> = Lexer::all().collect();
    let lexer = lexers[usize::from(u16::from_le_bytes([*a, *b])) % lexers.len()];
    let highlighted = lexer.highlight(code);
    let mut joined = String::new();
    for (_, text) in highlighted.iter() {
        joined.push_str(text);
    }
    let code = code.strip_prefix('\u{feff}').unwrap_or(code);
    let prepared = code.replace("\r\n", "\n").replace('\r', "\n");
    // docutils removes the final line end from the last token only: after
    // an empty last token (an empty match at the end), it stays.
    let trimmed = prepared.trim_matches('\n');
    assert!(
        joined == trimmed || joined.strip_suffix('\n') == Some(trimmed),
        "{joined:?} is not {trimmed:?}"
    );

    let tokens = lexer.tokens(code);
    let mut whole = String::new();
    let mut merged: Vec<(Token, String)> = Vec::new();
    for (token, text) in tokens.iter() {
        whole.push_str(text);
        match merged.last_mut() {
            Some((last, joined)) if *last == token => joined.push_str(text),
            _ => merged.push((token, text.to_owned())),
        }
    }
    assert_eq!(whole.strip_suffix('\n'), Some(trimmed));
    if let Some((_, last)) = merged.last_mut() {
        if last.ends_with('\n') {
            last.pop();
        }
        if last.is_empty() {
            merged.pop();
        }
    }
    let want: Vec<(Token, String)> = highlighted
        .iter()
        .map(|(token, text)| (token, text.to_owned()))
        .collect();
    assert_eq!(merged, want);
});
