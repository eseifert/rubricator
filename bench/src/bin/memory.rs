// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Measures the memory rubricator's lexers take, each in a fresh process.
//!
//! Usage: `cargo run --release --bin memory -- REPOSITORY [PER_LEXER.tsv]`
//! in `bench`, e.g. `cargo run --release --bin memory -- ..`.
//!
//! For every lexer, it runs itself again (so that no lexer is decoded yet)
//! and measures, with dhat's heap statistics:
//!
//! - **decoded**: the bytes that stay allocated after the lexer is first
//!   used (its data decoded, and that of the lexers it delegates to; lexers
//!   that its rules use are decoded when they first match), and how long
//!   that takes (in a process without the profiler, which slows down
//!   allocation);
//! - **real**: the peak of the bytes allocated while highlighting its
//!   fixtures (`tests/corpus/ALIAS`: sample files and snippets), repeated to
//!   1 MiB, per byte of code;
//! - **hostile**: the same for units of hostile input (openers that are
//!   never closed and the like), each repeated to 64 KiB: the highest peak.
//!
//! It prints Markdown tables of the figures, and writes them per lexer to
//! PER_LEXER.tsv if given. The lexers on by default are those whose feature
//! in `docs/lexers.md` is not one of the `lexers-*`.

use std::path::Path;
use std::process::Command;
use std::time::Instant;

use rubricator::Lexer;

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

const UNITS: &[&str] = &[
    "\"", "'", "`", "\"\"\"", "'''", "/*", "<!--", "(", "[", "{", "<", "<a ", "\\", "\\\n", "#",
    "$", "${", "$(", "%", "@", "&", "|", "<<A\n", "<<-'A'\n", "r#\"", "#[==[", "a b(", "x = /",
    "{%", "{{", "a: |\n ", "- ", ">>> ", "$ a \\\n", " \t", "\n\n", "é", "<%a>", "<%def x>",
];

fn lexer(alias: &str) -> Lexer {
    Lexer::by_name(alias).unwrap_or_else(|| panic!("no lexer {alias}"))
}

fn repeat_to(unit: &str, size: usize) -> String {
    unit.repeat(size / unit.len().max(1) + 1)
}

/// The lexer's fixtures, one after the other.
fn fixtures(repository: &Path, alias: &str) -> String {
    let dir = repository.join("tests/corpus").join(alias);
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    paths.sort();
    let mut code = String::new();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if name.ends_with(".tokens") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if name == "random.json" {
            let cases: serde_json::Value = serde_json::from_str(&text).expect("fixtures");
            for case in cases.as_array().into_iter().flatten() {
                code.push_str(case["code"].as_str().unwrap_or_default());
                code.push('\n');
            }
        } else {
            code.push_str(&text);
            code.push('\n');
        }
    }
    code
}

/// Peak bytes allocated while highlighting `code`, beyond what was
/// allocated before; and the number of tokens.
fn peak(lexer: Lexer, code: &str) -> (usize, usize) {
    let before = dhat::HeapStats::get();
    let tokens = lexer.highlight(code).iter().count();
    let after = dhat::HeapStats::get();
    (after.max_bytes.saturating_sub(before.curr_bytes), tokens)
}

/// One measurement of one lexer, in this process (see the usage).
fn child(mode: &str, repository: &Path, alias: &str) {
    if mode == "time" {
        let start = Instant::now();
        drop(lexer(alias).highlight("x"));
        println!("{:.3}", start.elapsed().as_secs_f64() * 1e3);
        return;
    }
    let _profiler = dhat::Profiler::builder().testing().build();
    match mode {
        "decoded" => {
            let before = dhat::HeapStats::get().curr_bytes;
            drop(lexer(alias).highlight("x"));
            println!(
                "{}",
                dhat::HeapStats::get().curr_bytes.saturating_sub(before)
            );
        }
        "decoded-all" | "decoded-default" => {
            let names: Vec<String> = repository_default(repository, mode == "decoded-default");
            let before = dhat::HeapStats::get().curr_bytes;
            for name in &names {
                drop(lexer(name).highlight("x"));
            }
            println!(
                "{}",
                dhat::HeapStats::get().curr_bytes.saturating_sub(before)
            );
        }
        "real" => {
            let lexer = lexer(alias);
            drop(lexer.highlight("x"));
            let fixtures = fixtures(repository, alias);
            if fixtures.is_empty() {
                // No fixtures (plain text): nothing to measure.
                println!("-\t-");
                return;
            }
            let code = repeat_to(&fixtures, 1 << 20);
            let (bytes, tokens) = peak(lexer, &code);
            println!(
                "{}\t{}",
                bytes as f64 / code.len() as f64,
                tokens as f64 / code.len() as f64
            );
        }
        "hostile" => {
            let lexer = lexer(alias);
            drop(lexer.highlight("x"));
            // The highest peak over the units: each starts from the same
            // bytes allocated, so the global peak beyond them is it.
            let base = dhat::HeapStats::get().curr_bytes;
            let mut len = 0;
            for unit in UNITS {
                let code = repeat_to(unit, 64 << 10);
                len = len.max(code.len());
                drop(lexer.highlight(&code));
            }
            let bytes = dhat::HeapStats::get().max_bytes.saturating_sub(base);
            println!("{}", bytes as f64 / len as f64);
        }
        _ => panic!("unknown mode {mode}"),
    }
}

