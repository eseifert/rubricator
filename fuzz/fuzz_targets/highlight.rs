// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Highlights arbitrary text with a lexer (chosen by the first byte) and checks that the tokens,
//! put together, are the text as the lexers prepare it (line ends turned
//! into `\n`, without blank lines at the start and the end, but for the
//! last line end after an empty last token). Any panic,
//! hang or excessive allocation is a bug.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rubricator::Lexer;

fuzz_target!(|data: &[u8]| {
    let Some((&first, rest)) = data.split_first() else {
        return;
    };
    let Ok(code) = std::str::from_utf8(rest) else {
        return;
    };
    let lexers: Vec<Lexer> = Lexer::all().collect();
    let lexer = lexers[usize::from(first) % lexers.len()];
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
});
