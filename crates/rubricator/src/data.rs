// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A lexer as data: its states, their automata and what their rules do,
//! decoded from the binary format that `rubricator-gen` writes (see
//! `docs/format.md`) when the lexer is first used.
//!
//! Decoding checks what the lexers rely on beyond the bounds of the tables
//! (which every access checks anyway): that the tests of the automata's
//! decision trees and lookarounds cannot go round in circles, and that the
//! hand-written parts and other lexers the data names exist. Data that
//! fails is not used (the lexer gives the text as plain text).

use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

use crate::Token;
use crate::codec;
use crate::custom::{self, Callback, Context, Filter, Words};
use crate::engine::{Atoms, Dfa, Info, Inst, Look, Piece, Prog, Set, Step, starts_by_byte, stay};

/// The data of a lexer, embedded, and decoded when it is first used.
pub(crate) struct Data {
    bytes: &'static [u8],
    grammar: OnceLock<Option<Grammar>>,
}

impl Data {
    pub(crate) const fn new(bytes: &'static [u8]) -> Data {
        Data {
            bytes,
            grammar: OnceLock::new(),
        }
    }

    /// The data, as embedded.
    pub(crate) fn bytes(&self) -> &'static [u8] {
        self.bytes
    }

    /// The decoded lexer (None if the data is not valid).
    pub(crate) fn grammar(&self) -> Option<&Grammar> {
        self.grammar
            .get_or_init(|| Grammar::decode(self.bytes).ok())
            .as_ref()
    }
}

/// A lexer: its states and what they use.
#[derive(Default)]
pub(crate) struct Grammar {
    /// Pygments' name of the lexer and its aliases.
    pub(crate) name: String,
    pub(crate) aliases: Vec<String>,
    /// Whether it is an `ExtendedRegexLexer`'s.
    pub(crate) extended: bool,
    /// The hand-written filter of its tokens, if any.
    pub(crate) filter: Option<Filter>,
    /// The context of its callbacks.
    pub(crate) context: Option<fn(&crate::Options) -> Context>,
    /// The stack of states it starts with (`root` alone if empty).
    pub(crate) start: Vec<u16>,
    /// The states its own options put on top of that: where the option (by
    /// name) is the value (a switch `true` or `false`, a choice), the state.
    pub(crate) start_options: Vec<(String, String, u16)>,
    /// The grammars of the rules its own options give it in place of its
    /// own: where the option (by name) is the value, the grammar (by name;
    /// none if it is not built).
    pub(crate) variants: Vec<(String, String, String)>,
    /// The lists of words of its Python code (for the filter and the
    /// changes of token types).
    pub(crate) words: Arc<[Words]>,
    /// The lists of words that the lexer's own options change (`words` has
    /// them as the defaults make them).
    pub(crate) sourced: Vec<Sourced>,
    /// The changes of token types by lists of words, if any.
    pub(crate) remaps: Option<Arc<Remaps>>,
    pub(crate) sets: Vec<Set>,
    pub(crate) atoms: Vec<Atoms>,
    pub(crate) dfas: Vec<Dfa>,
    pub(crate) progs: Vec<Prog>,
    pub(crate) looks: Vec<Look>,
    /// Per byte, whether it is (part of) a character that leads a leaf back
    /// to itself (which `run` skips in a tight loop; see [`stay`]): ASCII
    /// characters, and bytes from 0x80 on if every other character does;
    /// a table per mask of the leaves of its automata.
    pub(crate) stays: Vec<[bool; 256]>,
    pub(crate) states: Vec<State>,
    /// The patterns of its Python code that hand-written parts use.
    pub(crate) patterns: Vec<Pattern>,
}

/// A change of a token's type, as a lexer's own `get_tokens_unprocessed`
/// makes it: a token of one of `tokens` (any if none) whose text,
/// lowercased if `lowercase` and without the characters of `strip` at its
/// end, is in list `words` of the grammar (any text if none) and contains
/// `contains` gets the type `to`.
#[derive(Clone)]
pub(crate) struct Remap {
    pub(crate) tokens: Vec<Token>,
    pub(crate) words: Option<u16>,
    pub(crate) lowercase: bool,
    pub(crate) strip: String,
    pub(crate) contains: String,
    pub(crate) to: Token,
}

/// A lexer's changes of token types, in order (the first that applies to a
/// token gives its type), with its lists of words.
pub(crate) struct Remaps {
    rules: Vec<Remap>,
    words: Arc<[Words]>,
}

impl Remaps {
    /// The changes with these lists of words (those the options of a lex
    /// make, see [`crate::engine::Cx::words_of`]).
    #[inline]
    pub(crate) fn with(self: &Arc<Remaps>, words: &Arc<[Words]>) -> Arc<Remaps> {
        if Arc::ptr_eq(words, &self.words) {
            Arc::clone(self)
        } else {
            Arc::new(Remaps {
                rules: self.rules.clone(),
                words: Arc::clone(words),
            })
        }
    }

    /// The type of a token after the changes.
    pub(crate) fn remap(&self, token: Token, text: &str) -> Token {
        self.rules
            .iter()
            .find(|r| r.applies(&self.words, token, text))
            .map_or(token, |r| r.to)
    }
}

impl Remaps {
    /// Adds the token types the changes apply to.
    pub(crate) fn watch(&self, set: &mut crate::engine::TokenSet) {
        for rule in &self.rules {
            set.add(&rule.tokens);
        }
    }
}

impl Remap {
    /// Whether it applies to a token of this type and text.
    fn applies(&self, words: &[Words], token: Token, text: &str) -> bool {
        if !self.tokens.is_empty() && !self.tokens.contains(&token) {
            return false;
        }
        if !self.contains.is_empty() && !text.contains(self.contains.as_str()) {
            return false;
        }
        let Some(list) = self.words.and_then(|l| words.get(usize::from(l))) else {
            return self.words.is_none();
        };
        let lower;
        let mut text = text;
        if self.lowercase {
            lower = text.to_lowercase();
            text = &lower;
        }
        if !self.strip.is_empty() {
            text = text.trim_end_matches(|c| self.strip.contains(c));
        }
        list.contains(text.as_bytes())
    }
}

