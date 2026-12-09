// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Generates rubricator's lexers from the grammar snapshots of Pygments'
//! lexers (`grammars/NAME.toml`) into `crates/rubricator/src/generated/`.
//!
//! Usage: `cargo run -p rubricator-gen [NAME...]` (by default, the lexers
//! of all grammars, and the list of lexers, `generated/mod.rs`).
//!
//! Each pattern is parsed as Python's `re` parses it (`parse`), the rules
//! of each state become one nondeterministic automaton (`nfa`) and then a
//! deterministic one that finds the match Python's backtracking finds
//! (`dfa`), which is written out as Rust code (`emit`).

use std::fmt::Write;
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

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The names of the grammars (`grammars/NAME.toml`), sorted.
fn grammars() -> Result<Vec<String>, String> {
    let dir = root().join("grammars");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str())
            && let Some(stem) = name.strip_suffix(".toml")
            && !stem.contains('.')
        {
            names.push(stem.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

fn load(name: &str) -> Result<grammar::Grammar, String> {
    let file = format!("grammars/{name}.toml");
    let text = std::fs::read_to_string(root().join(&file)).map_err(|e| format!("{file}: {e}"))?;
    grammar::load(&text).map_err(|e| format!("{file}: {e}"))
}

/// The module of a grammar's lexer.
fn module(name: &str) -> String {
    name.replace(['-', '+'], "_")
}

/// The override file of a grammar (the default if it has none).
fn load_override(name: &str) -> Result<grammar::Override, String> {
    let file = format!("grammars/{name}.override.toml");
    match std::fs::read_to_string(root().join(&file)) {
        Ok(text) => grammar::load_override(&text).map_err(|e| format!("{file}: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(grammar::Override::default()),
        Err(e) => Err(format!("{file}: {e}")),
    }
}

/// Writes the lexer of a grammar (unless a hand-written one replaces it);
/// checks that the feature of its name enables the lexers it uses.
fn generate(name: &str, features: &toml::Table) -> Result<(), String> {
    let file = format!("grammars/{name}.toml");
    let grammar = load(name)?;
    let extra = load_override(name)?;
    // A hand-written lexer needs a module only for the patterns it uses.
    if extra.lexer.is_some() && grammar.patterns.is_empty() {
        return Ok(());
    }
    // A hand-written lexer has only its start (`root`).
    let other = |other: &str| {
        let extra = load_override(other)?;
        match extra.lexer {
            Some(lexer) => Ok((vec!["root".to_owned()], format!("crate::custom::{lexer}"))),
            None => Ok((
                emit::reachable(&load(other)?, &extra.entries)?,
                format!("super::{}::lex", module(other)),
            )),
        }
    };
    let (code, uses) = match &grammar.delegate {
        Some(delegate) => emit::delegating(&grammar, delegate, &file, &other),
        None => emit::lexer(&grammar, &extra, &file, &other),
    }
    .map_err(|e| format!("{file}: {e}"))?;
    let feature = extra.feature.as_deref().unwrap_or(name);
    let enabled = features.get(feature).and_then(toml::Value::as_array);
    for used in uses {
        if used != feature
            && !enabled.is_some_and(|list| list.iter().any(|f| f.as_str() == Some(&used)))
        {
            return Err(format!(
                "crates/rubricator/Cargo.toml: feature {name} must enable {used}, which it uses"
            ));
        }
    }
    let out = root().join(format!(
        "crates/rubricator/src/generated/{}.rs",
        module(name)
    ));
    std::fs::write(&out, code).map_err(|e| format!("{}: {e}", out.display()))
}

/// The features of the library's manifest.
fn features() -> Result<toml::Table, String> {
    let file = root().join("crates/rubricator/Cargo.toml");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut manifest: toml::Table = toml::from_str(&text).map_err(|e| e.to_string())?;
    Ok(match manifest.remove("features") {
        Some(toml::Value::Table(features)) => features,
        _ => toml::Table::new(),
    })
}

/// `generated/mod.rs`: the modules and the list of lexers, each behind the
/// feature of its name.
fn registry(names: &[String], features: &toml::Table) -> Result<(), String> {
    let mut modules = String::new();
    let mut statics = String::new();
    let mut list = String::new();
    let mut arms = String::new();
    for name in names {
        let extra = load_override(name)?;
        let feature = extra.feature.clone().unwrap_or_else(|| name.clone());
        if !features.contains_key(&feature) {
            return Err(format!(
                "crates/rubricator/Cargo.toml: no feature {feature} (for grammars/{name}.toml)"
            ));
        }
        let grammar = load(name)?;
        let module = module(name);
        let item = module.to_uppercase();
        let cfg = format!("#[cfg(feature = \"{feature}\")]");
        let lexer = extra.lexer;
        if lexer.is_none() || !grammar.patterns.is_empty() {
            writeln!(
                modules,
                "{cfg}\n#[rustfmt::skip]\n#[allow(clippy::all, clippy::pedantic)]\npub(crate) mod {module};"
            )
            .ok();
        }
        if extra.feature.is_some() {
            // Used by another lexer only.
            continue;
        }
        let lex = match lexer {
            Some(lexer) => format!("crate::custom::{lexer}"),
            None => format!("{module}::lex"),
        };
        let aliases: Vec<String> = grammar.aliases.iter().map(|a| format!("{a:?}")).collect();
        writeln!(
            statics,
            "{cfg}\nstatic {item}: Info = Info {{\n    name: {:?},\n    aliases: &[{}],\n    lex: {lex},\n}};\n",
            grammar.name,
            aliases.join(", ")
        )
        .ok();
        writeln!(list, "    {cfg}\n    &{item},").ok();
        writeln!(
            arms,
            "        {cfg}\n        {} => Some(&{item}),",
            aliases.join(" | ")
        )
        .ok();
    }
    // REUSE-IgnoreStart
    let code = format!(
        "// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>\n\
         // SPDX-License-Identifier: MIT OR Apache-2.0\n\n\
         //! The lexers generated from Pygments' grammars by `rubricator-gen`, one\n\
         //! module per language, each behind the Cargo feature of its name; do\n\
         //! not edit. Each has `lex`, which lexes a text from a stack of states\n\
         //! (the root state is 0).\n\n\
         use crate::engine::Info;\n\n\
         {modules}\n\
         /// Pygments' `TextLexer`.\n\
         static TEXT: Info = Info {{\n    name: \"Text only\",\n    aliases: &[\"text\"],\n    lex: crate::engine::text,\n}};\n\n\
         {statics}\
         /// The lexers, by grammar.\n\
         pub(crate) static LEXERS: &[&Info] = &[\n    &TEXT,\n{list}];\n\n\
         /// The lexer of an alias (in lowercase).\n\
         pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {{\n\
         \x20   match alias {{\n\
         \x20       \"text\" => Some(&TEXT),\n\
         {arms}\
         \x20       _ => None,\n\
         \x20   }}\n\
         }}\n"
    );
    // REUSE-IgnoreEnd
    let out = root().join("crates/rubricator/src/generated/mod.rs");
    std::fs::write(&out, code).map_err(|e| format!("{}: {e}", out.display()))
}

fn run(args: &[String]) -> Result<(), String> {
    let all = grammars()?;
    let names: Vec<String> = if args.is_empty() {
        all.clone()
    } else {
        args.to_vec()
    };
    let features = features()?;
    let mut errors = Vec::new();
    for name in &names {
        if let Err(e) = generate(name, &features) {
            errors.push(e);
        }
    }
    if let Err(e) = registry(&all, &features) {
        errors.push(e);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\nrubricator-gen: "))
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rubricator-gen: {e}");
            ExitCode::FAILURE
        }
    }
}
