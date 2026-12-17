// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The regular expressions of Pygments' analysers (`grammars/analysers.toml`,
//! from `scripts/snapshot_analysers.py`), as the data of a lexer without
//! states (`crates/rubricator/src/generated/analysers.bin`), which the
//! library always has: a choice of lexer must not depend on features.
//!
//! The patterns are named `CLASS.N` (the `N`th of the analyser of the lexer
//! class `CLASS`, from 0) and `util.NAME` (`pygments.util`'s). Those that
//! the analysers search for are searched for; `shebang_matches` and
//! `doctype_matches` get the patterns that they make of theirs. The lists
//! of words come in the order of the file.

use indexmap::IndexMap;
use serde::Deserialize;

use crate::grammar;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    util: IndexMap<String, Spec>,
    /// Lists of words, which the library has by their order.
    words: IndexMap<String, Vec<String>>,
    analysers: IndexMap<String, Analyser>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Analyser {
    patterns: Vec<Spec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    #[serde(rename = "use", default)]
    usage: Option<String>,
    pattern: String,
    flags: Vec<String>,
}

/// The pattern that the library matches for one of an analyser.
fn pattern(spec: &Spec) -> Result<grammar::Pattern, String> {
    let mut flags = spec.flags.clone();
    let (pattern, search) = match spec.usage.as_deref() {
        Some("search" | "findall") => (spec.pattern.clone(), true),
        Some("match") => (spec.pattern.clone(), false),
        // `shebang_matches`: the name of the interpreter, whole, maybe with
        // an extension of Windows'.
        Some("shebang") => {
            flags.push("i".to_owned());
            (format!(r"^{}(\.(exe|cmd|bat|bin))?$", spec.pattern), false)
        }
        // `doctype_matches`: the start of the name after `<!DOCTYPE`.
        Some("doctype") => {
            flags.push("i".to_owned());
            (spec.pattern.clone(), false)
        }
        other => return Err(format!("unknown use {other:?}")),
    };
    flags.sort();
    flags.dedup();
    Ok(grammar::Pattern {
        pattern,
        flags,
        search,
    })
}

/// The grammar of the analysers' patterns.
pub(crate) fn grammar(text: &str) -> Result<grammar::Grammar, String> {
    let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut patterns = IndexMap::new();
    // `pygments.util`'s, as its helpers use them (`split_path_re` splits,
    // which the library does by hand).
    for (name, spec) in &file.util {
        let search = match name.as_str() {
            "doctype_lookup" | "tag" => true,
            "xml_decl" => false,
            _ => continue,
        };
        patterns.insert(
            format!("util.{name}"),
            grammar::Pattern {
                pattern: spec.pattern.clone(),
                flags: spec.flags.clone(),
                search,
            },
        );
    }
    for (class, analyser) in &file.analysers {
        for (k, spec) in analyser.patterns.iter().enumerate() {
            let p = pattern(spec).map_err(|e| format!("{class}.{k}: {e}"))?;
            patterns.insert(format!("{class}.{k}"), p);
        }
    }
    Ok(grammar::Grammar {
        name: "analysers".to_owned(),
        class: String::new(),
        aliases: Vec::new(),
        filenames: Vec::new(),
        mimetypes: Vec::new(),
        flags: Vec::new(),
        extended: false,
        delegate: None,
        words: file.words,
        word_sources: IndexMap::new(),
        patterns,
        states: IndexMap::new(),
    })
}
