// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Measures how long choosing a lexer by the code takes, against
//! highlighting the same code.
//!
//! Usage: `cargo run --release --all-features --example guess -- [ROUNDS] <
//! LIST`, where LIST has the paths of the files, one per line. All files
//! are read into memory first; each round runs each choice on all of them,
//! and the fastest round counts. Prints, for files of each size class, the
//! mean time per file of `Lexer::guess` (the code alone),
//! `Lexer::guess_for_filename` and `Lexer::for_filename_and_code` (the file
//! name and the code), and of highlighting the file with the lexer its name
//! gives (where there is one).

#![allow(clippy::cast_precision_loss)]

use std::io::BufRead;
use std::time::{Duration, Instant};

use rubricator::Lexer;

/// The size classes: files up to this many bytes.
const CLASSES: [(usize, &str); 4] = [
    (1 << 10, "up to 1 KiB"),
    (16 << 10, "1 to 16 KiB"),
    (256 << 10, "16 to 256 KiB"),
    (usize::MAX, "over 256 KiB"),
];

/// The fastest of `rounds` runs of `f` on each file, in total.
fn fastest(rounds: usize, files: &[(String, String)], f: impl Fn(&str, &str) -> usize) -> Duration {
    let mut best = Duration::MAX;
    for _ in 0..rounds {
        let start = Instant::now();
        let mut found = 0;
        for (path, code) in files {
            found += f(path, code);
        }
        std::hint::black_box(found);
        best = best.min(start.elapsed());
    }
    best
}

fn main() {
    let rounds: usize = std::env::args()
        .nth(1)
        .and_then(|r| r.parse().ok())
        .unwrap_or(5);
    let files: Vec<(String, String)> = std::io::stdin()
        .lock()
        .lines()
        .map_while(Result::ok)
        .filter_map(|path| {
            let code = std::fs::read_to_string(path.trim()).ok()?;
            Some((path.trim().to_owned(), code))
        })
        .collect();
    println!(
        "| Files | Count | Mean size | guess | guess_for_filename | for_filename_and_code | highlight |"
    );
    println!("|---|---:|---:|---:|---:|---:|---:|");
    let mut low = 0;
    for (high, name) in CLASSES {
        let class: Vec<(String, String)> = files
            .iter()
            .filter(|(_, code)| code.len() <= high && (low == 0 || code.len() > low))
            .cloned()
            .collect();
        low = high;
        if class.is_empty() {
            continue;
        }
        let n = class.len() as f64;
        let bytes: usize = class.iter().map(|(_, code)| code.len()).sum();
        let mean = |d: Duration| format!("{:.0} µs", d.as_secs_f64() * 1e6 / n);
        let guess = fastest(rounds, &class, |_, code| {
            usize::from(Lexer::guess(code).is_some())
        });
        let for_name = fastest(rounds, &class, |path, code| {
            usize::from(Lexer::guess_for_filename(path, code).is_some())
        });
        let with_code = fastest(rounds, &class, |path, code| {
            usize::from(Lexer::for_filename_and_code(path, code).is_some())
        });
        let highlight = fastest(rounds, &class, |path, code| {
            Lexer::for_filename(path).map_or(0, |lexer| lexer.highlight(code).iter().count())
        });
        println!(
            "| {name} | {} | {:.1} KiB | {} | {} | {} | {} |",
            class.len(),
            bytes as f64 / n / 1024.0,
            mean(guess),
            mean(for_name),
            mean(with_code),
            mean(highlight)
        );
    }
}