impl Grammar {
    /// The id of the state of this name.
    pub(crate) fn state(&self, name: &str) -> Option<u16> {
        let i = self.states.iter().position(|s| s.name == name)?;
        u16::try_from(i).ok()
    }

    /// The stack of states it starts with.
    pub(crate) fn start(&self) -> Vec<u16> {
        if self.start.is_empty() {
            vec![0]
        } else {
            self.start.clone()
        }
    }

    /// The stack of states it starts with under these options. (Called on
    /// every lex, also of parts of the code, as with `using(this)`.)
    #[inline]
    pub(crate) fn start_with(&self, options: &crate::Options) -> Vec<u16> {
        if options.has_own() {
            self.start_switched(options)
        } else {
            self.start()
        }
    }

    /// [`Grammar::start_with`] with some of the lexers' own options set.
    #[cold]
    fn start_switched(&self, options: &crate::Options) -> Vec<u16> {
        let mut start = self.start();
        start.extend(
            self.start_options
                .iter()
                .filter(|(option, value, _)| options.is(option, value))
                .map(|&(_, _, state)| state),
        );
        start
    }

    /// The grammar of the rules that the lexers' own options give the
    /// lexer in place of these, if any (and built).
    #[inline]
    pub(crate) fn variant(&self, options: &crate::Options) -> Option<&'static Grammar> {
        if self.variants.is_empty() || !options.has_own() {
            None
        } else {
            self.variant_of(options)
        }
    }

    /// [`Grammar::variant`] with some of the lexers' own options set.
    #[cold]
    fn variant_of(&self, options: &crate::Options) -> Option<&'static Grammar> {
        let (_, _, name) = self
            .variants
            .iter()
            .find(|(option, value, _)| options.is(option, value))?;
        match crate::generated::by_grammar(name)?.kind {
            crate::engine::Kind::Data(data) => data.grammar(),
            _ => None,
        }
    }

    /// The pattern of this name.
    pub(crate) fn pattern(&self, name: &str) -> Option<&Pattern> {
        self.patterns.iter().find(|p| p.name == name)
    }
}

/// A state of a lexer.
pub(crate) struct State {
    pub(crate) name: String,
    /// Its automaton (taken out of the grammar's).
    pub(crate) dfa: Dfa,
    /// Its rules that the automaton has as gates, in order (see [`Gate`]).
    pub(crate) gates: Vec<Gate>,
    /// The rule (Pygments' `default`) that wins where the character at the
    /// position is none of the ASCII characters in the mask, or there is
    /// none: no other rule can match there.
    pub(crate) shortcut: Option<(u16, u128)>,
    /// The token of each rule that gives one for its whole match and leaves
    /// the stack as it is, and is no gate: what the automaton found is then
    /// all there is to know.
    pub(crate) tokens: Vec<Option<Token>>,
    /// The same with the gates, for the rule that the checks leave (empty
    /// for a state without gates).
    pub(crate) checked_tokens: Vec<Option<Token>>,
    /// The rules that are gates, a bit each; the last for all from
    /// [`State::LAST_BIT`] on, if one of them is.
    pub(crate) gate_bits: u64,
    pub(crate) rules: Vec<Action>,
}

impl State {
    /// The last bit of `gate_bits`.
    const LAST_BIT: u16 = 63;

    /// Whether the rule is a gate, or may be (for rules that share a bit).
    #[inline]
    pub(crate) fn may_be_gate(&self, rule: u16) -> bool {
        self.gate_bits >> rule.min(Self::LAST_BIT) & 1 == 1
    }
}

/// A rule of a state that its automaton has as a gate: if the automaton
/// finds it, its check decides; if that fails, the automaton of the rules
/// after it (if any) goes on.
pub(crate) struct Gate {
    pub(crate) rule: u16,
    pub(crate) check: Check,
    pub(crate) fallback: Option<u16>,
}

/// How a gate is checked: by the backtracking matcher with a program, by a
/// lookup of the match in a list of words (where the automaton has a run of
/// word characters in place of the list), or by the program only where the
/// match is longer than a number of bytes (where the automaton has the rule
/// without the bounds of its repeats: shorter matches are within them).
pub(crate) enum Check {
    Prog(u16),
    Words(u16),
    Long(u16, u16),
}

/// What a rule does: its tokens, then pops and pushes.
pub(crate) struct Action {
    pub(crate) kind: Kind,
    pub(crate) pop: Option<usize>,
    pub(crate) push: Vec<Push>,
}

/// The tokens of a rule.
pub(crate) enum Kind {
    Nothing,
    Token(Token),
    Using(Using),
    Groups(Groups, Vec<Group>),
    Callback(Callback, Groups, Vec<Arg>),
}

/// The lexer of `using` and its stack of states.
pub(crate) struct Using {
    pub(crate) lexer: Lexer,
    pub(crate) stack: Vec<u16>,
}

