// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `DelphiLexer` (and `PortugolLexer`, which is it with the
//! option `portugol`), which is Python code, not rules: a scanner that
//! tries patterns in turn, in the states `initial`, `string` and `asm`,
//! and keeps what it has seen to type names (functions after `procedure`,
//! properties, labels, modifiers within declarations).
//!
//! The data of Delphi's lexer has the scanner's patterns, in the order of
//! the source (`scan_N`, compiled with the scanner's flags `DOTALL`,
//! `MULTILINE` and `IGNORECASE`; `test_1` the look ahead for a dot), and its
//! lists of words, in the order of `Words`.

use std::sync::Arc;

use crate::Token;
use crate::data::Data;
use crate::engine::Cx;

/// The scanner's patterns, by their place in the source.
mod scan {
    pub(super) const SPACE: &str = "scan_1";
    pub(super) const COMMENT: &str = "scan_2";
    pub(super) const LINE_COMMENT: &str = "scan_3";
    pub(super) const PORTUGOL_OPERATOR: &str = "scan_4";
    pub(super) const OPERATOR: &str = "scan_5";
    pub(super) const PUNCTUATION: &str = "scan_6";
    pub(super) const NAME: &str = "scan_7";
    pub(super) const DOUBLE_QUOTE: &str = "scan_8";
    pub(super) const QUOTE: &str = "scan_9";
    pub(super) const CHAR: &str = "scan_10";
    pub(super) const HEX: &str = "scan_11";
    pub(super) const INTEGER: &str = "scan_12";
    pub(super) const FLOAT: &str = "scan_13";
    pub(super) const PORTUGOL_STRING_ESCAPE: &str = "scan_14";
    pub(super) const PORTUGOL_STRING_END: &str = "scan_15";
    pub(super) const PORTUGOL_STRING_TEXT: &str = "scan_16";
    pub(super) const STRING_ESCAPE: &str = "scan_17";
    pub(super) const STRING_END: &str = "scan_18";
    pub(super) const STRING_TEXT: &str = "scan_19";
    pub(super) const ASM_SPACE: &str = "scan_20";
    pub(super) const ASM_END: &str = "scan_21";
    pub(super) const ASM_COMMENT: &str = "scan_22";
    pub(super) const ASM_LINE_COMMENT: &str = "scan_23";
    pub(super) const ASM_QUOTE: &str = "scan_24";
    pub(super) const ASM_LABEL: &str = "scan_25";
    pub(super) const ASM_NAME: &str = "scan_26";
    pub(super) const ASM_OPERATOR: &str = "scan_27";
    pub(super) const ASM_PUNCTUATION: &str = "scan_28";
    pub(super) const ASM_HEX: &str = "scan_29";
    pub(super) const ASM_INTEGER: &str = "scan_30";
    pub(super) const ASM_FLOAT: &str = "scan_31";
    /// `scanner.test(r'\s*\.\s*')`.
    pub(super) const DOT_AHEAD: &str = "test_1";
}

/// The lists of words of the data, in their order.
#[derive(Clone, Copy)]
enum Words {
    Keywords,
    Builtins,
    BlockKeywords,
    FunctionModifiers,
    BuiltinTypes,
    Directives,
    AsmInstructions,
    AsmRegisters,
    PortugolKeywords,
    PortugolBuiltinTypes,
}

/// The states of the scanner.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Initial,
    String,
    Asm,
}

/// Pygments' `Scanner`: the position, and the start and text of the last
/// match.
struct Scanner<'a, 'o> {
    data: &'static Data,
    cx: &'a mut Cx<'o>,
    t: &'a str,
    pos: usize,
    start: usize,
    matched: &'a str,
}

impl Scanner<'_, '_> {
    /// `scan`: whether the pattern matches here; if so, past it.
    fn scan(&mut self, name: &str) -> bool {
        let found = super::pattern(
            self.data,
            name,
            self.t.as_bytes(),
            self.pos,
            self.cx,
            &mut [],
        );
        let Some(end) = found else {
            return false;
        };
        self.start = self.pos;
        self.matched = self.t.get(self.pos..end).unwrap_or_default();
        self.pos = end;
        true
    }

    /// `test`: whether the pattern matches here.
    fn test(&mut self, name: &str) -> bool {
        super::pattern(
            self.data,
            name,
            self.t.as_bytes(),
            self.pos,
            self.cx,
            &mut [],
        )
        .is_some()
    }

    /// `get_char`: one character (`.` with `DOTALL`).
    fn get_char(&mut self) {
        let n = self
            .t
            .get(self.pos..)
            .and_then(|r| r.chars().next())
            .map_or(0, char::len_utf8);
        self.start = self.pos;
        self.matched = self.t.get(self.pos..self.pos + n).unwrap_or_default();
        self.pos += n;
    }
}

