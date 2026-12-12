// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Measures rubricator's, syntect's and tree-sitter's speed on a corpus.
//!
//! Usage: `cargo run --release -- LANGUAGE DIR EXTENSIONS [ROUNDS]`, e.g.
//! `cargo run --release -- python Python-3.14.10/Lib py`.
//!
//! LANGUAGE is `python`, `latex`, `c`, `go` or `javascript`; EXTENSIONS
//! are separated by commas (`c,h`). All files under DIR with one of the
//! extensions (and valid UTF-8) are read into memory first, in the order of
//! their paths; each highlighter then processes all of them per round, and
//! the fastest round counts. Each highlighter gets each file whole and goes
//! through all of its output:
//!
//! - rubricator: `Lexer::highlight`, iterating over the tokens;
//! - syntect (Oniguruma, its fastest regex engine) with its default
//!   grammars: `parse` turns each line into scope operations
//!   (`ParseState::parse_line`, what rubricator's tokens correspond to),
//!   `highlight` also gives each piece its style (`HighlightLines` with
//!   the theme `InspiredGitHub`);
//! - tree-sitter: `parse` builds the syntax tree, `highlight` runs
//!   `tree-sitter-highlight` with the grammar's highlight query and goes
//!   through its events. The LaTeX grammar comes without a query, so only
//!   its parsing is measured.
//!
//! Prints the corpus on standard error, and a line per highlighter on
//! standard output: its name, MiB/s, the pieces of output and the peak
//! memory of the process beyond the files read (KiB: Linux's `VmHWM` less
//! `VmRSS` after reading them), separated by tabs (`bench/compare.sh` joins them with Chroma's,
//! Skylighting's and Pygments'). With `BENCH_ONLY` set to a name, only that
//! highlighter runs (with what it loads), which the peak memory needs: it
//! only grows.

use std::path::Path;
use std::time::{Duration, Instant};

use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::parsing::{ParseState, SyntaxSet};
use syntect::util::LinesWithEndings;
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

fn files(dir: &Path, extensions: &[&str], out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            files(&path, extensions, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| extensions.contains(&e))
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            out.push(text);
        }
    }
}

/// The fastest of `rounds` runs of `f` over all files, and the number of
/// pieces of output of the last.
/// A figure of Linux's `/proc/self/status` (`VmRSS:`, the memory of the
/// process now, or `VmHWM:`, its peak so far), in KiB.
fn status_kib(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix(key))
                .and_then(|kib| kib.trim().trim_end_matches("kB").trim().parse().ok())
        })
        .unwrap_or(0)
}

fn measure(rounds: usize, codes: &[String], mut f: impl FnMut(&str) -> usize) -> (Duration, usize) {
    let mut best = Duration::MAX;
    let mut pieces = 0;
    for _ in 0..rounds {
        let start = Instant::now();
        pieces = codes.iter().map(|code| f(code)).sum();
        best = best.min(start.elapsed());
    }
    (best, pieces)
}

/// syntect's syntax and tree-sitter's grammar and highlight query (if it
/// has one) for a language.
fn grammars(language: &str) -> (&'static str, tree_sitter::Language, Option<&'static str>) {
    match language {
        "python" => (
            "Python",
            tree_sitter_python::LANGUAGE.into(),
            Some(tree_sitter_python::HIGHLIGHTS_QUERY),
        ),
        "latex" => ("LaTeX", codebook_tree_sitter_latex::LANGUAGE.into(), None),
        "c" => (
            "C",
            tree_sitter_c::LANGUAGE.into(),
            Some(tree_sitter_c::HIGHLIGHT_QUERY),
        ),
        "go" => (
            "Go",
            tree_sitter_go::LANGUAGE.into(),
            Some(tree_sitter_go::HIGHLIGHTS_QUERY),
        ),
        "javascript" => (
            "JavaScript",
            tree_sitter_javascript::LANGUAGE.into(),
            Some(tree_sitter_javascript::HIGHLIGHT_QUERY),
        ),
        _ => {
            eprintln!("unknown language {language}");
            std::process::exit(2);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, language, dir, extensions, rest @ ..] = args.as_slice() else {
        eprintln!("usage: rubricator-bench LANGUAGE DIR EXTENSIONS [ROUNDS]");
        std::process::exit(2);
    };
    let rounds = rest.first().and_then(|r| r.parse().ok()).unwrap_or(3);
    let extensions: Vec<&str> = extensions.split(',').collect();
    let mut codes = Vec::new();
    files(Path::new(dir), &extensions, &mut codes);
    let bytes: usize = codes.iter().map(String::len).sum();
    let mib = bytes as f64 / f64::from(1 << 20);
    eprintln!(
        "{language}: {} files, {bytes} bytes ({mib:.1} MiB), best of {rounds} rounds",
        codes.len()
    );
    let base = status_kib("VmRSS:");
    let report = |name: &str, (time, n): (Duration, usize)| {
        let peak = status_kib("VmHWM:").saturating_sub(base);
        println!("{name}\t{:.2}\t{n}\t{peak}", mib / time.as_secs_f64());
    };
    let only = std::env::var("BENCH_ONLY").ok();
    let wanted = |name: &str| only.as_deref().is_none_or(|o| o == name);

    if wanted("rubricator") {
        let lexer = rubricator::Lexer::by_name(language).expect("no rubricator lexer");
        report(
            "rubricator",
            measure(rounds, &codes, |code| lexer.highlight(code).iter().count()),
        );
    }

    let (syntax_name, grammar, query) = grammars(language);
    if wanted("syntect parse") || wanted("syntect highlight") {
        let syntaxes = SyntaxSet::load_defaults_newlines();
        let syntax = syntaxes
            .find_syntax_by_name(syntax_name)
            .expect("no syntect syntax");
        if wanted("syntect parse") {
            report(
                "syntect parse",
                measure(rounds, &codes, |code| {
                    let mut state = ParseState::new(syntax);
                    LinesWithEndings::from(code)
                        .map(|line| state.parse_line(line, &syntaxes).map_or(0, |ops| ops.len()))
                        .sum()
                }),
            );
        }
        if wanted("syntect highlight") {
            let themes = ThemeSet::load_defaults();
            let theme = &themes.themes["InspiredGitHub"];
            report(
                "syntect highlight",
                measure(rounds, &codes, |code| {
                    let mut lines = HighlightLines::new(syntax, theme);
                    LinesWithEndings::from(code)
                        .map(|line| {
                            lines
                                .highlight_line(line, &syntaxes)
                                .map_or(0, |pieces| pieces.len())
                        })
                        .sum()
                }),
            );
        }
    }

    if wanted("tree-sitter parse") {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&grammar).expect("tree-sitter grammar");
        report(
            "tree-sitter parse",
            measure(rounds, &codes, |code| {
                parser
                    .parse(code, None)
                    .map_or(0, |tree| tree.root_node().descendant_count())
            }),
        );
    }
    if let Some(query) = query
        && wanted("tree-sitter highlight")
    {
        let mut config = HighlightConfiguration::new(grammar, language, query, "", "")
            .expect("tree-sitter query");
        let names: Vec<String> = config.names().iter().map(|s| (*s).to_owned()).collect();
        config.configure(&names);
        let mut highlighter = Highlighter::new();
        report(
            "tree-sitter highlight",
            measure(rounds, &codes, |code| {
                highlighter
                    .highlight(&config, code.as_bytes(), None, |_| None)
                    .map_or(0, |events| {
                        events
                            .filter(|e| matches!(e, Ok(HighlightEvent::Source { .. })))
                            .count()
                    })
            }),
        );
    }
}
