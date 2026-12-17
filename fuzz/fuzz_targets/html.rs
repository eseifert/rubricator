// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Writes arbitrary text as HTML with a lexer (chosen by the first two
//! bytes) and the HTML formatter's options (by the third), with anchors of
//! a hostile name, and checks that the HTML is safe: each `<` opens a tag
//! of a name and attributes whose values are quoted and escaped, and the
//! text between tags has no `<` or `>` and only the entities `&amp;`,
//! `&lt;`, `&gt;`, `&quot;` and `&#x27;`. Without wrappers, the text of the
//! HTML, unescaped, is the code as the lexer gives it. The other formatters
//! write the same tokens too (the text formatter the code, the raw one a
//! line per token). Any panic, hang or excessive allocation is a bug.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rubricator::{Formatter, HtmlFormatter, Lexer};

/// The text of well-formed HTML (tags left out, entities resolved), or
/// why it is not.
fn text_of(html: &str) -> Result<String, String> {
    let mut text = String::new();
    let mut rest = html;
    while let Some(c) = rest.chars().next() {
        match c {
            '<' => rest = tag(rest).ok_or_else(|| format!("bad tag at {rest:.60?}"))?,
            '>' => return Err(format!("> in text at {rest:.60?}")),
            '&' => {
                let (entity, len) = entity(rest).ok_or_else(|| format!("bad entity at {rest:.60?}"))?;
                text.push(entity);
                rest = &rest[len..];
            }
            c => {
                text.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    Ok(text)
}

/// The rest after a tag at the start of `html`: `<`, maybe `/`, a name of
/// ASCII letters and digits, attributes `NAME="VALUE"` (the value without
/// `"`, `<` or `>`, its `&` starting an entity), `>`. A comment and a
/// doctype are taken whole.
fn tag(html: &str) -> Option<&str> {
    if let Some(rest) = html.strip_prefix("<!") {
        return rest.find('>').map(|i| &rest[i + 1..]);
    }
    let mut rest = html.strip_prefix('<')?;
    rest = rest.strip_prefix('/').unwrap_or(rest);
    let name = rest.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(rest.len());
    if name == 0 {
        return None;
    }
    rest = &rest[name..];
    loop {
        rest = rest.trim_start_matches([' ', '\n']);
        if let Some(after) = rest.strip_prefix('>') {
            return Some(after);
        }
        let attribute = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(rest.len());
        if attribute == 0 {
            return None;
        }
        rest = rest[attribute..].strip_prefix("=\"")?;
        let end = rest.find('"')?;
        let value = &rest[..end];
        if value.contains(['<', '>']) || text_of(value).is_err() {
            return None;
        }
        rest = &rest[end + 1..];
    }
}

/// The character of an entity at the start of `html`, and its length.
fn entity(html: &str) -> Option<(char, usize)> {
    [("&amp;", '&'), ("&lt;", '<'), ("&gt;", '>'), ("&quot;", '"'), ("&#x27;", '\'')]
        .into_iter()
        .find(|(entity, _)| html.starts_with(entity))
        .map(|(entity, c)| (c, entity.len()))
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
    let mut html = HtmlFormatter::new();
    let bare = o & 0b11 == 0;
    let options: &[(&str, &str, bool)] = &[
        ("nowrap", "1", bare),
        ("noclasses", "1", o & 4 != 0),
        ("linenos", if o & 8 != 0 { "inline" } else { "table" }, !bare && o & 16 != 0),
        ("hl_lines", "1 2 3 5 8", o & 32 != 0),
        ("lineanchors", "a\"<b>&'", !bare && o & 64 != 0),
        ("anchorlinenos", "1", !bare && o & 64 != 0),
        ("linespans", "s\"<", !bare && o & 128 != 0),
        ("wrapcode", "1", o & 1 != 0),
        ("filename", "<x>\"&'.py", o & 2 != 0),
        ("cssclass", "c\"<", o & 3 == 3),
        ("cssstyles", "a: \"b\" <c>", o & 3 == 3),
        ("debug_token_types", "1", o & 8 != 0),
    ];
    for (name, value, on) in options {
        if *on {
            html.set(name, value).unwrap();
        }
    }
    let tokens = lexer.tokens(code);
    let written = html.format(tokens.iter());
    let text = match text_of(&written) {
        Ok(text) => text,
        Err(why) => panic!("{why}\n{written}"),
    };
    let code: String = tokens.iter().map(|(_, text)| text).collect();
    if bare {
        assert_eq!(text, code);
    }
    // The other formatters, with some of their options: the text formatter
    // gives the code, the raw one a line per token (its text escaped); all
    // write the same from the tokens as from what the lexer gave.
    for info in Formatter::all() {
        let Some(mut formatter) = info.aliases.first().and_then(|a| Formatter::by_name(a)) else {
            continue;
        };
        for (option, value) in [("linenos", "1"), ("bg", "dark"), ("style", "monokai"), ("error_color", "red")] {
            if o & 4 != 0 {
                let _ = formatter.set(option, value);
            }
        }
        let written = formatter.format(tokens.iter());
        assert_eq!(formatter.format_highlighted(&tokens), written);
        match info.name {
            "Text only" => assert_eq!(written, code),
            "Raw tokens" => assert_eq!(written.matches('\n').count(), tokens.iter().count()),
            _ => {}
        }
    }
});
