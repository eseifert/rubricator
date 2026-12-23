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
    pub(crate) aliases: Vec<String>,
    #[allow(dead_code)]
    pub(crate) filenames: Vec<String>,
    #[allow(dead_code)]
    pub(crate) mimetypes: Vec<String>,
    pub(crate) flags: Vec<String>,
    /// Whether it is an `ExtendedRegexLexer` (whose callbacks move the
    /// position and may change the stack themselves).
    #[serde(default)]
    pub(crate) extended: bool,
    /// What a `DelegatingLexer` delegates to (it has no states).
    pub(crate) delegate: Option<Delegate>,
    /// Lists of words the lexer's Python code uses (see the override).
    #[serde(default)]
    pub(crate) words: IndexMap<String, Vec<String>>,
    /// The named sources of the lists of words that the lexer's own options
    /// change (see `Override::word_option`).
    #[serde(default)]
    pub(crate) word_sources: IndexMap<String, WordSources>,
    /// Regular expressions of the lexer's Python code (see the override).
    #[serde(default)]
    pub(crate) patterns: IndexMap<String, Pattern>,
    /// None for a lexer written by hand (see the override).
    #[serde(default)]
    pub(crate) states: IndexMap<String, Vec<Rule>>,
}

/// The override file of a grammar (`grammars/NAME.override.toml`, written
/// by hand; see `scripts/snapshot.py`).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Override {
    /// The class of a lexer that is not one of Pygments' lexers by name (for
    /// the snapshot); it is not in the list of lexers.
    #[allow(dead_code)]
    pub(crate) class: Option<String>,
    /// The feature of such a lexer (that of the lexer that uses it).
    pub(crate) feature: Option<String>,
    /// The options such a lexer is made with (for the snapshot).
    #[allow(dead_code)]
    pub(crate) options: Option<toml::Table>,
    /// The hand-written lexer (a `lex` of `crate::custom`) in place of the
    /// whole of Pygments' lexer.
    pub(crate) lexer: Option<String>,
    /// The hand-written type (of `crate::custom`, with a default) of the
    /// context that the callbacks of an `ExtendedRegexLexer` share.
    pub(crate) context: Option<String>,
    /// States that hand-written code starts in (besides `root`).
    #[serde(default)]
    pub(crate) entries: Vec<String>,
    /// Whether rules with large bounds (`[\w.]{1,100}`) are gates without
    /// them in all states, not only in those that are too large otherwise:
    /// faster on real code, but more steps on long runs of characters.
    #[serde(default)]
    pub(crate) gate_bounds: bool,
    /// The stack of states that the lexer starts with, where its own
    /// `get_tokens_unprocessed` starts elsewhere than in `root` (as
    /// Inform 6 templates do).
    #[serde(default)]
    pub(crate) start: Vec<String>,
    /// The states that the lexer's own options put on top of its start
    /// (its own `get_tokens_unprocessed` pushes them).
    #[serde(default)]
    pub(crate) start_option: Vec<StartOption>,
    /// The grammars of the rules that the lexer's own options give it in
    /// place of these (C#'s `unicodelevel`).
    #[serde(default)]
    pub(crate) variant: Vec<Variant>,
    /// The hand-written filter of the tokens of the rules (a function of
    /// `crate::custom`), in place of the lexer's `get_tokens_unprocessed`.
    pub(crate) filter: Option<String>,
    /// Where the snapshot's lists of words come from (for the snapshot).
    #[allow(dead_code)]
    #[serde(default)]
    pub(crate) words: IndexMap<String, Vec<String>>,
    /// How the lexer's own options change its lists of words.
    #[serde(default)]
    pub(crate) word_option: Vec<WordOption>,
    /// The attributes with the lists Pygments makes with the default
    /// options (for the snapshot, which checks them).
    #[allow(dead_code)]
    #[serde(default)]
    pub(crate) word_defaults: IndexMap<String, String>,
    /// Where the snapshot's patterns come from (for the snapshot): an
    /// attribute, or a pattern put together from attributes.
    #[allow(dead_code)]
    #[serde(default)]
    pub(crate) patterns: IndexMap<String, toml::Value>,
    /// The hand-written functions (of `crate::custom`) for the lexer's
    /// callbacks, by their qualified names in Python; each gets the match's
    /// groups.
    #[serde(default)]
    pub(crate) callbacks: IndexMap<String, String>,
    /// The lexer that this one is, with the changes of token types of
    /// `remap`: for a Pygments class whose own `get_tokens_unprocessed`
    /// changes the types of the tokens of the lexer it derives from (as
    /// JSON-LD's of JSON's).
    pub(crate) derive: Option<String>,
    /// The grammars whose lexers the hand-written lexer uses.
    #[serde(default)]
    pub(crate) uses: Vec<String>,
    /// What the lexer's own `get_tokens_unprocessed` does to the tokens of
    /// its rules, where it only changes token types by lists of words: the
    /// first of these that applies to a token gives its type.
    #[serde(default)]
    pub(crate) remap: Vec<Remap>,
    /// The states a `DelegatingLexer`'s language lexer starts in (for the
    /// snapshot).
    #[allow(dead_code)]
    pub(crate) delegate_stack: Option<Vec<String>>,
}

