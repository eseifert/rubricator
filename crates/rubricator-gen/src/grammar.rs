// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The grammar files (`grammars/NAME.toml`, written by
//! `scripts/snapshot.py`; see there for the fields).

use indexmap::IndexMap;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Grammar {
    pub(crate) name: String,
    pub(crate) class: String,
    #[allow(dead_code)]
    pub(crate) aliases: Vec<String>,
    #[allow(dead_code)]
    pub(crate) filenames: Vec<String>,
    #[allow(dead_code)]
    pub(crate) mimetypes: Vec<String>,
    pub(crate) flags: Vec<String>,
    pub(crate) states: IndexMap<String, Vec<Rule>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rule {
    pub(crate) pattern: String,
    pub(crate) token: Option<String>,
    pub(crate) groups: Option<Vec<Group>>,
    pub(crate) using: Option<String>,
    pub(crate) state: Option<Vec<String>>,
    pub(crate) callback: Option<String>,
    pub(crate) pop: Option<usize>,
    pub(crate) push: Option<Vec<String>>,
}

/// What `bygroups` does with a group.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Group {
    /// `false`: nothing (Pygments' `None`).
    Skip(bool),
    Token(String),
    Using {
        using: String,
        state: Option<Vec<String>>,
    },
    Callback {
        callback: String,
    },
}

pub(crate) fn load(text: &str) -> Result<Grammar, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}