/// A lexer that `using` lexes with.
pub(crate) enum Lexer {
    This,
    Other(&'static Info),
}

/// What `bygroups` does with a group.
pub(crate) enum Group {
    Skip,
    Token(Token),
    Using(Using),
    Callback(Callback, Vec<Arg>),
}

/// How the groups of a match are found, and their slots (two per group,
/// the match included).
pub(crate) struct Groups {
    pub(crate) slots: usize,
    pub(crate) find: Slots,
}

/// How the groups of a match are found.
pub(crate) enum Slots {
    /// The backtracking matcher found them.
    Marks,
    /// From the bounds of the match.
    Layout(Vec<Piece>),
    /// By the program.
    Captures(u16),
}

/// A change of the stack.
#[allow(clippy::enum_variant_names)]
pub(crate) enum Push {
    Pop,
    PushTop,
    State(u16),
    /// The state, unless the next character is an ASCII character not in
    /// the mask (where its default rule would pop it at once).
    Unless(u16, u128),
}

/// A value a callback's closure has.
#[derive(Clone, Copy)]
pub(crate) enum Arg {
    Bool(bool),
    // No callback takes a number yet.
    #[allow(dead_code)]
    Int(i64),
    Token(Token),
    /// A state of the lexer, by id.
    State(u16),
}

/// A pattern of a lexer's Python code: its automaton, the program of the
/// backtracking matcher if that checks it, and its groups.
pub(crate) struct Pattern {
    pub(crate) name: String,
    pub(crate) dfa: u16,
    pub(crate) prog: Option<u16>,
    pub(crate) groups: Groups,
    /// Text that every match of a pattern searched for has (empty if none
    /// is known): where the text lacks it, there is no match.
    pub(crate) literal: String,
}

/// The start of every lexer's data.
const MAGIC: &[u8; 4] = b"RBLX";
/// The version of the format this library reads.
const VERSION: u8 = 10;

/// The most bytes that compressed data may stand for (the largest lexer's
/// take about one MiB).
const MAX_DATA: usize = 16 << 20;

/// The most bytes that the tables of a decoded lexer may take (about; the
/// largest lexer's take about two MiB).
const MAX_DECODED: usize = 32 << 20;

/// Why data is not valid.
#[derive(Debug)]
pub(crate) struct Invalid(pub(crate) &'static str);

type Result<T> = std::result::Result<T, Invalid>;

/// A reader of the data.
struct In<'a> {
    bytes: &'a [u8],
    at: usize,
    /// The bytes that the decoded tables may still take.
    budget: usize,
}

impl In<'_> {
    /// Takes `bytes` from the budget of the decoded tables.
    fn charge(&mut self, bytes: usize) -> Result<()> {
        self.budget = self
            .budget
            .checked_sub(bytes)
            .ok_or(Invalid("too large when decoded"))?;
        Ok(())
    }

    fn byte(&mut self) -> Result<u8> {
        let b = *self.bytes.get(self.at).ok_or(Invalid("data ends early"))?;
        self.at += 1;
        Ok(b)
    }

    /// A varint: most take a byte, so that one is read inline.
    #[inline]
    fn uint(&mut self) -> Result<u64> {
        match self.bytes.get(self.at) {
            Some(&b) if b < 0x80 => {
                self.at += 1;
                Ok(u64::from(b))
            }
            _ => self.long_uint(),
        }
    }

    #[cold]
    fn long_uint(&mut self) -> Result<u64> {
        let mut v: u64 = 0;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            v |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(Invalid("number too long"))
    }

    /// A count of items that each take a byte at least.
    fn len(&mut self) -> Result<usize> {
        let n = usize::try_from(self.uint()?).map_err(|_| Invalid("count too large"))?;
        if n > self.bytes.len().saturating_sub(self.at) {
            return Err(Invalid("count beyond the data"));
        }
        Ok(n)
    }

    /// A number that may be none (`u16::MAX`), written plus one.
    fn id(&mut self) -> Result<u16> {
        let v = self.uint()?;
        let v = u16::try_from(v).map_err(|_| Invalid("number too large"))?;
        Ok(v.wrapping_sub(1))
    }

    fn opt(&mut self) -> Result<Option<u16>> {
        let v = self.id()?;
        Ok((v != u16::MAX).then_some(v))
    }

    fn usize(&mut self) -> Result<usize> {
        usize::try_from(self.uint()?).map_err(|_| Invalid("number too large"))
    }

    fn u32(&mut self) -> Result<u32> {
        u32::try_from(self.uint()?).map_err(|_| Invalid("number too large"))
    }

    fn flag(&mut self) -> Result<bool> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Invalid("bad flag")),
        }
    }

    fn u128(&mut self) -> Result<u128> {
        let bytes = self
            .bytes
            .get(self.at..self.at + 16)
            .ok_or(Invalid("data ends early"))?;
        self.at += 16;
        let mut v = [0; 16];
        v.copy_from_slice(bytes);
        Ok(u128::from_le_bytes(v))
    }

    fn str(&mut self) -> Result<String> {
        let n = self.len()?;
        self.charge(n)?;
        let bytes = self
            .bytes
            .get(self.at..self.at + n)
            .ok_or(Invalid("data ends early"))?;
        self.at += n;
        String::from_utf8(bytes.to_vec()).map_err(|_| Invalid("text not UTF-8"))
    }

    fn ids(&mut self) -> Result<Vec<u16>> {
        self.list(In::id)
    }

    /// A list of items (as many as it says, each a byte at least, charged
    /// first: so it is allocated once).
    fn list<T>(&mut self, mut item: impl FnMut(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        let n = self.len()?;
        self.charge(n.saturating_mul(size_of::<T>()))?;
        let mut items = Vec::with_capacity(n);
        for _ in 0..n {
            items.push(item(self)?);
        }
        Ok(items)
    }
}

/// A list of words that a lexer's own options change: the words of all its
/// sources, piece by piece; the names of the sources; the pieces (where each
/// ends, from the end of the one before, and the sources it is of); and the
/// options. A source is on if each option that has a say on it lets it be;
/// a piece is on if one of its sources is; the list has the words of the
/// pieces that are on, the words options add, but those options remove.
pub(crate) struct Sourced {
    list: u16,
    all: Vec<String>,
    names: Vec<String>,
    pieces: Vec<(u16, Vec<u16>)>,
    options: Vec<WordOption>,
}

/// How an option changes a list of words (see [`Sourced`]): `default` is
/// Pygments' value, a switch's or a list (of names of sources or of words).
struct WordOption {
    option: String,
    kind: WordKind,
    invert: bool,
    on: bool,
    default: Vec<String>,
    /// The sources it has a say on (none: all).
    sources: Vec<u16>,
}

