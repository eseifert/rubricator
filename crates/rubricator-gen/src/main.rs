// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Generates rubricator's lexers from the grammar snapshots of Pygments'
//! lexers (`grammars/NAME.toml`) into `crates/rubricator/src/generated/`
//! (the lexers on by default, and the list of all) and the data crates
//! (`crates/rubricator-data-*`, the data of the others).
//!
//! Usage: `cargo run -p rubricator-gen [NAME...]` (by default, the lexers
//! of all grammars, and the list of lexers, `generated/mod.rs`).
//!
//! Each pattern is parsed as Python's `re` parses it (`parse`), the rules
//! of each state become one nondeterministic automaton (`nfa`) and then a
//! deterministic one that finds the match Python's backtracking finds
//! (`dfa`); a lexer's automata and the actions of its rules are its data
//! (`emit`), written in a binary format (`model`) to `NAME.bin`, which the
//! library embeds, from its own crate or a data crate.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod analysers;
mod bases;
mod charset;
mod codec;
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
            && stem != "analysers"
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

/// The crates of the data of the lexers that are not on by default, by the
/// first letter of their module of Pygments (`lexers-MODULE`); a module
/// never spans two. Each stays well under crates.io's limit of 10 MB, so
/// that builds download only the data of the lexers they enable.
const DATA_CRATES: &[(&str, std::ops::RangeInclusive<char>)] = &[
    ("rubricator-data-1", 'a'..='c'),
    ("rubricator-data-2", 'd'..='j'),
    ("rubricator-data-3", 'k'..='o'),
    ("rubricator-data-4", 'p'..='z'),
];

/// Whether a grammar's lexer has data (`NAME.bin`): not if it delegates to
/// other lexers, or if a hand-written lexer without patterns replaces it.
fn has_data(grammar: &grammar::Grammar, extra: &grammar::Override) -> bool {
    grammar.delegate.is_none() && (extra.lexer.is_none() || !grammar.patterns.is_empty())
}

/// The crate that has the data of the lexer behind a feature: the library
/// for the lexers on by default, a data crate for the others.
fn data_crate(feature: &str) -> Result<&'static str, String> {
    let Some(module) = feature.strip_prefix("lexers-") else {
        return Ok("rubricator");
    };
    let first = module.chars().next().unwrap_or_default();
    DATA_CRATES
        .iter()
        .find(|(_, letters)| letters.contains(&first))
        .map(|&(krate, _)| krate)
        .ok_or_else(|| format!("no data crate for the module {module}"))
}

/// The directory of a crate's data (`NAME.bin`).
fn data_dir(krate: &str) -> String {
    if krate == "rubricator" {
        "crates/rubricator/src/generated".to_owned()
    } else {
        format!("crates/{krate}/src")
    }
}

/// The data of the lexer of a grammar, not compressed (see `model`).
fn generate(name: &str) -> Result<Vec<u8>, String> {
    let file = format!("grammars/{name}.toml");
    let grammar = load(name)?;
    let extra = load_override(name)?;
    // A hand-written lexer, or one that is another with changes of token
    // types, has only its start (`root`).
    let other = |other: &str| {
        let extra = load_override(other)?;
        if extra.lexer.is_some() || extra.derive.is_some() {
            Ok(vec!["root".to_owned()])
        } else {
            emit::reachable(&load(other)?, &extra.entries)
        }
    };
    let (model, _) =
        emit::lexer(&grammar, &extra, name, &other).map_err(|e| format!("{file}: {e}"))?;
    Ok(model.body())
}

