// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-FileCopyrightText: 2012 Nokia Siemens Networks Oyj
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause AND Apache-2.0

//! Pygments' `RobotFrameworkLexer`, which is Python code, not rules: rows
//! split into cells (at two spaces or more, or at pipes), each cell's type
//! by the table it is in (settings, variables, test cases, keywords) and
//! its place in the row, and variables (`${name}`, `@{list}[0]`) in cells.
//!
//! The lexer sets its option `tabsize` to 2, so Pygments lexes the text
//! with its tabs expanded; this lexes the expanded text too and gives the
//! tokens the characters of the text they come from. A tab is never part of
//! a cell's text where it expands to two spaces (two spaces separate cells),
//! so a token never ends within the spaces of a tab. Each row ends in a line
//! end of the type of the row's last separator, where Pygments yields `\n`
//! for the end of each line `splitlines` finds.

use crate::Token;
use crate::engine::Cx;

const HEADING: Token = Token::GenericHeading;
const SETTING: Token = Token::KeywordNamespace;
const IMPORT: Token = Token::NameNamespace;
const TC_KW_NAME: Token = Token::GenericSubheading;
const KEYWORD: Token = Token::NameFunction;
const ARGUMENT: Token = Token::String;
const VARIABLE: Token = Token::NameVariable;
const COMMENT: Token = Token::Comment;
const SEPARATOR: Token = Token::Punctuation;
const SYNTAX: Token = Token::Punctuation;
const GHERKIN: Token = Token::GenericEmph;
const ERROR: Token = Token::Error;

/// How deep variables are tokenized within each other (in their bases and
/// indexes); beyond, a base is a variable's name as it is (Python's
/// recursion ends at about this depth).
const MAX_DEPTH: usize = 900;

/// `normalize`: lowercase, without spaces and the characters of `remove`.
fn normalize(s: &str, remove: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|&c| c != ' ' && !remove.contains(c))
        .collect()
}

/// Pieces of a cell (they make up its text) and their types.
type Pieces = Vec<(String, Token)>;

fn one(value: &str, token: Token) -> Pieces {
    vec![(value.to_owned(), token)]
}

/// `GherkinTokenizer`: a cell, with a `Given `, `When `, ... prefix apart.
fn gherkin(value: &str, token: Token) -> Pieces {
    let found = ["given", "when", "then", "and", "but"]
        .iter()
        .find_map(|word| {
            let head = value.get(..word.len())?;
            (head.eq_ignore_ascii_case(word) && value.get(word.len()..)?.starts_with(' '))
                .then_some(word.len() + 1)
        });
    match found {
        Some(end) => vec![
            (value.get(..end).unwrap_or_default().to_owned(), GHERKIN),
            (value.get(end..).unwrap_or_default().to_owned(), token),
        ],
        None => one(value, token),
    }
}

/// A variable in a string, as `VariableSplitter` finds it (in characters):
/// where it starts and ends, its identifier, its base and its index (of a
/// list or dictionary variable).
struct Var {
    start: usize,
    end: usize,
    identifier: char,
    base: (usize, usize),
    index: Option<(usize, usize)>,
}

/// `_is_escaped`: whether an odd number of backslashes come before `i`.
fn escaped(s: &[char], mut i: usize) -> bool {
    let mut escaped = false;
    while i > 0 && s.get(i - 1) == Some(&'\\') {
        i -= 1;
        escaped = !escaped;
    }
    escaped
}

/// The states of `VariableSplitter`'s scan.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Variable,
    InternalStart,
    WaitingIndex,
    Index,
}