/// The first aliases of the lexers in `docs/lexers.md`: all, or those on by
/// default.
fn repository_default(repository: &Path, default_only: bool) -> Vec<String> {
    let table = std::fs::read_to_string(repository.join("docs/lexers.md")).expect("docs/lexers.md");
    let mut names = Vec::new();
    for line in table
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Lexer"))
    {
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        let [_, aliases, feature] = cells.as_slice() else {
            continue;
        };
        if default_only && feature.starts_with("`lexers-") {
            continue;
        }
        if let Some(alias) = aliases.split('`').nth(1)
            && !names.iter().any(|n| n == alias)
        {
            names.push(alias.to_owned());
        }
    }
    names
}

fn run(mode: &str, repository: &Path, alias: &str) -> String {
    let out = Command::new(std::env::current_exe().expect("this program"))
        .args(["--child", mode, &repository.to_string_lossy(), alias])
        .output()
        .expect("a child process");
    assert!(
        out.status.success(),
        "{mode} {alias}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

fn kib(bytes: f64) -> String {
    if bytes >= 1024.0 * 1024.0 {
        format!("{:.1} MiB", bytes / 1024.0 / 1024.0)
    } else {
        format!("{:.0} KiB", bytes / 1024.0)
    }
}

struct Row {
    alias: String,
    default: bool,
    decoded: f64,
    ms: f64,
    /// None for lexers without fixtures.
    real: Option<f64>,
    tokens: Option<f64>,
    hostile: f64,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let [_, flag, mode, repository, alias] = args.as_slice()
        && flag == "--child"
    {
        child(mode, Path::new(repository), alias);
        return;
    }
    let [_, repository, rest @ ..] = args.as_slice() else {
        eprintln!("usage: memory REPOSITORY [PER_LEXER.tsv]");
        std::process::exit(2);
    };
    let repository = Path::new(repository);
    let defaults = repository_default(repository, true);
    let mut rows = Vec::new();
    for alias in repository_default(repository, false) {
        let num = |s: &str| s.parse::<f64>().unwrap_or(0.0);
        let real = run("real", repository, &alias);
        let (real, tokens) = real.split_once('\t').unwrap_or((&real, "-"));
        rows.push(Row {
            default: defaults.contains(&alias),
            decoded: num(&run("decoded", repository, &alias)),
            ms: num(&run("time", repository, &alias)),
            real: real.parse().ok(),
            tokens: tokens.parse().ok(),
            hostile: num(&run("hostile", repository, &alias)),
            alias,
        });
    }
    if let Some(path) = rest.first() {
        let mut tsv = String::from(
            "lexer\tdefault\tdecoded_bytes\tdecode_ms\treal_peak_per_byte\treal_tokens_per_byte\thostile_peak_per_byte\n",
        );
        for r in &rows {
            tsv.push_str(&format!(
                "{}\t{}\t{}\t{:.3}\t{}\t{}\t{:.1}\n",
                r.alias,
                r.default,
                r.decoded,
                r.ms,
                r.real.map_or("-".into(), |v| format!("{v:.1}")),
                r.tokens.map_or("-".into(), |v| format!("{v:.3}")),
                r.hostile
            ));
        }
        std::fs::write(path, tsv).expect("the table per lexer");
    }
    let all = num_of(&run("decoded-all", repository, "-"));
    let default = num_of(&run("decoded-default", repository, "-"));
    // Over the lexers that have the figure.
    let largest = |key: fn(&Row) -> Option<f64>| {
        rows.iter()
            .filter_map(|r| key(r).map(|v| (v, r.alias.clone())))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("lexers")
    };
    let med =
        |key: fn(&Row) -> Option<f64>| median(&mut rows.iter().filter_map(key).collect::<Vec<_>>());
    let (max_decoded, max_decoded_by) = largest(|r| Some(r.decoded));
    let (max_ms, max_ms_by) = largest(|r| Some(r.ms));
    let (max_real, max_real_by) = largest(|r| r.real);
    let (max_hostile, max_hostile_by) = largest(|r| Some(r.hostile));
    let (max_tokens, max_tokens_by) = largest(|r| r.tokens);
    println!("{} lexers, {} on by default\n", rows.len(), defaults.len());
    println!("| Memory | Median | Largest |\n|---|---:|---:|");
    println!(
        "| Decoded data of a lexer | {} | {} ({max_decoded_by}) |",
        kib(med(|r| Some(r.decoded))),
        kib(max_decoded)
    );
    println!(
        "| Time to decode it, once | {:.2} ms | {max_ms:.1} ms ({max_ms_by}) |",
        med(|r| Some(r.ms))
    );
    println!(
        "| While lexing its fixtures, per byte of code | {:.0} bytes | {max_real:.0} bytes ({max_real_by}) |",
        med(|r| r.real)
    );
    println!(
        "| Tokens per byte of its fixtures | {:.2} | {max_tokens:.2} ({max_tokens_by}) |",
        med(|r| r.tokens)
    );
    println!(
        "| While lexing hostile input, per byte of code | {:.0} bytes | {max_hostile:.0} bytes ({max_hostile_by}) |",
        med(|r| Some(r.hostile))
    );
    println!(
        "\nAll lexers decoded: {}; the lexers on by default: {}.",
        kib(all),
        kib(default)
    );
}

fn num_of(s: &str) -> f64 {
    s.parse().unwrap_or(0.0)
}
