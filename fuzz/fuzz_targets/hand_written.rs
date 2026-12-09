// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Highlights arbitrary text with one of the lexers that have hand-written
//! parts (chosen by the first byte): whole lexers (JSON, Makefile, sessions),
//! callbacks (YAML, Ruby, reStructuredText, Markdown), filters (C, Lua, PHP,
//! Swift) and delegating lexers. As `highlight`, the tokens, put together,
//! must be the text as the lexers prepare it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rubricator::Lexer;

const LEXERS: &[&str] = &[
    "json", "make", "console", "pycon", "yaml", "ruby", "rst", "markdown", "c", "cpp", "lua", "php",
    "swift", "html+django", "yaml+jinja", "docker",
];

fuzz_target!(|data: &[u8]| {
    let Some((&first, rest)) = data.split_first() else {
        return;
    };
    let Ok(code) = std::str::from_utf8(rest) else {
        return;
    };
    let Some(lexer) = Lexer::by_name(LEXERS[usize::from(first) % LEXERS.len()]) else {
        return;
    };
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