/// `VariableSplitter(string, identifiers)`: the first variable in `s`, if
/// any.
fn split_variable(s: &[char], identifiers: &str, cx: &mut Cx<'_>) -> Option<Var> {
    cx.fuel = cx.fuel.saturating_sub(s.len());
    // `_find_variable`: the last `}` that is not escaped, and the first `{`
    // before it after an identifier that is not escaped.
    let mut limit = s.len();
    let max_end = loop {
        let i = s.get(..limit)?.iter().rposition(|&c| c == '}')?;
        if !escaped(s, i) {
            break i;
        }
        limit = i;
    };
    let mut from = 1;
    let start = loop {
        let brace = from + s.get(from..max_end)?.iter().position(|&c| c == '{')?;
        let i = brace.checked_sub(1)?;
        if s.get(i).is_some_and(|&c| identifiers.contains(c)) && !escaped(s, i) {
            break i;
        }
        from = i + 2;
    };
    // `_split`: the variable's characters, then those of its index.
    let identifier = *s.get(start)?;
    let mut chars = 2;
    let mut index_chars = 0;
    let mut index_closed = false;
    let mut open = 1;
    let mut state = State::Variable;
    for (i, &c) in s.iter().enumerate().skip(start + 2) {
        match state {
            State::Variable | State::InternalStart => {
                if state == State::InternalStart && c == '{' {
                    chars += 1;
                    open += 1;
                    state = State::Variable;
                } else {
                    state = State::Variable;
                    chars += 1;
                    if c == '}' && !escaped(s, i) {
                        open -= 1;
                        if open == 0 {
                            if !matches!(identifier, '@' | '&') {
                                break;
                            }
                            state = State::WaitingIndex;
                        }
                    } else if identifiers.contains(c) {
                        state = State::InternalStart;
                    }
                }
            }
            State::WaitingIndex => {
                if c != '[' {
                    break;
                }
                index_chars += 1;
                state = State::Index;
            }
            State::Index => {
                index_chars += 1;
                if c == ']' {
                    index_closed = true;
                    break;
                }
            }
        }
        if i == max_end && !matches!(state, State::WaitingIndex | State::Index) {
            break;
        }
    }
    let end = start + chars;
    let index = (index_closed && index_chars > 0).then_some((end + 1, end + index_chars - 1));
    Some(Var {
        start,
        end: end + if index.is_some() { index_chars } else { 0 },
        identifier,
        base: (start + 2, end - 1),
        index,
    })
}

/// `Tokenizer._is_assign`: whether a value is a variable alone (maybe
/// before `=`).
fn is_assign(value: &str, cx: &mut Cx<'_>) -> bool {
    let value = match value.strip_suffix('=') {
        Some(v) => v.trim_matches(super::is_space),
        None => value,
    };
    let chars: Vec<char> = value.chars().collect();
    split_variable(&chars, "$@&", cx).is_some_and(|v| v.start == 0 && v.end == chars.len())
}

/// `VariableTokenizer.tokenize`: the variables in a piece of a cell, one
/// after the other, with their syntax apart (the variables in their bases
/// and indexes too).
fn variables(mut s: &[char], token: Token, depth: usize, cx: &mut Cx<'_>, out: &mut Pieces) {
    fn push(value: &[char], token: Token, out: &mut Pieces) {
        if !value.is_empty() {
            out.push((value.iter().collect(), token));
        }
    }
    loop {
        let var = if token == COMMENT || token == ERROR || depth >= MAX_DEPTH || cx.fuel == 0 {
            None
        } else {
            split_variable(s, "$@%&", cx)
        };
        let Some(var) = var else {
            push(s, token, out);
            return;
        };
        push(s.get(..var.start).unwrap_or_default(), token, out);
        push(&[var.identifier, '{'], SYNTAX, out);
        variables(
            s.get(var.base.0..var.base.1).unwrap_or_default(),
            VARIABLE,
            depth + 1,
            cx,
            out,
        );
        push(&['}'], SYNTAX, out);
        if let Some((a, e)) = var.index {
            push(&['['], SYNTAX, out);
            variables(
                s.get(a..e).unwrap_or_default(),
                VARIABLE,
                depth + 1,
                cx,
                out,
            );
            push(&[']'], SYNTAX, out);
        }
        s = s.get(var.end..).unwrap_or_default();
    }
}

/// Which setter a `Setting` calls with its second value.
#[derive(Clone, Copy, PartialEq)]
enum Setter {
    /// `TestCaseTable.set_default_template` (of `Test Template`).
    Default,
    /// `TestCaseTable.set_test_template` (of `[Template]`).
    Test,
}

/// The settings a `Setting` knows (`Setting`, `TestCaseSetting`,
/// `KeywordSetting`).
#[derive(Clone, Copy, PartialEq)]
enum Flavor {
    Suite,
    TestCase,
    Keyword,
}

