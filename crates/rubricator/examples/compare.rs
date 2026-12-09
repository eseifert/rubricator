// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Compares a lexer's tokens with Pygments' for a corpus.
//!
//! Usage: `cargo run --release --example compare -- LANGUAGE < TOKENS.jsonl`,
//! where TOKENS.jsonl is what `scripts/pygments_tokens.py` writes for the
//! files. Prints the first token that differs of each file that differs
//! (with the tokens around it), and how many files are identical.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::io::BufRead;

use rubricator::Lexer;

fn main() {
    let Some(lexer) = std::env::args().nth(1).as_deref().and_then(Lexer::by_name) else {
        eprintln!("usage: compare LANGUAGE < TOKENS.jsonl (no such lexer)");
        std::process::exit(2);
    };
    let (mut same, mut differ, mut skipped) = (0, 0, 0);
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("input");
        let record: serde_json::Value = serde_json::from_str(&line).expect("a JSON line");
        let path = record[0].as_str().expect("a path");
        let Some(expected) = record[1].as_array() else {
            skipped += 1;
            continue;
        };
        let Ok(code) = std::fs::read_to_string(path) else {
            skipped += 1;
            continue;
        };
        let expected: Vec<(String, String)> = expected
            .iter()
            .map(|t| {
                (
                    t[0].as_str().unwrap().to_owned(),
                    t[1].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        let got: Vec<(String, String)> = lexer
            .highlight(&code)
            .iter()
            .map(|(token, text)| {
                (
                    token.long_classes().collect::<Vec<_>>().join(" "),
                    text.to_owned(),
                )
            })
            .collect();
        if got == expected {
            same += 1;
            continue;
        }
        differ += 1;
        let i = got
            .iter()
            .zip(&expected)
            .position(|(a, b)| a != b)
            .unwrap_or(got.len().min(expected.len()));
        let from = i.saturating_sub(2);
        println!("{path}: token {i} differs");
        println!("  rubricator: {:?}", &got[from..(i + 3).min(got.len())]);
        println!(
            "  Pygments:   {:?}",
            &expected[from..(i + 3).min(expected.len())]
        );
    }
    println!("{same} identical, {differ} differ, {skipped} skipped");
}