#[derive(Clone, Copy, PartialEq)]
enum WordKind {
    /// On or off (`invert`: off where it is on).
    Switch,
    /// The names of the sources to leave out.
    Off,
    /// The names of the sources to keep.
    Only,
    /// Words added.
    Add,
    /// Words removed.
    Remove,
}

impl WordOption {
    /// Whether it lets the source of this name be on, under the options.
    fn lets(&self, name: &str, options: &crate::Options) -> bool {
        match self.kind {
            WordKind::Switch => options.switch(&self.option, self.on) != self.invert,
            WordKind::Off => !self.list(options).iter().any(|n| n == name),
            WordKind::Only => self.list(options).iter().any(|n| n == name),
            WordKind::Add | WordKind::Remove => true,
        }
    }

    /// Its list under the options.
    fn list<'a>(&'a self, options: &'a crate::Options) -> &'a [String] {
        options.list(&self.option).unwrap_or(&self.default)
    }
}

impl Sourced {
    /// Whether the options set one of those that change the list.
    pub(crate) fn changed_by(&self, options: &crate::Options) -> bool {
        self.options.iter().any(|o| options.has(&o.option))
    }

    /// The place of the list among the grammar's.
    pub(crate) fn list(&self) -> usize {
        usize::from(self.list)
    }

    /// The words of the list under the options, of `all`, the words of
    /// all its sources.
    pub(crate) fn words(&self, all: &[String], options: &crate::Options) -> Vec<String> {
        let on: Vec<bool> = self
            .names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                self.options.iter().all(|o| {
                    (!o.sources.is_empty() && !o.sources.iter().any(|&s| usize::from(s) == i))
                        || o.lets(name, options)
                })
            })
            .collect();
        let mut words = Vec::new();
        let mut start = 0;
        for (end, sources) in &self.pieces {
            let end = usize::from(*end);
            if sources
                .iter()
                .any(|&s| on.get(usize::from(s)) == Some(&true))
            {
                words.extend(all.get(start..end).unwrap_or_default().iter().cloned());
            }
            start = end;
        }
        for o in &self.options {
            match o.kind {
                WordKind::Add => {
                    let mut seen: HashSet<String> = words.iter().cloned().collect();
                    for w in o.list(options) {
                        if seen.insert(w.clone()) {
                            words.push(w.clone());
                        }
                    }
                }
                WordKind::Remove => {
                    let removed: HashSet<&str> =
                        o.list(options).iter().map(String::as_str).collect();
                    words.retain(|w| !removed.contains(w.as_str()));
                }
                _ => {}
            }
        }
        words
    }

    /// The words of all sources.
    pub(crate) fn all(&self) -> &[String] {
        &self.all
    }
}

