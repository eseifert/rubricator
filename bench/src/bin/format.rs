// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Measures how fast a formatter writes the tokens of files, and the memory
//! it takes for it.
//!
//! Usage: `cargo run --release --bin format -- FORMATTER LANGUAGE [ROUNDS]
//! [OPTION=VALUE...] < LIST` (in `bench`), where LIST has the paths of
//! the files, one per line. All files are read and lexed first; each round
//! formats the tokens of all of them, and the fastest counts. Prints the
//! files, the MiB of code and of output, MiB of code per second, tokens per
//! second, and the most heap formatting one file took (the output
//! included), as `bench/pygments_format.py` does for Pygments: counted by
//! dhat as Python's `tracemalloc` counts, a block that grows at its new size,
//! and only while measuring it.

#![allow(clippy::cast_precision_loss)]

use std::io::BufRead;
use std::time::{Duration, Instant};

use rubricator::{Formatter, Lexer};

/// Counts the heap while a profiler runs.
#[global_allocator]
static HEAP: dhat::Alloc = dhat::Alloc;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(name), Some(language)) = (args.next(), args.next()) else {
        eprintln!("usage: format FORMATTER LANGUAGE [ROUNDS] [OPTION=VALUE...] < LIST");
        std::process::exit(2);
    };
    let (Some(mut formatter), Some(lexer)) = (Formatter::by_name(&name), Lexer::by_name(&language))
    else {
        eprintln!("no such formatter or lexer");
        std::process::exit(2);
    };
    let rounds: usize = args.next().and_then(|r| r.parse().ok()).unwrap_or(5);
    for option in args {
        let (key, value) = option.split_once('=').unwrap_or((&option, "True"));
        if let Err(e) = formatter.set(key, value) {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
    let codes: Vec<String> = std::io::stdin()
        .lock()
        .lines()
        .map_while(Result::ok)
        .filter_map(|path| std::fs::read_to_string(path.trim()).ok())
        .collect();
    let highlighted: Vec<_> = codes.iter().map(|code| lexer.tokens(code)).collect();
    let bytes: usize = codes.iter().map(String::len).sum();
    let tokens: usize = highlighted.iter().map(|t| t.iter().count()).sum();
    // The most heap one file's formatting takes, the output included.
    let mut written = 0;
    let mut peak = 0;
    for tokens_of_file in &highlighted {
        // A profiler of its own: it counts from nothing.
        let profiler = dhat::Profiler::builder().testing().build();
        written += formatter.format_highlighted(tokens_of_file).len();
        peak = peak.max(dhat::HeapStats::get().max_bytes);
        drop(profiler);
    }
    let mut best = Duration::MAX;
    for _ in 0..rounds {
        let start = Instant::now();
        for tokens_of_file in &highlighted {
            std::hint::black_box(formatter.format_highlighted(tokens_of_file));
        }
        best = best.min(start.elapsed());
    }
    let mib = |b: usize| b as f64 / f64::from(1 << 20);
    println!(
        "{} files, {:.1} MiB, output {:.1} MiB, {:.1} MiB/s, {:.1} M tokens/s, memory {} KiB",
        codes.len(),
        mib(bytes),
        mib(written),
        mib(bytes) / best.as_secs_f64(),
        tokens as f64 / best.as_secs_f64() / 1e6,
        peak.div_ceil(1024)
    );
}