impl Override {
    /// The states that the lexer, or hand-written code, starts in besides
    /// `root`.
    pub(crate) fn entry_states(&self) -> Vec<String> {
        self.start
            .iter()
            .chain(&self.entries)
            .chain(self.start_option.iter().map(|o| &o.state))
            .cloned()
            .collect()
    }
}

/// A state that a lexer's own option puts on top of its start (see
/// `Override::start_option`): where the option `option` is `value` (a
/// switch `true` or `false`, a choice in lowercase), the state `state`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartOption {
    pub(crate) option: String,
    pub(crate) value: String,
    pub(crate) state: String,
}

/// The named sources of a list of words, and its pieces: where each ends
/// (from the end of the one before) and the sources it is of.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WordSources {
    pub(crate) names: Vec<String>,
    pub(crate) pieces: Vec<Piece>,
}

/// A piece of a list of words (see `WordSources`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Piece {
    pub(crate) end: usize,
    pub(crate) sources: Vec<usize>,
}

/// How one of a lexer's own options changes a list of words (see
/// `Override::word_option`): `kind` `switch` (on or off; `invert` for the
/// other way round), `off` (a list of the sources to leave out), `only` (of
/// the sources to keep), `add` or `remove` (of words); `default` is
/// Pygments'; `sources` are those it has a say on (all if none).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WordOption {
    pub(crate) words: String,
    pub(crate) option: String,
    pub(crate) kind: String,
    pub(crate) default: toml::Value,
    #[serde(default)]
    pub(crate) sources: Vec<String>,
    #[serde(default)]
    pub(crate) invert: bool,
}

/// Other rules that a lexer's own option gives it (see
/// `Override::variant`): where the option `option` is `value` (a switch
/// `true` or `false`, a choice in lowercase), those of the grammar
/// `grammar` (a helper of the same class made with that option).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Variant {
    pub(crate) option: String,
    pub(crate) value: String,
    pub(crate) grammar: String,
}

/// A change of a token's type (see `Override::remap`): a token of one of
/// `tokens` (any if none) whose text, lowercased if `lowercase`, without
/// the characters of `strip` at its end, is in the list `words` (any text
/// if none) and contains `contains` gets the type `to`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Remap {
    #[serde(default)]
    pub(crate) tokens: Vec<String>,
    pub(crate) words: Option<String>,
    #[serde(default)]
    pub(crate) lowercase: bool,
    #[serde(default)]
    pub(crate) strip: String,
    #[serde(default)]
    pub(crate) contains: String,
    pub(crate) to: String,
}

/// The lexers of a `DelegatingLexer`, by the names of their grammars, and
/// the token type of what it gives the root lexer.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Delegate {
    pub(crate) root: String,
    pub(crate) language: String,
    pub(crate) needle: String,
    /// The states the language lexer starts in (`root` if none).
    pub(crate) stack: Option<Vec<String>>,
}

/// A regular expression of a lexer's Python code.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
// Named as the keys of the file.
#[allow(clippy::struct_field_names)]
pub(crate) struct Pattern {
    pub(crate) pattern: String,
    pub(crate) flags: Vec<String>,
    /// Whether it is searched for (as `re.search` does: anywhere from the
    /// position on), not matched at the position.
    #[serde(default)]
    pub(crate) search: bool,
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
    /// The values a callback closes over, by name.
    pub(crate) args: Option<IndexMap<String, toml::Value>>,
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
        args: Option<IndexMap<String, toml::Value>>,
    },
}

pub(crate) fn load(text: &str) -> Result<Grammar, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}

pub(crate) fn load_override(text: &str) -> Result<Override, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}
