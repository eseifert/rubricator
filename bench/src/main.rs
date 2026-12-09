// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Compares rubricator's speed with syntect's and tree-sitter's on a corpus.
//!
//! Usage: `cargo run --release -- LANGUAGE DIR EXTENSION [ROUNDS]`, e.g.
//! `cargo run --release -- python Python-3.14.10/Lib py`.
//!
//! LANGUAGE is `python` or `latex`. All files under DIR with the extension
//! (and valid UTF-8) are read into memory first; each highlighter then
//! processes all of them per round, and the fastest round counts. Each
//! highlighter gets each file whole and goes through all of its output:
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

use std::path::Path;
use std::time::{Duration, Instant};

use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::parsing::{ParseState, SyntaxSet};
use syntect::util::LinesWithEndings;
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

fn files(dir: &Path, extension: &str, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            files(&path, extension, out);
        } else if path.extension().is_some_and(|e| e == extension)
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            out.push(text);
        }
    }
}

/// The fastest of `rounds` runs of `f` over all files, and the number of
/// pieces of output of the last.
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, language, dir, extension, rest @ ..] = args.as_slice() else {
        eprintln!("usage: rubricator-bench LANGUAGE DIR EXTENSION [ROUNDS]");
        std::process::exit(2);
    };
    let rounds = rest.first().and_then(|r| r.parse().ok()).unwrap_or(3);
    let mut codes = Vec::new();
    files(Path::new(dir), extension, &mut codes);
    let bytes: usize = codes.iter().map(String::len).sum();
    let mib = bytes as f64 / f64::from(1 << 20);
    println!(
        "{language}: {} files, {mib:.1} MiB, best of {rounds} rounds",
        codes.len()
    );

    let mut results: Vec<(&str, Duration, usize)> = Vec::new();

    let lexer = rubricator::Lexer::by_name(language).expect("no rubricator lexer");
    let (time, n) = measure(rounds, &codes, |code| lexer.highlight(code).iter().count());
    results.push(("rubricator", time, n));

    let syntaxes = SyntaxSet::load_defaults_newlines();
    let syntax_name = if language == "latex" {
        "LaTeX"
    } else {
        "Python"
    };
    let syntax = syntaxes
        .find_syntax_by_name(syntax_name)
        .expect("no syntect syntax");
    let (time, n) = measure(rounds, &codes, |code| {
        let mut state = ParseState::new(syntax);
        LinesWithEndings::from(code)
            .map(|line| state.parse_line(line, &syntaxes).map_or(0, |ops| ops.len()))
            .sum()
    });
    results.push(("syntect parse", time, n));
    let themes = ThemeSet::load_defaults();
    let theme = &themes.themes["InspiredGitHub"];
    let (time, n) = measure(rounds, &codes, |code| {
        let mut lines = HighlightLines::new(syntax, theme);
        LinesWithEndings::from(code)
            .map(|line| {
                lines
                    .highlight_line(line, &syntaxes)
                    .map_or(0, |pieces| pieces.len())
            })
            .sum()
    });
    results.push(("syntect highlight", time, n));

    let grammar: tree_sitter::Language = if language == "latex" {
        codebook_tree_sitter_latex::LANGUAGE.into()
    } else {
        tree_sitter_python::LANGUAGE.into()
    };
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&grammar).expect("tree-sitter grammar");
    let (time, n) = measure(rounds, &codes, |code| {
        parser
            .parse(code, None)
            .map_or(0, |tree| tree.root_node().descendant_count())
    });
    results.push(("tree-sitter parse", time, n));
    if language == "python" {
        let mut config = HighlightConfiguration::new(
            grammar,
            "python",
            tree_sitter_python::HIGHLIGHTS_QUERY,
            "",
            "",
        )
        .expect("tree-sitter query");
        let names: Vec<String> = config.names().iter().map(|s| (*s).to_owned()).collect();
        config.configure(&names);
        let mut highlighter = Highlighter::new();
        let (time, n) = measure(rounds, &codes, |code| {
            highlighter
                .highlight(&config, code.as_bytes(), None, |_| None)
                .map_or(0, |events| {
                    events
                        .filter(|e| matches!(e, Ok(HighlightEvent::Source { .. })))
                        .count()
                })
        });
        results.push(("tree-sitter highlight", time, n));
    }

    let base = results.first().map_or(Duration::ZERO, |r| r.1);
    println!(
        "{:<22} {:>10} {:>10} {:>12}",
        "", "MiB/s", "rubricator is", "output pieces"
    );
    for (name, time, n) in &results {
        println!(
            "{name:<22} {:>10.1} {:>12.1}x faster {n:>12}",
            mib / time.as_secs_f64(),
            time.as_secs_f64() / base.as_secs_f64(),
        );
    }
}