/// Writes the data of the analysers' patterns (see `analysers`), if it
/// changed.
fn write_analysers() -> Result<(), String> {
    let file = "grammars/analysers.toml";
    let text = std::fs::read_to_string(root().join(file)).map_err(|e| format!("{file}: {e}"))?;
    let grammar = analysers::grammar(&text).map_err(|e| format!("{file}: {e}"))?;
    let other = |name: &str| Err(format!("the analysers use no lexer ({name})"));
    let (model, _) = emit::lexer(&grammar, &grammar::Override::default(), "analysers", &other)
        .map_err(|e| format!("{file}: {e}"))?;
    let data = model::encode(&model.body(), None);
    let out = root().join("crates/rubricator/src/generated/analysers.bin");
    if std::fs::read(&out).ok().as_deref() != Some(data.as_slice()) {
        std::fs::write(&out, data).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    Ok(())
}

/// The file of a lexer's data in its crate.
fn data_file(name: &str, krate: &str) -> PathBuf {
    root().join(format!("{}/{}.bin", data_dir(krate), module(name)))
}

/// The lexers with data, by grammar: their crates, and their data generated
/// for those named (all if none are), read from their files for the others
/// (as written before, decompressed after their old bases, so that they can
/// be compressed after other bases).
fn lexers(
    all: &[String],
    names: &[String],
    own: &BTreeSet<String>,
    features: &Features,
) -> Result<BTreeMap<String, bases::Lexer>, String> {
    let mut lexers = BTreeMap::new();
    let mut files = BTreeMap::new();
    for name in all {
        let grammar = load(name)?;
        let extra = load_override(name)?;
        if !has_data(&grammar, &extra) {
            continue;
        }
        let feature = feature_of(name, &grammar, &extra, own);
        let krate = data_crate(&feature)?;
        let body = if names.is_empty() || names.contains(name) {
            generate(name)?
        } else {
            if let Ok(data) = std::fs::read(data_file(name, krate)) {
                files.insert(name.clone(), data);
            }
            Vec::new()
        };
        let enabled = enabled(features, &feature);
        lexers.insert(
            name.clone(),
            bases::Lexer {
                krate,
                feature,
                enabled,
                body,
            },
        );
    }
    if names.is_empty() {
        return Ok(lexers);
    }
    // The old bases of the others may be among those generated.
    for name in names {
        if let Some(lexer) = lexers.get(name)
            && let Ok(data) = std::fs::read(data_file(name, lexer.krate))
        {
            files.insert(name.clone(), data);
        }
    }
    // Bases before the lexers that need them.
    let mut old: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for _ in 0..=bases::MAX_DEPTH {
        for (name, data) in &files {
            if !old.contains_key(name)
                && let Some((_, body)) = model::decode(data, |b| old.get(b).map(Vec::as_slice))
            {
                old.insert(name.clone(), body);
            }
        }
    }
    for (name, lexer) in &mut lexers {
        if !names.contains(name) {
            lexer.body = old
                .remove(name)
                .ok_or_else(|| format!("{name}: no data of this version, generate all"))?;
        }
    }
    Ok(lexers)
}

/// Writes the data of the lexers, each compressed after its base's (if it
/// changed: files keep their times otherwise).
fn write_data(
    lexers: &BTreeMap<String, bases::Lexer>,
    bases: &BTreeMap<String, String>,
) -> Result<(), String> {
    for (name, lexer) in lexers {
        let base = bases
            .get(name)
            .and_then(|b| Some((b.as_str(), lexers.get(b)?.body.as_slice())));
        let data = model::encode(&lexer.body, base);
        // What the library will read.
        let decoded = model::decode(&data, |b| Some(lexers.get(b)?.body.as_slice()));
        if decoded.is_none_or(|(_, body)| body != lexer.body) {
            return Err(format!("{name}: its data does not decode to it"));
        }
        let file = data_file(name, lexer.krate);
        if std::fs::read(&file).ok().as_deref() != Some(data.as_slice()) {
            std::fs::write(&file, data).map_err(|e| format!("{}: {e}", file.display()))?;
        }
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
    uses.extend(extra.derive.iter().cloned());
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

/// The features of the library's manifest (but `default` and `all`): a
/// feature per lexer built by default (the `default` list), a feature per
/// module of Pygments for the others (which also enables the features of the
/// module's lexers built by default), each enabling the features of the
/// lexers it uses and the data crate of its lexers.
fn features(grammars: &[String], named: &BTreeSet<String>) -> Result<Features, String> {
    let mut features: Features = BTreeMap::new();
    for name in grammars {
        let grammar = load(name)?;
        let extra = load_override(name)?;
        let feature = feature_of(name, &grammar, &extra, named);
        let mut deps = BTreeSet::new();
        // Only `dep:`, never a feature of the data crate (`krate?/...`),
        // which would put it into every user's `Cargo.lock` and download.
        let krate = data_crate(&feature)?;
        if has_data(&grammar, &extra) && krate != "rubricator" {
            deps.insert(format!("dep:{krate}"));
        }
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
    Ok(features)
}

/// The features of the library, by name, with what each enables.
type Features = BTreeMap<String, BTreeSet<String>>;

/// The features that a feature enables, itself included.
fn enabled(features: &Features, feature: &str) -> BTreeSet<String> {
    let mut all = BTreeSet::from([feature.to_owned()]);
    let mut todo = vec![feature.to_owned()];
    while let Some(f) = todo.pop() {
        for next in features.get(&f).into_iter().flatten() {
            if !next.starts_with("dep:") && all.insert(next.clone()) {
                todo.push(next.clone());
            }
        }
    }
    all
}

/// Writes the `[features]` of the library's manifest.
fn write_features(features: &Features, named: &BTreeSet<String>) -> Result<(), String> {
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
    for (feature, deps) in features {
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

/// The items of each data crate (`lib.rs`), by its name.
type CrateItems = BTreeMap<&'static str, String>;

/// The kind of a lexer, as `generated/mod.rs` writes it (its `Info`'s).
fn kind(
    grammar: &grammar::Grammar,
    extra: &grammar::Override,
    item: &str,
) -> Result<String, String> {
    Ok(match (&grammar.delegate, &extra.lexer) {
        (Some(delegate), _) => format!(
            "Kind::Delegate {{\n        root: &{},\n        language: &{},\n        needle: crate::Token::{},\n        stack: &{:?},\n    }}",
            module(&delegate.root).to_uppercase(),
            module(&delegate.language).to_uppercase(),
            tokens::variant(&delegate.needle)?,
            delegate
                .stack
                .clone()
                .unwrap_or_else(|| vec!["root".to_owned()])
        ),
        (None, Some(lexer)) => format!("Kind::Native(crate::custom::{lexer})"),
        (None, None) => match &extra.derive {
            Some(lexer) => format!(
                "Kind::Remapped {{\n        lexer: &{},\n        data: &{item}_DATA,\n    }}",
                module(lexer).to_uppercase()
            ),
            None => format!("Kind::Data(&{item}_DATA)"),
        },
    })
}

/// The features that build each lexer's data: its own, and those of the
/// lexers it is the base of (or the base of their base).
fn data_features<'a>(
    grammars: &'a [String],
    named: &BTreeSet<String>,
    bases: &'a BTreeMap<String, String>,
) -> Result<BTreeMap<&'a str, BTreeSet<String>>, String> {
    let mut features: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for name in grammars {
        let feature = feature_of(name, &load(name)?, &load_override(name)?, named);
        let mut next = Some(name);
        while let Some(lexer) = next {
            features.entry(lexer).or_default().insert(feature.clone());
            next = bases.get(lexer);
        }
    }
    Ok(features)
}

/// The condition of a lexer's data: one of the features of the lexers that
/// use it (its own, and those it is the base of).
fn data_cfg(features: &BTreeSet<String>) -> String {
    let any: Vec<String> = features
        .iter()
        .map(|f| format!("feature = {f:?}"))
        .collect();
    match any.as_slice() {
        [one] => format!("#[cfg({one})]"),
        _ => format!("#[cfg(any({}))]", any.join(", ")),
    }
}

/// The bytes of a lexer's data in `generated/mod.rs`: included from the
/// library's own file, or a static of a data crate, which is added to the
/// items of that crate.
fn data_bytes(
    grammar: &grammar::Grammar,
    feature: &str,
    module: &str,
    crates: &mut CrateItems,
) -> Result<String, String> {
    let krate = data_crate(feature)?;
    let item = module.to_uppercase();
    let bytes = if krate == "rubricator" {
        format!("include_bytes!(\"{module}.bin\")")
    } else {
        writeln!(
            crates.entry(krate).or_default(),
            "/// The data of Pygments' `{}`.\npub static {item}: &[u8] = include_bytes!(\"{module}.bin\");\n",
            grammar.class.rsplit('.').next().unwrap_or_default(),
        )
        .ok();
        format!("{}::{item}", krate.replace('-', "_"))
    };
    Ok(bytes)
}

/// `generated/mod.rs`: the data of the lexers and the list of them, each
/// behind the feature of its name; and the table of lexers. Returns the
/// items of each data crate.
fn registry(
    grammars: &[String],
    named: &BTreeSet<String>,
    bases: &BTreeMap<String, String>,
) -> Result<CrateItems, String> {
    let data_features = data_features(grammars, named, bases)?;
    let mut statics = String::new();
    let mut list = String::new();
    let mut arms = String::new();
    let mut grammar_arms = String::new();
    let mut data_list = String::new();
    let mut crates = BTreeMap::new();
    // The lexers that are always built.
    let mut rows: Vec<_> = [("Text only", "`text`"), ("Text output", "`output`")]
        .map(|(name, aliases)| (name.to_owned(), aliases.to_owned(), "(always)".to_owned()))
        .into();
    for name in grammars {
        let extra = load_override(name)?;
        let grammar = load(name)?;
        let feature = feature_of(name, &grammar, &extra, named);
        let module = module(name);
        let item = module.to_uppercase();
        let cfg = format!("#[cfg(feature = \"{feature}\")]");
        if has_data(&grammar, &extra) {
            let features = data_features
                .get(name.as_str())
                .cloned()
                .unwrap_or_default();
            let data_cfg = data_cfg(&features);
            let bytes = data_bytes(&grammar, &feature, &module, &mut crates)?;
            writeln!(
                statics,
                "{data_cfg}\npub(crate) static {item}_DATA: Data = Data::new({bytes});"
            )
            .ok();
            writeln!(data_list, "    {data_cfg}\n    ({name:?}, &{item}_DATA),").ok();
        }
        let kind = kind(&grammar, &extra, &item)?;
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
         pub(crate) static TEXT: Info = Info {{\n    name: \"Text only\",\n    aliases: &[\"text\"],\n    kind: Kind::Whole(crate::Token::Text),\n}};\n\n\
         /// Pygments' `OutputLexer`.\n\
         pub(crate) static OUTPUT: Info = Info {{\n    name: \"Text output\",\n    aliases: &[\"output\"],\n    kind: Kind::Whole(crate::Token::GenericOutput),\n}};\n\n\
         /// The patterns of Pygments' analysers, which choose among lexers\n\
         /// (always built).\n\
         pub(crate) static ANALYSERS: Data = Data::new(include_bytes!(\"analysers.bin\"));\n\n\
         {statics}\
         /// The lexers, by grammar.\n\
         pub(crate) static LEXERS: &[&Info] = &[\n    &TEXT,\n    &OUTPUT,\n{list}];\n\n\
         /// The data of the lexers, by grammar.\n\
         #[allow(dead_code)]\n\
         pub(crate) static DATA: &[(&str, &Data)] = &[\n{data_list}];\n\n\
         /// The lexer of an alias (in lowercase).\n\
         pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {{\n\
         \x20   match alias {{\n\
         \x20       \"text\" => Some(&TEXT),\n\
         \x20       \"output\" => Some(&OUTPUT),\n\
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
    lexer_table(rows)?;
    Ok(crates)
}

/// The `lib.rs` of a data crate: a static per lexer.
fn data_crate_lib(krate: &str, items: &str) -> Result<(), String> {
    let letters = DATA_CRATES
        .iter()
        .find(|(name, _)| *name == krate)
        .map(|(_, letters)| format!("{} to {}", letters.start(), letters.end()))
        .unwrap_or_default();
    // REUSE-IgnoreStart
    let code = format!(
        "// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>\n\
         // SPDX-License-Identifier: MIT OR Apache-2.0\n\n\
         //! The data of lexers of [rubricator](https://crates.io/crates/rubricator):\n\
         //! those that are not on by default, of Pygments' modules from {letters}.\n\
         //! rubricator depends on this crate for the features of these modules\n\
         //! (`lexers-*`), so that builds download only the data they need. It is\n\
         //! not meant to be used otherwise: its items change with every version.\n\
         //! Written by `rubricator-gen`; do not edit.\n\n\
         #![no_std]\n\n\
         {items}"
    );
    // REUSE-IgnoreEnd
    let out = root().join(format!("crates/{krate}/src/lib.rs"));
    std::fs::write(&out, code.trim_end().to_owned() + "\n")
        .map_err(|e| format!("{}: {e}", out.display()))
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
         default. The data of the others is in the crates `rubricator-data-1` to `-{}` \
         ([why](design.md#data-crates)), which Cargo downloads only for the features \
         that need them. Written by `rubricator-gen`; do not edit.\n\n\
         ## On by default\n\n\
         | Lexer | Aliases | Feature |\n|---|---|---|\n",
        rows.len(),
        default.len(),
        DATA_CRATES.len()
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
    let names = args.to_vec();
    let own = named_lexers()?;
    let mut errors = Vec::new();
    let features = features(&all, &own)?;
    let lexers = lexers(&all, &names, &own, &features)?;
    let bases = bases::choose(&lexers);
    if let Err(e) = write_data(&lexers, &bases) {
        errors.push(e);
    }
    if let Err(e) = write_analysers() {
        errors.push(e);
    }
    if let Err(e) = write_features(&features, &own) {
        errors.push(e);
    }
    match registry(&all, &own, &bases) {
        Ok(crates) => {
            for (krate, items) in crates {
                if let Err(e) = data_crate_lib(krate, &items) {
                    errors.push(e);
                }
            }
        }
        Err(e) => errors.push(e),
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