impl Flavor {
    fn keyword_settings(self) -> &'static [&'static str] {
        match self {
            Flavor::Suite => &[
                "suitesetup",
                "suiteprecondition",
                "suiteteardown",
                "suitepostcondition",
                "testsetup",
                "tasksetup",
                "testprecondition",
                "testteardown",
                "taskteardown",
                "testpostcondition",
                "testtemplate",
                "tasktemplate",
            ],
            Flavor::TestCase => &[
                "setup",
                "precondition",
                "teardown",
                "postcondition",
                "template",
            ],
            Flavor::Keyword => &["teardown"],
        }
    }

    fn import_settings(self) -> &'static [&'static str] {
        match self {
            Flavor::Suite => &["library", "resource", "variables"],
            Flavor::TestCase | Flavor::Keyword => &[],
        }
    }

    fn other_settings(self) -> &'static [&'static str] {
        match self {
            Flavor::Suite => &[
                "documentation",
                "metadata",
                "forcetags",
                "defaulttags",
                "testtimeout",
                "tasktimeout",
            ],
            Flavor::TestCase => &["documentation", "tags", "timeout"],
            Flavor::Keyword => &["documentation", "arguments", "return", "timeout", "tags"],
        }
    }
}

/// The tokenizers of cells (`Tokenizer` and its subclasses).
enum Kind {
    Comment,
    Setting {
        flavor: Flavor,
        setter: Option<Setter>,
        custom: Option<Box<Tokenizer>>,
    },
    Import,
    Variable,
    KeywordCall {
        keyword_found: bool,
        assigns: usize,
    },
    TemplatedKeywordCall,
    ForLoop {
        in_arguments: bool,
    },
}

struct Tokenizer {
    index: usize,
    kind: Kind,
}

/// What tokenizing a cell asks the test cases table to set (a setter's
/// call): which template, and whether it is set.
type SetTemplate = Option<(Setter, bool)>;

/// `_is_template_set`.
fn template_set(template: &str) -> bool {
    !matches!(
        normalize(template, "").as_str(),
        "" | "\\" | "none" | "${empty}"
    )
}

impl Tokenizer {
    fn new(kind: Kind) -> Self {
        Tokenizer { index: 0, kind }
    }

    fn setting(flavor: Flavor, setter: Option<Setter>) -> Self {
        Tokenizer::new(Kind::Setting {
            flavor,
            setter,
            custom: None,
        })
    }

    /// The types of the tokenizer by index (`_tokens`), the last for the
    /// rest.
    fn by_index(tokens: &[Token], index: usize) -> Token {
        tokens
            .get(index.min(tokens.len().saturating_sub(1)))
            .copied()
            .unwrap_or(ERROR)
    }

    /// `tokenize`: the pieces of a value.
    fn tokenize(&mut self, value: &str, cx: &mut Cx<'_>, set: &mut SetTemplate) -> Pieces {
        let index = self.index;
        self.index += 1;
        match &mut self.kind {
            Kind::Comment => one(value, COMMENT),
            Kind::Import => one(value, Tokenizer::by_index(&[IMPORT, ARGUMENT], index)),
            Kind::TemplatedKeywordCall => one(value, ARGUMENT),
            Kind::Variable => {
                if index == 0 && !is_assign(value, cx) {
                    one(value, ERROR)
                } else {
                    one(value, Tokenizer::by_index(&[SYNTAX, ARGUMENT], index))
                }
            }
            Kind::ForLoop { in_arguments } => {
                let token = if *in_arguments { ARGUMENT } else { SYNTAX };
                if matches!(value.to_uppercase().as_str(), "IN" | "IN RANGE") {
                    *in_arguments = true;
                }
                one(value, token)
            }
            Kind::KeywordCall {
                keyword_found,
                assigns,
            } => {
                if !*keyword_found && is_assign(value, cx) {
                    *assigns += 1;
                    one(value, SYNTAX)
                } else if *keyword_found {
                    one(
                        value,
                        Tokenizer::by_index(&[KEYWORD, ARGUMENT], index - *assigns),
                    )
                } else {
                    *keyword_found = true;
                    gherkin(value, KEYWORD)
                }
            }
            Kind::Setting {
                flavor,
                setter,
                custom,
            } => {
                let (flavor, setter) = (*flavor, *setter);
                if flavor != Flavor::Suite && index == 0 {
                    // `TestCaseSetting`: the name in brackets.
                    let inner = value
                        .get(1..value.len().saturating_sub(1))
                        .unwrap_or_default();
                    let token = setting_name(flavor, inner, custom);
                    return vec![
                        ("[".to_owned(), SYNTAX),
                        (inner.to_owned(), token),
                        ("]".to_owned(), SYNTAX),
                    ];
                }
                if index == 1
                    && let Some(setter) = setter
                {
                    *set = Some((setter, template_set(value)));
                }
                if index == 0 {
                    one(value, setting_name(flavor, value, custom))
                } else if let Some(custom) = custom {
                    custom.tokenize(value, cx, set)
                } else {
                    one(value, Tokenizer::by_index(&[SETTING, ARGUMENT], index))
                }
            }
        }
    }
}

