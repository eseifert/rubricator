// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Measures how fast a lexer highlights files.
//!
//! Usage: `cargo run --release --example speed -- LANGUAGE [ROUNDS] < LIST`,
//! where LIST has the paths of the files, one per line. All files are read
//! into memory first; each round highlights all of them, going through all
//! tokens, and the fastest counts. Prints the files, MiB, MiB/s and tokens.

#![allow(clippy::cast_precision_loss)]

use std::io::BufRead;
use std::time::{Duration, Instant};

use rubricator::Lexer;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(lexer) = args.next().as_deref().and_then(Lexer::by_name) else {
        eprintln!("usage: speed LANGUAGE [ROUNDS] < LIST (no such lexer)");
        std::process::exit(2);
    };
    let rounds: usize = args.next().and_then(|r| r.parse().ok()).unwrap_or(5);
    let codes: Vec<String> = std::io::stdin()
        .lock()
        .lines()
        .map_while(Result::ok)
        .filter_map(|path| std::fs::read_to_string(path.trim()).ok())
        .collect();
    let bytes: usize = codes.iter().map(String::len).sum();
    let mut best = Duration::MAX;
    let mut tokens = 0;
    for _ in 0..rounds {
        let start = Instant::now();
        tokens = codes
            .iter()
            .map(|code| lexer.highlight(code).iter().count())
            .sum();
        best = best.min(start.elapsed());
    }
    let mib = bytes as f64 / f64::from(1 << 20);
    println!(
        "{} files, {mib:.1} MiB, {:.1} MiB/s, {tokens} tokens",
        codes.len(),
        mib / best.as_secs_f64()
    );
}