/// The lists of words of a grammar (those that its own options change made
/// with their defaults), and those that its options change.
fn words(r: &mut In<'_>) -> Result<(Vec<Words>, Vec<Sourced>)> {
    let lists = r.list(|r| r.list(In::str))?;
    let sourced = r.list(|r| self::sourced(r, &lists))?;
    let words = lists
        .into_iter()
        .enumerate()
        .map(|(i, list)| {
            // The table of the words (and the words of all sources, kept
            // for options that change the list).
            r.charge(4 * list.len() + 4)?;
            match sourced.iter().find(|s| usize::from(s.list) == i) {
                Some(s) => {
                    r.charge(list.iter().map(|w| w.len() + 24).sum())?;
                    Ok(Words::new(s.words(&list, &crate::options::DEFAULT)))
                }
                None => Ok(Words::new(list)),
            }
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((words, sourced))
}

/// A list of words that a lexer's own options change, with the grammar's
/// lists of words (whose `list` it takes the words of all sources of).
fn sourced(r: &mut In<'_>, lists: &[Vec<String>]) -> Result<Sourced> {
    let list = r.id()?;
    let all = lists
        .get(usize::from(list))
        .cloned()
        .ok_or(Invalid("no such list of words"))?;
    let names = r.list(In::str)?;
    let pieces = r.list(|r| Ok((r.id()?, r.ids()?)))?;
    let sources_ok = |ids: &[u16]| ids.iter().all(|&s| usize::from(s) < names.len());
    if !pieces.is_sorted_by_key(|(end, _)| *end)
        || pieces.last().map_or(0, |(end, _)| usize::from(*end)) != all.len()
        || !pieces.iter().all(|(_, ids)| sources_ok(ids))
    {
        return Err(Invalid("pieces of a list of words out of order"));
    }
    let options = r.list(|r| {
        let option = r.str()?;
        let kind = match r.byte()? {
            0 => WordKind::Switch,
            1 => WordKind::Off,
            2 => WordKind::Only,
            3 => WordKind::Add,
            4 => WordKind::Remove,
            _ => return Err(Invalid("no such kind of option")),
        };
        let invert = r.flag()?;
        let on = r.flag()?;
        let default = r.list(In::str)?;
        let sources = r.ids()?;
        if !sources_ok(&sources) {
            return Err(Invalid("no such source"));
        }
        Ok(WordOption {
            option,
            kind,
            invert,
            on,
            default,
            sources,
        })
    })?;
    Ok(Sourced {
        list,
        all,
        names,
        pieces,
        options,
    })
}

/// A change of token types, with the grammar's token types and the number
/// of its lists of words.
fn remap(r: &mut In<'_>, tokens: &[Token], lists: usize) -> Result<Remap> {
    let types = r.ids()?;
    let types = types
        .iter()
        .map(|&t| tokens.get(usize::from(t)).copied())
        .collect::<Option<Vec<_>>>()
        .ok_or(Invalid("no such token type"))?;
    let words = r.opt()?;
    if words.is_some_and(|l| usize::from(l) >= lists) {
        return Err(Invalid("no such list of words"));
    }
    let lowercase = r.flag()?;
    let strip = r.str()?;
    let contains = r.str()?;
    let to = tokens
        .get(usize::from(r.id()?))
        .copied()
        .ok_or(Invalid("no such token type"))?;
    Ok(Remap {
        tokens: types,
        words,
        lowercase,
        strip,
        contains,
        to,
    })
}

/// The hand-written part of this name that `find` finds (none if the name
/// is empty).
fn named<T>(
    name: &str,
    find: impl Fn(&str) -> Option<T>,
    missing: &'static str,
) -> Result<Option<T>> {
    if name.is_empty() {
        Ok(None)
    } else {
        find(name).map(Some).ok_or(Invalid(missing))
    }
}

impl Grammar {
    /// Decodes and checks a lexer's data.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Grammar> {
        if bytes.get(..4) != Some(MAGIC.as_slice()) {
            return Err(Invalid("not a lexer's data"));
        }
        let (body, start) = body(bytes)?;
        let bytes = body.get(start..).unwrap_or_default();
        let mut r = In {
            bytes,
            at: 0,
            budget: MAX_DECODED,
        };
        let _grammar = r.str()?;
        let name = r.str()?;
        let aliases = r.list(In::str)?;
        let extended = r.flag()?;
        let filter = named(&r.str()?, custom::filter, "no such filter")?;
        let context = named(&r.str()?, custom::context, "no such context")?;
        let start = r.list(In::str)?;
        let start_options = r.list(|r| Ok((r.str()?, r.str()?, r.str()?)))?;
        let variants = r.list(|r| Ok((r.str()?, r.str()?, r.str()?)))?;
        let tokens: Vec<Token> =
            r.list(|r| Token::from_variant(&r.str()?).ok_or(Invalid("no such token type")))?;
        let (words, sourced) = words(&mut r)?;
        let rules = r.list(|r| remap(r, &tokens, words.len()))?;
        let words: Arc<[Words]> = words.into();
        let remaps = (!rules.is_empty()).then(|| {
            Arc::new(Remaps {
                rules,
                words: Arc::clone(&words),
            })
        });
        let sets = r.list(set)?;
        let atoms = r.list(atoms)?;
        let mut g = Grammar {
            name,
            aliases,
            extended,
            filter,
            context,
            variants,
            words,
            sourced,
            remaps,
            sets,
            atoms,
            ..Grammar::default()
        };
        let mut stays = Stays::default();
        g.dfas = r.list(|r| dfa(r, &g.atoms, &mut stays))?;
        g.stays = stays.tables;
        g.progs = r.list(prog)?;
        g.looks = r.list(|r| look(r, &g.sets))?;
        let token = |t: u16| {
            tokens
                .get(usize::from(t))
                .copied()
                .ok_or(Invalid("no such token"))
        };
        let states = r.list(|r| state(r, &token))?;
        let id = |name: &str| {
            let i = states.iter().position(|(s, _)| s.name == name);
            i.and_then(|i| u16::try_from(i).ok())
                .ok_or(Invalid("no such state"))
        };
        g.start = start.iter().map(|name| id(name)).collect::<Result<_>>()?;
        g.start_options = start_options
            .into_iter()
            .map(|(option, value, state)| Ok((option, value, id(&state)?)))
            .collect::<Result<_>>()?;
        g.patterns = r.list(|r| {
            Ok(Pattern {
                name: r.str()?,
                dfa: r.id()?,
                prog: r.opt()?,
                groups: groups(r)?,
                literal: r.str()?,
            })
        })?;
        if r.at != bytes.len() {
            return Err(Invalid("data after the end"));
        }
        g.check()?;
        // Each state takes its automaton (which nothing else uses).
        g.states = states
            .into_iter()
            .map(|(state, d)| State {
                dfa: g
                    .dfas
                    .get_mut(usize::from(d))
                    .map(std::mem::take)
                    .unwrap_or_default(),
                ..state
            })
            .collect();
        Ok(g)
    }

    /// Checks that the decision trees and the lookarounds cannot test
    /// themselves again (which would never end).
    fn check(&self) -> Result<()> {
        let looks = self.looks.len();
        for dfa in &self.dfas {
            let leaves = dfa.leaves.len();
            for (i, &(look, yes, no)) in dfa.trees.iter().enumerate() {
                // A node goes on to leaves or to nodes before it.
                let before = |s: u16| s == u16::MAX || usize::from(s) < leaves + i;
                if usize::from(look & !0x8000) >= looks || !before(yes) || !before(no) {
                    return Err(Invalid("decision tree goes round"));
                }
            }
        }
        // The automata a look runs, and the looks those test: none may lead
        // back to itself (depth first, in three colours).
        let dfa_of = |look: &Look| match *look {
            Look::Ahead(d, _) | Look::Behind(_, d, _) => Some(d),
            _ => None,
        };
        let mut colour = vec![0u8; looks];
        for start in 0..looks {
            if colour.get(start) != Some(&0) {
                continue;
            }
            let mut stack = vec![(start, false)];
            while let Some((l, done)) = stack.pop() {
                if done {
                    if let Some(c) = colour.get_mut(l) {
                        *c = 2;
                    }
                    continue;
                }
                match colour.get(l) {
                    Some(0) => {}
                    Some(1) => return Err(Invalid("lookaround tests itself")),
                    _ => continue,
                }
                if let Some(c) = colour.get_mut(l) {
                    *c = 1;
                }
                stack.push((l, true));
                let Some(d) = self.looks.get(l).and_then(dfa_of) else {
                    continue;
                };
                let dfa = self
                    .dfas
                    .get(usize::from(d))
                    .ok_or(Invalid("no such automaton"))?;
                for &(look, ..) in &dfa.trees {
                    let next = usize::from(look & !0x8000);
                    match colour.get(next) {
                        Some(1) => return Err(Invalid("lookaround tests itself")),
                        Some(0) => stack.push((next, false)),
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}

/// The most bases a lexer's base may have in turn (the generator's limit).
const MAX_DEPTH: usize = 3;

/// The body of a lexer's data: its header checked, decompressed after its
/// base lexer's body if it has a base. The base is a lexer built in, found
/// by its grammar's name, whose body must have the checksum the data names;
/// bases may have bases, [`MAX_DEPTH`] at most, so that this decompresses a
/// few bodies at most, and cycles end there too. The bodies follow each other
/// in what it returns, the lexer's last, from the index it returns.
fn body(bytes: &[u8]) -> Result<(Vec<u8>, usize)> {
    body_at(bytes, 0)
}

/// [`body`] of data that is the base of `depth` others.
fn body_at(bytes: &[u8], depth: usize) -> Result<(Vec<u8>, usize)> {
    let mut r = In {
        bytes,
        at: 0,
        budget: MAX_DECODED,
    };
    if bytes.get(..4) != Some(MAGIC.as_slice()) {
        return Err(Invalid("not a lexer's data"));
    }
    r.at = 4;
    if r.byte()? != VERSION {
        return Err(Invalid("another version of the format"));
    }
    let base = r.str()?;
    if base.is_empty() {
        let mut out = Vec::new();
        codec::decompress(bytes.get(r.at..).unwrap_or_default(), &mut out, 0, MAX_DATA)?;
        return Ok((out, 0));
    }
    let sum = r.uint()?;
    if depth >= MAX_DEPTH {
        return Err(Invalid("bases nested too deep"));
    }
    let data = crate::generated::DATA
        .iter()
        .find(|(name, _)| *name == base)
        .ok_or(Invalid("no such base lexer built in"))?
        .1
        .bytes();
    let (mut out, start) = body_at(data, depth + 1)?;
    if checksum(out.get(start..).unwrap_or_default()) != sum {
        return Err(Invalid("base lexer of other data"));
    }
    let end = out.len();
    codec::decompress(
        bytes.get(r.at..).unwrap_or_default(),
        &mut out,
        start,
        MAX_DATA,
    )?;
    Ok((out, end))
}

/// The checksum of a base lexer's body (as `checksum` of the generator's
/// `model.rs`): eight bytes at a time.
fn checksum(body: &[u8]) -> u64 {
    let mix = |h: u64, w: u64| (h.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95);
    let (words, rest) = body.as_chunks::<8>();
    let mut last = [0u8; 8];
    for (to, from) in last.iter_mut().zip(rest) {
        *to = *from;
    }
    let h = words
        .iter()
        .fold(body.len() as u64, |h, w| mix(h, u64::from_le_bytes(*w)));
    mix(h, u64::from_le_bytes(last))
}

fn set(r: &mut In<'_>) -> Result<Set> {
    let ascii = r.u128()?;
    let other = r.list(|r| {
        let lo = r.u32()?;
        let hi = lo.checked_add(r.u32()?).ok_or(Invalid("range too large"))?;
        Ok((lo, hi))
    })?;
    Ok(Set { ascii, other })
}

fn atoms(r: &mut In<'_>) -> Result<Atoms> {
    let mut ascii = [0; 128];
    for a in &mut ascii {
        *a = r.byte()?;
    }
    let n = r.len()?;
    r.charge(5 * n)?;
    let (mut starts, mut other) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let mut last: u32 = 0;
    for _ in 0..n {
        last = last
            .checked_add(r.u32()?)
            .ok_or(Invalid("character too large"))?;
        starts.push(last);
        other.push(r.byte()?);
    }
    Ok(Atoms {
        ascii,
        starts,
        other,
    })
}

/// The tables of the characters that lead leaves back to themselves (see
/// [`stay`]), each once in a grammar (the first leads nowhere).
struct Stays {
    tables: Vec<[bool; 256]>,
    index: HashMap<(u128, bool), u16>,
}

impl Default for Stays {
    fn default() -> Stays {
        Stays {
            tables: vec![[false; 256]],
            index: HashMap::new(),
        }
    }
}

impl Stays {
    /// The number of the table of this mask (and of characters from 0x80
    /// on, if `other`).
    fn intern(&mut self, r: &mut In<'_>, mask: u128, other: bool) -> Result<u16> {
        if let Some(&i) = self.index.get(&(mask, other)) {
            return Ok(i);
        }
        let i = u16::try_from(self.tables.len()).map_err(|_| Invalid("too many masks"))?;
        r.charge(256)?;
        self.tables.push(stay(mask, other));
        self.index.insert((mask, other), i);
        Ok(i)
    }
}

fn dfa(r: &mut In<'_>, atoms: &[Atoms], all: &mut Stays) -> Result<Dfa> {
    let atoms_id = r.id()?;
    let starts = r.ids()?;
    let terminals = r.id()?;
    let mut leaves = r.list(|r| Ok((r.id()?, r.id()?, r.id()?, r.id()?, r.u32()?, r.id()?)))?;
    let trees = r.list(|r| Ok((r.id()?, r.id()?, r.id()?)))?;
    // The automaton's masks, as numbers of the grammar's tables.
    let mut stays = vec![0u16];
    for _ in 0..r.len()? {
        let mask = r.u128()?;
        let other = r.flag()?;
        stays.push(all.intern(r, mask, other)?);
    }
    for leaf in &mut leaves {
        leaf.5 = stays.get(usize::from(leaf.5)).copied().unwrap_or(0);
    }
    let table = r.ids()?;
    let dense = r.ids()?;
    let width = usize::from(r.id()?);
    let hot = usize::from(r.id()?);
    let plain = usize::from(r.id()?);
    let classes = atoms
        .get(usize::from(atoms_id))
        .ok_or(Invalid("no such atoms"))?;
    if plain > hot || hot > leaves.len() || dense.len() != hot * width || width > 256 {
        return Err(Invalid("bad rows"));
    }
    // The rows of the hot leaves a power of two apart.
    let shift = width.next_power_of_two().trailing_zeros();
    r.charge(2 * (hot << shift))?;
    let mut rows = vec![u16::MAX; hot << shift];
    for (s, row) in dense.chunks(width.max(1)).take(hot).enumerate() {
        if let Some(to) = rows.get_mut(s << shift..(s << shift) + row.len()) {
            to.copy_from_slice(row);
        }
    }
    let dense = rows;
    let ascii_starts = if starts.len() > 1 {
        r.charge(256)?;
        starts_by_byte(classes, &starts)
    } else {
        Vec::new()
    };
    Ok(Dfa {
        atoms: atoms_id,
        ascii: classes.ascii,
        starts,
        ascii_starts,
        terminals,
        leaves,
        trees,
        table,
        dense,
        shift,
        hot,
        plain,
    })
}

fn prog(r: &mut In<'_>) -> Result<Prog> {
    let start = r.id()?;
    let slots = r.id()?;
    let insts = r.list(|r| {
        Ok(match r.byte()? {
            0 => Inst::Set(r.id()?, r.id()?),
            1 => Inst::Split(r.id()?, r.id()?),
            2 => Inst::Save(r.id()?, r.id()?),
            3 => Inst::Look(r.id()?, r.id()?),
            4 => Inst::Backref(r.id()?, r.flag()?, r.id()?),
            5 => Inst::SubLook(r.flag()?, r.id()?, r.id()?),
            6 => Inst::Match,
            7 => Inst::Fail,
            8 => Inst::Cond(r.id()?, r.id()?, r.id()?),
            _ => return Err(Invalid("no such step")),
        })
    })?;
    let settled = r.list(|r| Ok(r.uint()?.wrapping_sub(1)))?;
    let ascii = if r.flag()? { Some(pieces(r)?) } else { None };
    Ok(Prog {
        start,
        slots,
        insts,
        settled,
        ascii,
    })
}

fn look(r: &mut In<'_>, char_sets: &[Set]) -> Result<Look> {
    Ok(match r.byte()? {
        0 => Look::TextStart,
        1 => Look::LineStart,
        2 => Look::TextEnd,
        3 => Look::TextEndOrFinalNewline,
        4 => Look::LineEnd,
        5 => Look::Boundary(r.flag()?, r.flag()?),
        6 => Look::Next(r.id()?, r.flag()?),
        7 => Look::Prev(r.id()?, r.flag()?),
        8 => Look::Ahead(r.id()?, r.flag()?),
        9 => Look::Behind(r.u32()?, r.id()?, r.flag()?),
        10 => {
            let seqs = r.list(|r| {
                r.list(|r| {
                    Ok(match r.byte()? {
                        0 => Step::Char(r.id()?),
                        1 => Step::LineEnd,
                        2 => Step::TextEnd,
                        _ => return Err(Invalid("no such step of a sequence")),
                    })
                })
            })?;
            let behind = match r.u32()? {
                0 => None,
                w => Some(w - 1),
            };
            let first = first_ascii(&seqs, char_sets);
            // Sequences of at most a character (or `$`): the first
            // characters decide at an ASCII character.
            let exact = seqs
                .iter()
                .all(|s| matches!(s.as_slice(), [] | [Step::Char(_) | Step::LineEnd]));
            Look::Seqs(seqs, behind, r.flag()?, (first, exact))
        }
        _ => return Err(Invalid("no such look")),
    })
}

/// The ASCII characters (a bit each) at which one of the sequences may
/// match: those of the sets of their first steps, a line end for one that
/// starts with `$`, all for an empty one.
fn first_ascii(seqs: &[Vec<Step>], char_sets: &[Set]) -> u128 {
    let mut first = 0u128;
    for seq in seqs {
        first |= match seq.first() {
            None => u128::MAX,
            Some(Step::Char(set)) => char_sets
                .get(usize::from(*set))
                .map_or(u128::MAX, |s| s.ascii),
            Some(Step::LineEnd) => 1 << b'\n',
            Some(Step::TextEnd) => 0,
        };
    }
    first
}

/// A state, and the number of its automaton.
fn state(r: &mut In<'_>, token: &impl Fn(u16) -> Result<Token>) -> Result<(State, u16)> {
    let name = r.str()?;
    let (dfa, gates) = match r.byte()? {
        0 => (r.id()?, Vec::new()),
        1 => {
            let dfa = r.id()?;
            let gates = r.list(|r| {
                let rule = r.id()?;
                let check = match r.byte()? {
                    0 => Check::Prog(r.id()?),
                    1 => Check::Words(r.id()?),
                    2 => Check::Long(r.id()?, r.id()?),
                    _ => return Err(Invalid("no such check of a gate")),
                };
                Ok(Gate {
                    rule,
                    check,
                    fallback: r.opt()?,
                })
            })?;
            (dfa, gates)
        }
        _ => return Err(Invalid("no such way to find a rule")),
    };
    let shortcut = if r.flag()? {
        Some((r.id()?, r.u128()?))
    } else {
        None
    };
    let rules = r.list(|r| action(r, token))?;
    let mut tokens: Vec<Option<Token>> = rules
        .iter()
        .map(|a| match a.kind {
            Kind::Token(t) if a.pop.is_none() && a.push.is_empty() => Some(t),
            _ => None,
        })
        .collect();
    let (mut checked_tokens, mut gate_bits) = (Vec::new(), 0);
    if !gates.is_empty() {
        checked_tokens.clone_from(&tokens);
        for gate in &gates {
            gate_bits |= 1 << gate.rule.min(State::LAST_BIT);
            if let Some(token) = tokens.get_mut(usize::from(gate.rule)) {
                *token = None;
            }
        }
    }
    Ok((
        State {
            name,
            dfa: Dfa::default(),
            gates,
            shortcut,
            tokens,
            checked_tokens,
            gate_bits,
            rules,
        },
        dfa,
    ))
}

fn using(r: &mut In<'_>) -> Result<Using> {
    let lexer = match r.str()?.as_str() {
        "this" => Lexer::This,
        name => Lexer::Other(crate::generated::by_grammar(name).ok_or(Invalid("no such lexer"))?),
    };
    Ok(Using {
        lexer,
        stack: r.ids()?,
    })
}

fn args(r: &mut In<'_>, token: &impl Fn(u16) -> Result<Token>) -> Result<Vec<Arg>> {
    r.list(|r| {
        Ok(match r.byte()? {
            0 => Arg::Bool(r.flag()?),
            1 => {
                let z = r.uint()?;
                // Zigzag: the sign in the lowest bit.
                let magnitude = i64::try_from(z >> 1).map_err(|_| Invalid("number too large"))?;
                Arg::Int(if z & 1 == 1 {
                    -magnitude - 1
                } else {
                    magnitude
                })
            }
            2 => Arg::Token(token(r.id()?)?),
            3 => Arg::State(r.id()?),
            _ => return Err(Invalid("no such argument")),
        })
    })
}

fn groups(r: &mut In<'_>) -> Result<Groups> {
    let slots = usize::from(r.id()?);
    let find = match r.byte()? {
        0 => Slots::Marks,
        1 => Slots::Layout(pieces(r)?),
        2 => Slots::Captures(r.id()?),
        _ => return Err(Invalid("no such way to find groups")),
    };
    Ok(Groups { slots, find })
}

fn pieces(r: &mut In<'_>) -> Result<Vec<Piece>> {
    r.list(|r| {
        Ok(match r.byte()? {
            0 => Piece::Fixed(r.id()?, r.id()?),
            1 => Piece::Run(r.id()?, r.id()?, r.u32()?),
            2 => Piece::Rest(r.id()?),
            3 => Piece::Maybe(r.id()?),
            4 => Piece::Span(r.id()?, r.id()?),
            _ => return Err(Invalid("no such piece")),
        })
    })
}

fn callback(r: &mut In<'_>) -> Result<Callback> {
    custom::callback(&r.str()?).ok_or(Invalid("no such callback"))
}

fn action(r: &mut In<'_>, token: &impl Fn(u16) -> Result<Token>) -> Result<Action> {
    let kind = match r.byte()? {
        0 => Kind::Nothing,
        1 => Kind::Token(token(r.id()?)?),
        2 => Kind::Using(using(r)?),
        3 => {
            let slots = groups(r)?;
            let list = r.list(|r| {
                Ok(match r.byte()? {
                    0 => Group::Skip,
                    1 => Group::Token(token(r.id()?)?),
                    2 => Group::Using(using(r)?),
                    3 => Group::Callback(callback(r)?, args(r, token)?),
                    _ => return Err(Invalid("no such group action")),
                })
            })?;
            Kind::Groups(slots, list)
        }
        4 => {
            let f = callback(r)?;
            let slots = groups(r)?;
            Kind::Callback(f, slots, args(r, token)?)
        }
        _ => return Err(Invalid("no such action")),
    };
    let pop = match r.usize()? {
        0 => None,
        n => Some(n - 1),
    };
    let push = r.list(|r| {
        Ok(match r.byte()? {
            0 => Push::Pop,
            1 => Push::PushTop,
            2 => Push::State(r.id()?),
            3 => Push::Unless(r.id()?, r.u128()?),
            _ => return Err(Invalid("no such change of the stack")),
        })
    })?;
    Ok(Action { kind, pop, push })
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::Grammar;
    use crate::Out;
    use crate::engine::Cx;
    use crate::generated::DATA;

    #[test]
    fn every_lexers_data_decodes() {
        for (name, data) in DATA {
            if let Err(e) = Grammar::decode(data.bytes) {
                panic!("{name}: {e:?}");
            }
        }
    }

    #[test]
    fn bases_are_checked() {
        // Data compressed after a base lexer's: its base's name follows the
        // version.
        let (name, data) = DATA
            .iter()
            .find(|(_, data)| data.bytes[5] > 0)
            .expect("a lexer with a base");
        let bytes = data.bytes;
        assert!(Grammar::decode(bytes).is_ok(), "{name}");
        // A base not built in.
        let mut other = bytes.to_vec();
        other[6] = b'\x01';
        assert!(Grammar::decode(&other).is_err(), "{name}");
        // A base with other data than the data was compressed after.
        let n = usize::from(bytes[5]);
        let mut other = bytes.to_vec();
        other[6 + n] ^= 0x01;
        let e = Grammar::decode(&other).err().expect("rejected");
        assert_eq!(e.0, "base lexer of other data", "{name}");
    }

    /// Lexes text with every grammar that `decode` accepts of the data.
    fn lex_with(bytes: &[u8]) {
        let Ok(g) = Grammar::decode(bytes) else {
            return;
        };
        for text in [
            "",
            "x",
            "a = \"b\" # c\n",
            "<a href='x'>{{ y }}</a>\n\t$ z\n",
        ] {
            let mut out = Out::default();
            let mut cx = Cx::new(&mut out, text);
            crate::interp::lex(&g, text, 0, &[], &mut cx);
        }
    }

    #[test]
    fn damaged_data_is_rejected_or_harmless() {
        let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
        let mut random = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        // Lexers with callbacks, patterns, lookarounds and other lexers, not
        // too large; with a base (Docker's is Bash's), and without.
        let some = [
            "console", "diff", "docker", "ini", "make", "python", "toml", "yaml",
        ];
        for (name, data) in DATA.iter().filter(|(name, _)| some.contains(name)) {
            let bytes = data.bytes;
            // Cut short anywhere: never valid.
            for k in 1..32 {
                let cut = bytes.len() * k / 32;
                assert!(
                    Grammar::decode(&bytes[..cut]).is_err(),
                    "{name} cut at {cut}"
                );
            }
            // Bytes changed: rejected, or a lexer that does not panic or hang.
            for _ in 0..32 {
                let mut changed = bytes.to_vec();
                for _ in 0..=random() % 4 {
                    let i = (random() % changed.len() as u64) as usize;
                    changed[i] = random() as u8;
                }
                lex_with(&changed);
            }
        }
    }
}
