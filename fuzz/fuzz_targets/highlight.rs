// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Highlights arbitrary text with a lexer (chosen by the first two bytes:
//! there are more than 256) and options (by the third: those all lexers
//! take, and some of the lexers' own) and checks that the tokens, put
//! together, are the text as the lexers prepare it (as the options say;
//! without the final line end, but after an empty last token), and that the
//! tokens as Pygments gives them are that text, and joined as docutils
//! joins them, the highlighted tokens. Any panic, hang or excessive
//! allocation is a bug.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rubricator::{Lexer, Options, Token};

/// Pygments' `_preprocess_lexer_input` of a `str`, written here again to
/// check the library's.
fn prepare(code: &str, stripnl: bool, stripall: bool, ensurenl: bool, tabsize: usize) -> String {
    let code = code.strip_prefix('\u{feff}').unwrap_or(code);
    let code = code.replace("\r\n", "\n").replace('\r', "\n");
    let python_space = |c: char| c.is_whitespace() || ('\x1c'..='\x1f').contains(&c);
    let kept = match (stripall, stripnl) {
        (true, _) => code.trim_matches(python_space),
        (false, true) => code.trim_matches('\n'),
        (false, false) => &code,
    };
    let mut out = String::new();
    let mut column = 0;
    for c in kept.chars() {
        if c == '\t' && tabsize > 0 {
            let n = tabsize - column % tabsize;
            out.extend(std::iter::repeat_n(' ', n));
            column += n;
        } else {
            out.push(c);
            column = if c == '\n' { 0 } else { column + 1 };
        }
    }
    if ensurenl && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fuzz_target!(|data: &[u8]| {
    let Some(([a, b, o], rest)) = data.split_first_chunk() else {
        return;
    };
    let Ok(code) = std::str::from_utf8(rest) else {
        return;
    };
    let lexers: Vec<Lexer> = Lexer::all().collect();
    let lexer = lexers[usize::from(u16::from_le_bytes([*a, *b])) % lexers.len()];
    let (stripnl, stripall, ensurenl) = (o & 1 == 0, o & 2 != 0, o & 4 == 0);
    let tabsize = usize::from(o >> 3 & 7);
    let mut options = Options::new()
        .stripnl(stripnl)
        .stripall(stripall)
        .ensurenl(ensurenl)
        .tabsize(tabsize);
    let own: &[(&str, &str)] = match o >> 6 {
        0 => &[],
        1 => &[
            ("startinline", "1"),
            ("requiredelimiters", "1"),
            ("funcnamehighlighting", "0"),
            ("builtinshighlighting", "0"),
            ("sourcemod", "0"),
            ("c99highlighting", "0"),
            ("handlecodeblocks", "0"),
            ("handle_annotateds", "0"),
            ("highlight-X-header", "1"),
            ("python3", "0"),
            ("MIME-max-level", "1"),
            ("body_lexer", "python"),
            ("unicodelevel", "none"),
        ],
        2 => &[
            ("start", "code"),
            ("litstyle", "bird"),
            ("Content_Type", "multipart/mixed"),
            ("Multipart-Boundary", "a"),
            ("unicodelevel", "full"),
        ],
        _ => &[
            ("start", "math"),
            ("litstyle", "latex"),
            ("Content_Transfer_Encoding", "base64"),
            ("MIME-max-level", "0"),
        ],
    };
    for (name, value) in own {
        options.set(name, value).unwrap();
    }
    // Robot Framework's lexer sets its tab size itself (and keeps tabs).
    let tabsize = if lexer.name() == "RobotFramework" {
        0
    } else {
        tabsize
    };
    let prepared = prepare(code, stripnl, stripall, ensurenl, tabsize);
    let highlighted = lexer.highlight_with(code, &options);
    let mut joined = String::new();
    for (_, text) in highlighted.iter() {
        joined.push_str(text);
    }
    // docutils removes the final line end from the last token only: after
    // an empty last token (an empty match at the end), it stays.
    assert!(
        joined == prepared || prepared.strip_suffix('\n') == Some(&joined),
        "{joined:?} is not {prepared:?}"
    );

    let tokens = lexer.tokens_with(code, &options);
    let mut whole = String::new();
    let mut merged: Vec<(Token, String)> = Vec::new();
    for (token, text) in tokens.iter() {
        whole.push_str(text);
        match merged.last_mut() {
            Some((last, joined)) if *last == token => joined.push_str(text),
            _ => merged.push((token, text.to_owned())),
        }
    }
    assert_eq!(whole, prepared);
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