/// `Setting._tokenize` of a setting's name: the tokenizer of its values
/// for keywords and imports, an error if the setting is unknown.
fn setting_name(flavor: Flavor, name: &str, custom: &mut Option<Box<Tokenizer>>) -> Token {
    let normalized = normalize(name, "");
    if flavor.keyword_settings().contains(&normalized.as_str()) {
        *custom = Some(Box::new(Tokenizer::new(Kind::KeywordCall {
            keyword_found: true,
            assigns: 0,
        })));
    } else if flavor.import_settings().contains(&normalized.as_str()) {
        *custom = Some(Box::new(Tokenizer::new(Kind::Import)));
    } else if !flavor.other_settings().contains(&normalized.as_str()) {
        return ERROR;
    }
    SETTING
}

/// The kinds of tables.
#[derive(Clone, Copy, PartialEq)]
enum TableKind {
    Unknown,
    Variables,
    Settings,
    TestCases,
    Keywords,
}

/// A table (`_Table` and its subclasses): its tokenizer, the one of the
/// row before (for `...`), whether the values so far on the row are empty,
/// and the templates of test cases.
struct Table {
    kind: TableKind,
    tokenizer: Tokenizer,
    prev: Option<Tokenizer>,
    row_empty: bool,
    test_template: Option<bool>,
    default_template: Option<bool>,
}

impl Table {
    fn new(kind: TableKind) -> Self {
        let mut table = Table {
            kind,
            tokenizer: Tokenizer::new(Kind::Comment),
            prev: None,
            row_empty: true,
            test_template: None,
            default_template: None,
        };
        table.tokenizer = table.fresh();
        table
    }

    /// `_tokenizer_class()`.
    fn fresh(&self) -> Tokenizer {
        let keyword_call = || {
            Tokenizer::new(Kind::KeywordCall {
                keyword_found: false,
                assigns: 0,
            })
        };
        match self.kind {
            TableKind::Unknown => Tokenizer::new(Kind::Comment),
            TableKind::Variables => Tokenizer::new(Kind::Variable),
            TableKind::Settings => Tokenizer::setting(Flavor::Suite, None),
            TableKind::Keywords => keyword_call(),
            TableKind::TestCases => {
                if self.test_template == Some(true)
                    || (self.default_template == Some(true) && self.test_template != Some(false))
                {
                    Tokenizer::new(Kind::TemplatedKeywordCall)
                } else {
                    keyword_call()
                }
            }
        }
    }

    /// `end_row`: a new tokenizer, the old one kept for `...`.
    fn end_row(&mut self) {
        let fresh = self.fresh();
        self.prev = Some(std::mem::replace(&mut self.tokenizer, fresh));
        self.row_empty = true;
    }

    /// `_Table.tokenize`: the pieces of a value at `index` of the row.
    fn tokenize(
        &mut self,
        value: &str,
        index: usize,
        cx: &mut Cx<'_>,
        set: &mut SetTemplate,
    ) -> Pieces {
        let continues = self.kind != TableKind::Unknown
            && (index > 0 || !matches!(self.kind, TableKind::TestCases | TableKind::Keywords))
            && value == "..."
            && self.row_empty;
        let pieces = if continues {
            if let Some(prev) = self.prev.take() {
                self.tokenizer = prev;
            }
            one(value, SYNTAX)
        } else {
            self.cell(value, index, cx, set)
        };
        self.row_empty &= matches!(value, "" | "\\");
        pieces
    }