/// What the scanner keeps from token to token (Pygments' local variables,
/// one for one).
#[allow(clippy::struct_excessive_bools)]
struct Delphi {
    /// The lists of words, as the lexer's own options make them.
    words: Arc<[crate::custom::Words]>,
    portugol: bool,
    stack: Vec<State>,
    in_function_block: bool,
    in_property_block: bool,
    was_dot: bool,
    next_is_function: bool,
    next_is_property: bool,
    collect_labels: bool,
    block_labels: std::collections::HashSet<String>,
    brace_balance: [i64; 2],
}

impl Delphi {
    /// Whether the list of words has `word`.
    fn has(&self, list: Words, word: &str) -> bool {
        self.words
            .get(list as usize)
            .is_some_and(|w| w.contains(word.as_bytes()))
    }

    /// The state `initial`.
    fn initial(&mut self, s: &mut Scanner<'_, '_>) -> Token {
        let portugol = self.portugol;
        if s.scan(scan::SPACE) {
            Token::Whitespace
        } else if !portugol && s.scan(scan::COMMENT) {
            comment(s.matched)
        } else if s.scan(scan::LINE_COMMENT) {
            Token::CommentSingle
        } else if portugol && s.scan(scan::PORTUGOL_OPERATOR) {
            Token::Operator
        } else if !portugol && s.scan(scan::OPERATOR) {
            // Labels end at the next `;`.
            if self.collect_labels && s.matched == ";" {
                self.collect_labels = false;
            }
            Token::Operator
        } else if s.scan(scan::PUNCTUATION) {
            // `foo = Function(...)` names no function.
            self.next_is_function = false;
            // Within a declaration, the brackets tell where its modifiers
            // end.
            if self.in_function_block || self.in_property_block {
                match s.matched {
                    "(" => self.brace_balance[0] += 1,
                    ")" => self.brace_balance[0] -= 1,
                    "[" => self.brace_balance[1] += 1,
                    "]" => self.brace_balance[1] -= 1,
                    _ => {}
                }
            }
            Token::Punctuation
        } else if s.scan(scan::NAME) {
            self.name(s)
        } else if (portugol && s.scan(scan::DOUBLE_QUOTE)) || (!portugol && s.scan(scan::QUOTE)) {
            self.stack.push(State::String);
            Token::String
        } else if !portugol && s.scan(scan::CHAR) {
            Token::StringChar
        } else if !portugol && s.scan(scan::HEX) {
            Token::NumberHex
        } else if s.scan(scan::INTEGER) {
            Token::NumberInteger
        } else if s.scan(scan::FLOAT) {
            Token::NumberFloat
        } else {
            if self.stack.len() > 1 {
                self.stack.pop();
            }
            s.get_char();
            Token::Error
        }
    }

    /// A name in the state `initial` (the scanner's match).
    fn name(&mut self, s: &mut Scanner<'_, '_>) -> Token {
        let portugol = self.portugol;
        let name = s.matched.to_lowercase();
        let keywords = if portugol {
            Words::PortugolKeywords
        } else {
            Words::Keywords
        };
        if name == "result" {
            Token::NameBuiltinPseudo
        } else if self.has(keywords, &name) {
            self.keyword(&name);
            Token::Keyword
        } else if !portugol && self.in_function_block && self.has(Words::FunctionModifiers, &name) {
            Token::KeywordPseudo
        } else if !portugol && self.in_property_block && matches!(name.as_str(), "read" | "write") {
            self.next_is_function = true;
            Token::KeywordPseudo
        } else if self.next_is_function {
            // A name before a dot is a class; the function's name follows.
            if !portugol && s.test(scan::DOT_AHEAD) {
                Token::NameClass
            } else {
                self.next_is_function = false;
                if portugol {
                    self.block_labels.insert(name);
                }
                Token::NameFunction
            }
        } else if !portugol && self.next_is_property {
            self.next_is_property = false;
            Token::NameProperty
        } else if !portugol && self.collect_labels {
            self.block_labels.insert(name);
            Token::NameLabel
        } else if self.block_labels.contains(&name) {
            Token::NameLabel
        } else if (portugol && self.has(Words::PortugolBuiltinTypes, &name))
            || (!portugol && self.has(Words::BuiltinTypes, &name))
        {
            Token::KeywordType
        } else if !portugol && self.has(Words::Directives, &name) {
            Token::KeywordPseudo
        } else if !portugol && !self.was_dot && self.has(Words::Builtins, &name) {
            Token::NameBuiltin
        } else {
            Token::Name
        }
    }

