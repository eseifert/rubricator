// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Generates rubricator's lexers from the grammar snapshots of Pygments'
//! lexers (`grammars/NAME.toml`) into `crates/rubricator/src/generated/`.
//!
//! Usage: `cargo run -p rubricator-gen [NAME...]` (by default, the lexers
//! in `LEXERS`).
//!
//! Each pattern is parsed as Python's `re` parses it (`parse`), the rules
//! of each state become one nondeterministic automaton (`nfa`) and then a
//! deterministic one that finds the match Python's backtracking finds
//! (`dfa`), which is written out as Rust code (`emit`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod charset;
mod dfa;
mod emit;
mod grammar;
mod nfa;
mod parse;
mod tables;
mod tokens;

/// The lexers rubricator generates (by their grammars' names).
const LEXERS: &[&str] = &["python", "tex"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn generate(name: &str) -> Result<(), String> {
    let file = format!("grammars/{name}.toml");
    let text = std::fs::read_to_string(root().join(&file)).map_err(|e| format!("{file}: {e}"))?;
    let grammar = grammar::load(&text).map_err(|e| format!("{file}: {e}"))?;
    let code = emit::lexer(&grammar, &file).map_err(|e| format!("{file}: {e}"))?;
    let out = root().join(format!(
        "crates/rubricator/src/generated/{}.rs",
        name.replace('-', "_")
    ));
    std::fs::write(&out, code).map_err(|e| format!("{}: {e}", out.display()))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let names: Vec<&str> = if args.is_empty() {
        LEXERS.to_vec()
    } else {
        args.iter().map(String::as_str).collect()
    };
    let mut ok = true;
    for name in names {
        if let Err(e) = generate(name) {
            eprintln!("rubricator-gen: {e}");
            ok = false;
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
