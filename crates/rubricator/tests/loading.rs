// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Lexers loaded from the data in the repository give the tokens of the
//! lexers built in; data that is not a lexer's does not load.

#![allow(missing_docs, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::Path;

use rubricator::{Lexer, LoadedLexer, Token};

/// The code of the fixtures of a lexer (by an alias), if it has any.
fn fixtures(alias: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus")
        .join(alias);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut codes = Vec::new();
    for entry in entries {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        if name == "random.json" {
            let cases: serde_json::Value =
                serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            for case in cases.as_array().unwrap() {
                codes.push(case["code"].as_str().unwrap().to_owned());
            }
        } else if !name.ends_with(".tokens") {
            codes.push(fs::read_to_string(&path).unwrap());
        }
    }
    codes
}

#[test]
fn loaded_lexers_give_the_tokens_of_those_built_in() {
    let generated = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    let mut compared = 0;
    for entry in fs::read_dir(&generated).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("bin") {
            continue;
        }
        let stem = path.file_stem().unwrap().to_str().unwrap().to_owned();
        if stem == "pycon_base" {
            // A part of the Python console's lexer (with its aliases),
            // which is hand-written around it.
            continue;
        }
        let bytes = fs::read(&path).unwrap();
        let loaded = match LoadedLexer::from_bytes(&bytes) {
            Ok(loaded) => loaded,
            // Hand-written lexers' data has their patterns only; without
            // all features, data may name lexers and hand-written parts that
            // are not built in.
            Err(e) => {
                // The analysers' data has patterns only too.
                assert!(
                    ["analysers", "console", "make"].contains(&stem.as_str())
                        || !cfg!(feature = "all") && e.to_string().contains("no such"),
                    "{}: {e}",
                    path.display()
                );
                continue;
            }
        };
        let aliases: Vec<&str> = loaded.aliases().collect();
        let Some(builtin) = aliases.iter().find_map(|a| Lexer::by_name(a)) else {
            // Used by other lexers only.
            continue;
        };
        assert_eq!(loaded.name(), builtin.name());
        for alias in &aliases {
            for code in fixtures(alias) {
                let want: Vec<(Token, String)> = builtin
                    .highlight(&code)
                    .iter()
                    .map(|(t, s)| (t, s.to_owned()))
                    .collect();
                let got: Vec<(Token, String)> = loaded
                    .highlight(&code)
                    .iter()
                    .map(|(t, s)| (t, s.to_owned()))
                    .collect();
                assert_eq!(got, want, "{}: {code:?}", loaded.name());
                compared += 1;
            }
        }
    }
    assert!(compared > 100);
}

#[test]
fn data_with_a_base_loads() {
    // Data of the library's lexers, some compressed after another's (a base
    // lexer that the library has built in).
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    let mut with_base = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "bin") {
            let bytes = fs::read(&path).unwrap();
            with_base += usize::from(bytes[5] > 0);
            // Hand-written lexers' data has only patterns, and is refused.
            if let Err(e) = LoadedLexer::from_bytes(&bytes) {
                assert!(
                    e.to_string().contains("hand-written"),
                    "{}: {e}",
                    path.display()
                );
            }
        }
    }
    assert!(with_base > 0);
}

#[test]
fn other_data_does_not_load() {
    let python = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated/python.bin");
    let bytes = fs::read(python).unwrap();
    assert!(LoadedLexer::from_bytes(&bytes).is_ok());
    for bad in [
        &b""[..],
        b"RBLX",
        b"not a lexer's data at all",
        &bytes[..bytes.len() / 2],
        &bytes[..bytes.len() - 1],
    ] {
        assert!(LoadedLexer::from_bytes(bad).is_err());
    }
    // Another version of the format.
    let mut other = bytes.clone();
    other[4] = other[4].wrapping_add(1);
    let e = LoadedLexer::from_bytes(&other).unwrap_err();
    assert!(e.to_string().contains("version"), "{e}");
}