    /// What a keyword starts or ends.
    fn keyword(&mut self, name: &str) {
        if self.portugol {
            if matches!(name, "funcao" | "procedimento") {
                self.in_function_block = true;
                self.next_is_function = true;
            }
            return;
        }
        // A keyword that ends a block ends a declaration (with its brackets
        // closed).
        if (self.in_function_block || self.in_property_block)
            && self.has(Words::BlockKeywords, name)
            && self.brace_balance[0] <= 0
            && self.brace_balance[1] <= 0
        {
            self.in_function_block = false;
            self.in_property_block = false;
            self.brace_balance = [0, 0];
            self.block_labels.clear();
        }
        match name {
            "label" | "goto" => self.collect_labels = true,
            "asm" => self.stack.push(State::Asm),
            "property" => {
                self.in_property_block = true;
                self.next_is_property = true;
            }
            "procedure" | "operator" | "function" | "constructor" | "destructor" => {
                self.in_function_block = true;
                self.next_is_function = true;
            }
            _ => {}
        }
    }

    /// The state `string`.
    fn string(&mut self, s: &mut Scanner<'_, '_>) -> Token {
        let (escape, end, text) = if self.portugol {
            (
                scan::PORTUGOL_STRING_ESCAPE,
                scan::PORTUGOL_STRING_END,
                scan::PORTUGOL_STRING_TEXT,
            )
        } else {
            (scan::STRING_ESCAPE, scan::STRING_END, scan::STRING_TEXT)
        };
        if s.scan(escape) {
            Token::StringEscape
        } else if s.scan(end) {
            self.stack.pop();
            Token::String
        } else if s.scan(text) && !s.matched.is_empty() {
            Token::String
        } else {
            s.get_char();
            self.stack.pop();
            Token::Error
        }
    }

    /// The state `asm`.
    fn asm(&mut self, s: &mut Scanner<'_, '_>) -> Token {
        if s.scan(scan::ASM_SPACE) {
            Token::Whitespace
        } else if s.scan(scan::ASM_END) {
            self.stack.pop();
            Token::Keyword
        } else if s.scan(scan::ASM_COMMENT) {
            comment(s.matched)
        } else if s.scan(scan::ASM_LINE_COMMENT) {
            Token::CommentSingle
        } else if s.scan(scan::ASM_QUOTE) {
            self.stack.push(State::String);
            Token::String
        } else if s.scan(scan::ASM_LABEL) {
            Token::NameLabel
        } else if s.scan(scan::ASM_NAME) {
            let name = s.matched.to_lowercase();
            if self.has(Words::AsmInstructions, &name) {
                Token::Keyword
            } else if self.has(Words::AsmRegisters, &name) {
                Token::NameBuiltin
            } else {
                Token::Name
            }
        } else if s.scan(scan::ASM_OPERATOR) {
            Token::Operator
        } else if s.scan(scan::ASM_PUNCTUATION) {
            Token::Punctuation
        } else if s.scan(scan::ASM_HEX) {
            Token::NumberHex
        } else if s.scan(scan::ASM_INTEGER) {
            Token::NumberInteger
        } else if s.scan(scan::ASM_FLOAT) {
            Token::NumberFloat
        } else {
            s.get_char();
            self.stack.pop();
            Token::Error
        }
    }
}

/// A comment in braces or `(* *)`: a directive if it starts with `$`
/// (as Pygments tests the match, which starts with the brace).
fn comment(matched: &str) -> Token {
    if matched.starts_with('$') {
        Token::CommentPreproc
    } else {
        Token::CommentMultiline
    }
}

/// `DelphiLexer.get_tokens_unprocessed` (Portugol's if `portugol`).
fn lex(t: &str, base: usize, cx: &mut Cx<'_>, portugol: bool) {
    let words = crate::generated::DELPHI_DATA
        .grammar()
        .map_or_else(|| Arc::from(Vec::new()), |g| cx.words_of(g));
    let mut s = Scanner {
        data: &crate::generated::DELPHI_DATA,
        cx,
        t,
        pos: 0,
        start: 0,
        matched: "",
    };
    let mut d = Delphi {
        words,
        portugol,
        stack: vec![State::Initial],
        in_function_block: false,
        in_property_block: false,
        was_dot: false,
        next_is_function: false,
        next_is_property: false,
        collect_labels: false,
        block_labels: std::collections::HashSet::new(),
        brace_balance: [0, 0],
    };
    while s.pos < t.len() {
        if s.cx.fuel == 0 {
            // The budget is spent: the rest is plain text.
            s.cx.push(Token::Text, base + s.pos, base + t.len());
            return;
        }
        let token = match d.stack.last().copied().unwrap_or(State::Initial) {
            State::Initial => d.initial(&mut s),
            State::String => d.string(&mut s),
            State::Asm => d.asm(&mut s),
        };
        // The dot that the next name follows.
        if !portugol && !s.matched.trim_matches(super::is_space).is_empty() {
            d.was_dot = s.matched == ".";
        }
        s.cx.push(token, base + s.start, base + s.pos);
    }
}

/// `DelphiLexer`.
pub(crate) fn delphi(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    let portugol = cx.options.switch("portugol", false);
    lex(t, base, cx, portugol);
}

/// `PortugolLexer`: `DelphiLexer` with the option `portugol`.
pub(crate) fn portugol(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    lex(t, base, cx, true);
}
