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
//! (`dfa`); a lexer's automata and the actions of its rules are its data
//! (`emit`), written in a binary format (`model`) to `NAME.bin`, which the
//! library embeds.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod charset;
mod dfa;
mod emit;
mod grammar;
mod model;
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
            && !stem.ends_with(".override")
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
    name.replace(['-', '+', '.'], "_")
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

/// Writes the data of the lexer of a grammar (unless a hand-written lexer
/// without patterns replaces it, or it delegates to other lexers).
fn generate(name: &str) -> Result<(), String> {
    let file = format!("grammars/{name}.toml");
    let grammar = load(name)?;
    let extra = load_override(name)?;
    // A hand-written lexer needs data only for the patterns it uses.
    if extra.lexer.is_some() && grammar.patterns.is_empty() {
        return Ok(());
    }
    // A hand-written lexer has only its start (`root`).
    let other = |other: &str| {
        let extra = load_override(other)?;
        match extra.lexer {
            Some(_) => Ok(vec!["root".to_owned()]),
            None => emit::reachable(&load(other)?, &extra.entries),
        }
    };
    if grammar.delegate.is_none() {
        let (model, _) =
            emit::lexer(&grammar, &extra, name, &other).map_err(|e| format!("{file}: {e}"))?;
        let out = root().join(format!(
            "crates/rubricator/src/generated/{}.bin",
            module(name)
        ));
        std::fs::write(&out, model.encode()).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    Ok(())
}

/// The library's manifest.
fn manifest_path() -> PathBuf {
    root().join("crates/rubricator/Cargo.toml")
}

/// The lexers that have features of their own: those built by default (the
/// `default` feature of the library's manifest). The others are behind the
/// feature of their module of Pygments (`lexers-MODULE`).
fn named_lexers() -> Result<BTreeSet<String>, String> {
    let file = manifest_path();
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let manifest: toml::Table = toml::from_str(&text).map_err(|e| e.to_string())?;
    Ok(manifest
        .get("features")
        .and_then(|f| f.get("default"))
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect())
}

/// The feature of a grammar's lexer.
fn feature_of(
    name: &str,
    grammar: &grammar::Grammar,
    extra: &grammar::Override,
    named: &BTreeSet<String>,
) -> String {
    if let Some(feature) = &extra.feature {
        return feature.clone();
    }
    if named.contains(name) {
        return name.to_owned();
    }
    let module = grammar.class.rsplit('.').nth(1).unwrap_or("other");
    format!("lexers-{module}")
}

/// The grammars whose lexers a grammar's lexer uses.
fn uses_of(grammar: &grammar::Grammar, extra: &grammar::Override) -> BTreeSet<String> {
    let mut uses: BTreeSet<String> = extra.uses.iter().cloned().collect();
    if let Some(delegate) = &grammar.delegate {
        uses.insert(delegate.root.clone());
        uses.insert(delegate.language.clone());
    }
    for rule in grammar.states.values().flatten() {
        if let Some(using) = &rule.using {
            uses.insert(using.clone());
        }
        for group in rule.groups.iter().flatten() {
            if let grammar::Group::Using { using, .. } = group {
                uses.insert(using.clone());
            }
        }
    }
    uses.remove("this");
    uses
}

/// The `[features]` of the library's manifest, written again: a feature per
/// lexer built by default (the `default` list), a feature per module of
/// Pygments for the others (which also enables the features of the module's
/// lexers built by default), each enabling the features of the lexers it
/// uses, and `all`.
fn write_features(grammars: &[String], named: &BTreeSet<String>) -> Result<(), String> {
    let mut features: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for name in grammars {
        let grammar = load(name)?;
        let extra = load_override(name)?;
        let feature = feature_of(name, &grammar, &extra, named);
        let mut deps = BTreeSet::new();
        for used in uses_of(&grammar, &extra) {
            let used_feature = feature_of(&used, &load(&used)?, &load_override(&used)?, named);
            if used_feature != feature {
                deps.insert(used_feature);
            }
        }
        // The feature of the module of a lexer built by default enables it
        // too: a module's feature has all of its lexers (and it stays when
        // they all become defaults).
        if extra.feature.is_none() && named.contains(name) {
            let module = grammar.class.rsplit('.').nth(1).unwrap_or("other");
            features
                .entry(format!("lexers-{module}"))
                .or_default()
                .insert(feature.clone());
        }
        features.entry(feature).or_default().extend(deps);
    }
    let list = |items: &mut dyn Iterator<Item = &String>| {
        items
            .map(|i| format!("{i:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let key = |k: &str| {
        if k.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            k.to_owned()
        } else {
            format!("{k:?}")
        }
    };
    let mut table = String::from(
        "[features]\n\
         # Written by rubricator-gen (from `default` and the grammars); edit only\n\
         # `default`. A feature per lexer built by default, named after its grammar\n\
         # (`grammars/NAME.toml`); the other lexers by their module of Pygments.\n",
    );
    writeln!(table, "default = [{}]", list(&mut named.iter())).ok();
    writeln!(table, "all = [{}]", list(&mut features.keys())).ok();
    for (feature, deps) in &features {
        writeln!(table, "{} = [{}]", key(feature), list(&mut deps.iter())).ok();
    }
    let file = manifest_path();
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let start = text
        .find("[features]")
        .ok_or("no [features] in the manifest")?;
    let end = text
        .get(start..)
        .and_then(|rest| rest.find("\n[dependencies]"))
        .map(|i| start + i + 1)
        .ok_or("no [dependencies] after [features] in the manifest")?;
    let mut out = String::new();
    out.push_str(text.get(..start).unwrap_or_default());
    out.push_str(&table);
    out.push('\n');
    out.push_str(text.get(end..).unwrap_or_default());
    std::fs::write(&file, out).map_err(|e| format!("{}: {e}", file.display()))
}

/// `generated/mod.rs`: the data of the lexers and the list of them, each
/// behind the feature of its name.
fn registry(grammars: &[String], named: &BTreeSet<String>) -> Result<(), String> {
    let mut statics = String::new();
    let mut list = String::new();
    let mut arms = String::new();
    let mut grammar_arms = String::new();
    let mut data_list = String::new();
    let mut rows = vec![(
        "Text only".to_owned(),
        "`text`".to_owned(),
        "(always)".to_owned(),
    )];
    for name in grammars {
        let extra = load_override(name)?;
        let grammar = load(name)?;
        let feature = feature_of(name, &grammar, &extra, named);
        let module = module(name);
        let item = module.to_uppercase();
        let cfg = format!("#[cfg(feature = \"{feature}\")]");
        let data =
            grammar.delegate.is_none() && (extra.lexer.is_none() || !grammar.patterns.is_empty());
        if data {
            writeln!(
                statics,
                "{cfg}\npub(crate) static {item}_DATA: Data = Data::new(include_bytes!(\"{module}.bin\"));"
            )
            .ok();
            writeln!(data_list, "    {cfg}\n    ({name:?}, &{item}_DATA),").ok();
        }
        let kind = match (&grammar.delegate, &extra.lexer) {
            (Some(delegate), _) => format!(
                "Kind::Delegate {{\n        root: &{},\n        language: &{},\n        needle: crate::Token::{},\n        stack: &{:?},\n    }}",
                self::module(&delegate.root).to_uppercase(),
                self::module(&delegate.language).to_uppercase(),
                tokens::variant(&delegate.needle)?,
                delegate
                    .stack
                    .clone()
                    .unwrap_or_else(|| vec!["root".to_owned()])
            ),
            (None, Some(lexer)) => format!("Kind::Native(crate::custom::{lexer})"),
            (None, None) => format!("Kind::Data(&{item}_DATA)"),
        };
        let aliases: Vec<String> = grammar.aliases.iter().map(|a| format!("{a:?}")).collect();
        writeln!(
            statics,
            "/// Pygments' `{}`.\n{cfg}\npub(crate) static {item}: Info = Info {{\n    name: {:?},\n    aliases: &[{}],\n    kind: {kind},\n}};\n",
            grammar.class.rsplit('.').next().unwrap_or_default(),
            grammar.name,
            aliases.join(", ")
        )
        .ok();
        writeln!(
            grammar_arms,
            "        {cfg}\n        {name:?} => Some(&{item}),"
        )
        .ok();
        if extra.feature.is_some() {
            // Used by another lexer only.
            continue;
        }
        writeln!(list, "    {cfg}\n    &{item},").ok();
        let quoted: Vec<String> = grammar.aliases.iter().map(|a| format!("`{a}`")).collect();
        rows.push((
            grammar.name.replace('|', "\\|"),
            quoted.join(", "),
            format!("`{feature}`"),
        ));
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
         //! The lexers: the data generated from Pygments' grammars by\n\
         //! `rubricator-gen` (`NAME.bin`), hand-written ones and those that\n\
         //! delegate to others, each behind its Cargo feature; do not edit.\n\n\
         #![allow(clippy::too_many_lines)]\n\n\
         #[allow(unused_imports)]\n\
         use crate::data::Data;\n\
         use crate::engine::{{Info, Kind}};\n\n\
         /// Pygments' `TextLexer`.\n\
         pub(crate) static TEXT: Info = Info {{\n    name: \"Text only\",\n    aliases: &[\"text\"],\n    kind: Kind::Text,\n}};\n\n\
         {statics}\
         /// The lexers, by grammar.\n\
         pub(crate) static LEXERS: &[&Info] = &[\n    &TEXT,\n{list}];\n\n\
         /// The data of the lexers, by grammar.\n\
         #[allow(dead_code)]\n\
         pub(crate) static DATA: &[(&str, &Data)] = &[\n{data_list}];\n\n\
         /// The lexer of an alias (in lowercase).\n\
         pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {{\n\
         \x20   match alias {{\n\
         \x20       \"text\" => Some(&TEXT),\n\
         {arms}\
         \x20       _ => None,\n\
         \x20   }}\n\
         }}\n\n\
         /// The lexer of a grammar (`grammars/NAME.toml`), also those that\n\
         /// other lexers use only.\n\
         pub(crate) fn by_grammar(name: &str) -> Option<&'static Info> {{\n\
         \x20   match name {{\n\
         {grammar_arms}\
         \x20       _ => None,\n\
         \x20   }}\n\
         }}\n"
    );
    // REUSE-IgnoreEnd
    let out = root().join("crates/rubricator/src/generated/mod.rs");
    std::fs::write(&out, code).map_err(|e| format!("{}: {e}", out.display()))?;
    lexer_table(rows)
}

/// `docs/lexers.md`: the lexers on by default, then all, with their aliases
/// and features.
fn lexer_table(mut rows: Vec<(String, String, String)>) -> Result<(), String> {
    rows.sort_by_key(|row| row.0.to_lowercase());
    // The features of the lexers that are not on by default are those of
    // Pygments' modules.
    let default: Vec<_> = rows
        .iter()
        .filter(|(_, _, feature)| !feature.starts_with("`lexers-"))
        .collect();
    let mut text = format!(
        "# Lexers\n\n\
         rubricator has {} of Pygments' lexers. Each is known by Pygments' name and \
         aliases (`Lexer::by_name`), and is built with the Cargo feature named here: \
         the {} lexers on by default each with a feature of its own (the features in \
         `default`), the others with a feature per module of Pygments (`lexers-*`, \
         which also enables the module's lexers on by default); `all` enables every \
         lexer. [design.md](design.md#lexers-on-by-default) says why these are on by \
         default. Written by `rubricator-gen`; do not edit.\n\n\
         ## On by default\n\n\
         | Lexer | Aliases | Feature |\n|---|---|---|\n",
        rows.len(),
        default.len()
    );
    for (name, aliases, feature) in &default {
        writeln!(text, "| {name} | {aliases} | {feature} |").ok();
    }
    text.push_str("\n## All lexers\n\n| Lexer | Aliases | Feature |\n|---|---|---|\n");
    for (name, aliases, feature) in &rows {
        writeln!(text, "| {name} | {aliases} | {feature} |").ok();
    }
    let out = root().join("docs/lexers.md");
    std::fs::write(&out, text).map_err(|e| format!("{}: {e}", out.display()))
}

fn run(args: &[String]) -> Result<(), String> {
    let all = grammars()?;
    let names: Vec<String> = if args.is_empty() {
        all.clone()
    } else {
        args.to_vec()
    };
    let own = named_lexers()?;
    let mut errors = Vec::new();
    for name in &names {
        if let Err(e) = generate(name) {
            errors.push(e);
        }
    }
    if let Err(e) = write_features(&all, &own) {
        errors.push(e);
    }
    if let Err(e) = registry(&all, &own) {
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