    /// `_tokenize` of each kind of table.
    fn cell(
        &mut self,
        value: &str,
        index: usize,
        cx: &mut Cx<'_>,
        set: &mut SetTemplate,
    ) -> Pieces {
        match self.kind {
            TableKind::Settings if index == 0 && normalize(value, "") == "testtemplate" => {
                self.tokenizer = Tokenizer::setting(Flavor::Suite, Some(Setter::Default));
            }
            TableKind::TestCases | TableKind::Keywords => {
                if index == 0 {
                    if !value.is_empty() {
                        self.test_template = None;
                    }
                    return gherkin(value, TC_KW_NAME);
                }
                let flavor = if self.kind == TableKind::Keywords {
                    Flavor::Keyword
                } else {
                    Flavor::TestCase
                };
                if index == 1 && value.starts_with('[') && value.ends_with(']') {
                    if self.kind == TableKind::TestCases && normalize(value, "") == "[template]" {
                        self.test_template = Some(false);
                        self.tokenizer = Tokenizer::setting(flavor, Some(Setter::Test));
                    } else {
                        self.tokenizer = Tokenizer::setting(flavor, None);
                    }
                }
                if index == 1 && value.starts_with(':') && normalize(value, ":") == "for" {
                    self.tokenizer = Tokenizer::new(Kind::ForLoop {
                        in_arguments: false,
                    });
                }
                if index == 1 && matches!(value, "" | "\\") {
                    return one(value, SYNTAX);
                }
            }
            _ => {}
        }
        self.tokenizer.tokenize(value, cx, set)
    }
}

/// `RowSplitter.split`: the separators and cells of a row (from a
/// separator on, alternating), and its line end.
fn split_row(row: &str) -> Vec<&str> {
    let mut out = Vec::new();
    if row.starts_with("| ") {
        split_pipes(row, &mut out);
    } else {
        // `( {2,})`: runs of two spaces or more.
        out.push("");
        let mut cell = 0;
        let mut i = 0;
        let b = row.as_bytes();
        while i < b.len() {
            if b.get(i) == Some(&b' ') && b.get(i + 1) == Some(&b' ') {
                let end = i + b
                    .get(i..)
                    .map_or(0, |r| r.iter().take_while(|&&c| c == b' ').count());
                out.push(row.get(cell..i).unwrap_or_default());
                out.push(row.get(i..end).unwrap_or_default());
                cell = end;
                i = end;
            } else {
                i += 1;
            }
        }
        out.push(row.get(cell..).unwrap_or_default());
    }
    out
}

/// The first match of `((?:^| +)\|(?: +|$))` in `s`: its start and end.
fn pipe(s: &str) -> Option<(usize, usize)> {
    let b = s.as_bytes();
    let mut p = 0;
    while p < b.len() {
        // `^` or a run of spaces before a `|`.
        let spaces = b
            .get(p..)
            .map_or(0, |r| r.iter().take_while(|&&c| c == b' ').count());
        let bar = p + spaces;
        if (spaces > 0 || p == 0) && b.get(bar) == Some(&b'|') {
            let after = b
                .get(bar + 1..)
                .map_or(0, |r| r.iter().take_while(|&&c| c == b' ').count());
            if after > 0 || bar + 1 == b.len() {
                return Some((p, bar + 1 + after));
            }
        }
        p += spaces.max(1);
    }
    None
}

/// `_split_from_pipes`.
fn split_pipes<'a>(row: &'a str, out: &mut Vec<&'a str>) {
    let Some((_, end)) = pipe(row) else {
        out.push("");
        out.push(row);
        return;
    };
    out.push(row.get(..end).unwrap_or_default());
    let mut rest = row.get(end..).unwrap_or_default();
    while let Some((a, e)) = pipe(rest) {
        out.push(rest.get(..a).unwrap_or_default());
        out.push(rest.get(a..e).unwrap_or_default());
        rest = rest.get(e..).unwrap_or_default();
    }
    out.push(rest);
}

/// `RowTokenizer`: the tables, by name, and the current one.
struct Rows {
    current: TableKind,
    unknown: Table,
    settings: Table,
    variables: Table,
    test_cases: Table,
    keywords: Table,
}

impl Rows {
    fn table(&mut self) -> &mut Table {
        match self.current {
            TableKind::Unknown => &mut self.unknown,
            TableKind::Settings => &mut self.settings,
            TableKind::Variables => &mut self.variables,
            TableKind::TestCases => &mut self.test_cases,
            TableKind::Keywords => &mut self.keywords,
        }
    }

    /// `_start_table`: the table a heading names (a new unknown one if none).
    fn start(&mut self, heading: &str) {
        self.current = match normalize(heading, "*").as_str() {
            "settings" | "setting" | "metadata" => TableKind::Settings,
            "variables" | "variable" => TableKind::Variables,
            "testcases" | "testcase" | "tasks" | "task" => TableKind::TestCases,
            "keywords" | "keyword" | "userkeywords" | "userkeyword" => TableKind::Keywords,
            _ => {
                self.unknown = Table::new(TableKind::Unknown);
                TableKind::Unknown
            }
        };
    }

    /// `tokenize`: the pieces of a row, and its line end.
    fn tokenize(&mut self, row: &str, cx: &mut Cx<'_>) -> Pieces {
        let (mut commented, mut heading) = (false, false);
        let mut out = Vec::new();
        for (i, value) in split_row(row).into_iter().enumerate() {
            // The first value, and every second after it, is a separator.
            let separator = i % 2 == 0;
            let index = i.saturating_sub(1) / 2;
            if value.starts_with('#') {
                commented = true;
            } else if i == 1 && value.starts_with('*') {
                self.start(value);
                heading = true;
            }
            let pieces = if commented {
                one(value, COMMENT)
            } else if separator {
                one(value, SEPARATOR)
            } else if heading {
                one(value, HEADING)
            } else {
                let mut set = None;
                let pieces = self.table().tokenize(value, index, cx, &mut set);
                match set {
                    Some((Setter::Default, v)) => self.test_cases.default_template = Some(v),
                    Some((Setter::Test, v)) => self.test_cases.test_template = Some(v),
                    None => {}
                }
                pieces
            };
            for (value, token) in pieces {
                let chars: Vec<char> = value.chars().collect();
                variables(&chars, token, 0, cx, &mut out);
            }
        }
        // The line end, a separator.
        out.push(("\n".to_owned(), if commented { COMMENT } else { SEPARATOR }));
        self.table().end_row();
        out
    }
}

/// Python's `str.expandtabs(2)` of `t`, and per character of it, where in
/// `t` its character starts.
fn expand(t: &str) -> (String, Vec<usize>) {
    let mut out = String::with_capacity(t.len());
    let mut from = Vec::with_capacity(t.len() + 1);
    let mut column = 0;
    for (i, c) in t.char_indices() {
        match c {
            '\t' => {
                let n = 2 - column % 2;
                for _ in 0..n {
                    out.push(' ');
                    from.push(i);
                }
                column += n;
            }
            '\n' | '\r' => {
                out.push(c);
                from.push(i);
                column = 0;
            }
            _ => {
                out.push(c);
                from.push(i);
                column += 1;
            }
        }
    }
    from.push(t.len());
    (out, from)
}

/// `RobotFrameworkLexer.get_tokens_unprocessed`.
pub(crate) fn lex(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    let (expanded, from) = expand(t);
    let mut rows = Rows {
        current: TableKind::Unknown,
        unknown: Table::new(TableKind::Unknown),
        settings: Table::new(TableKind::Settings),
        variables: Table::new(TableKind::Variables),
        test_cases: Table::new(TableKind::TestCases),
        keywords: Table::new(TableKind::Keywords),
    };
    // Where in `t` the character `i` of the expanded text starts, and the
    // character of the expanded text at a byte of it.
    let at = |i: usize| from.get(i).copied().unwrap_or(t.len());
    let starts: Vec<usize> = expanded.char_indices().map(|(i, _)| i).collect();
    let char_of = |byte: usize| starts.partition_point(|&b| b < byte);
    let mut start = 0;
    for end in super::line_ends(&expanded) {
        let line = expanded.get(start..end).unwrap_or_default();
        // A line ends in one line end (`\r\n` is `\n` by now).
        let row = line
            .strip_suffix(|c: char| super::is_line_end(c))
            .unwrap_or(line);
        let (row_start, row_end, line_end) =
            (char_of(start), char_of(start + row.len()), char_of(end));
        let pieces = if cx.fuel > 0 {
            rows.tokenize(row, cx)
        } else {
            vec![
                (row.to_owned(), Token::Text),
                ("\n".to_owned(), Token::Text),
            ]
        };
        let last = pieces.len().saturating_sub(1);
        let mut pos = row_start;
        for (n, (value, token)) in pieces.into_iter().enumerate() {
            // The line end stands for the text's own.
            let (a, e) = if n == last {
                (row_end, line_end)
            } else {
                (pos, pos + value.chars().count())
            };
            if a < e {
                cx.push(token, base + at(a), base + at(e));
            }
            pos = e;
        }
        start = end;
    }
}
