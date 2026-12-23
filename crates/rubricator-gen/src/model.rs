// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A lexer as data, and its binary encoding, which the library decodes
//! (`crates/rubricator/src/data.rs`; the format is described in
//! `docs/format.md`).
//!
//! Integers are unsigned LEB128 varints; numbers of states, rules and
//! other items that may be none (`u16::MAX`) are written plus one (none
//! is 0), so that the many empty entries of the tables take a byte each.
//! After the header, the data is compressed (`codec`): rows of the
//! automata repeat much of each other.

/// The start of every lexer's data.
pub(crate) const MAGIC: &[u8; 4] = b"RBLX";
/// The version of the format.
pub(crate) const VERSION: u8 = 10;

/// A lexer: its states and what they use, by index.
#[derive(Debug, Default)]
pub(crate) struct Grammar {
    /// The grammar's name (`grammars/NAME.toml`).
    pub(crate) name: String,
    /// Pygments' name of the lexer and its aliases.
    pub(crate) title: String,
    pub(crate) aliases: Vec<String>,
    /// Whether it is an `ExtendedRegexLexer`'s.
    pub(crate) extended: bool,
    /// The hand-written filter of its tokens, if any.
    pub(crate) filter: Option<String>,
    /// The hand-written context of its callbacks, if any.
    pub(crate) context: Option<String>,
    /// The stack of states it starts with, by name (empty: `root`).
    pub(crate) start: Vec<String>,
    /// The states its own options put on top of that: the option, its
    /// value, the state's name.
    pub(crate) start_options: Vec<(String, String, String)>,
    /// The grammars of the rules its own options give it in place of its
    /// own: the option, its value, the grammar's name.
    pub(crate) variants: Vec<(String, String, String)>,
    /// The token types it gives (variants of `rubricator::Token`).
    pub(crate) tokens: Vec<String>,
    /// The lists of words of its Python code (for the filter).
    pub(crate) words: Vec<Vec<String>>,
    /// The lists of words its own options change.
    pub(crate) sourced: Vec<Sourced>,
    /// The changes of token types by lists of words, in order.
    pub(crate) remaps: Vec<Remap>,
    pub(crate) sets: Vec<Set>,
    pub(crate) atoms: Vec<Atoms>,
    pub(crate) dfas: Vec<Dfa>,
    pub(crate) progs: Vec<Prog>,
    pub(crate) looks: Vec<Look>,
    pub(crate) states: Vec<State>,
    /// The patterns of its Python code that hand-written parts use.
    pub(crate) patterns: Vec<Pattern>,
}

/// A list of words (by its place) that the lexer's own options change: the
/// names of its sources, its pieces (where each ends, from the end of the
/// one before, and the sources it is of) and the options.
#[derive(Debug)]
pub(crate) struct Sourced {
    pub(crate) list: u16,
    pub(crate) names: Vec<String>,
    pub(crate) pieces: Vec<(u16, Vec<u16>)>,
    pub(crate) options: Vec<WordOption>,
}

/// How an option changes a list of words (see `grammar::WordOption`): its
/// name, its kind (see [`WordOption::KINDS`]), whether a switch is
/// inverted, its default (a switch's value, or a list of names or words)
/// and the sources it has a say on (none: all).
#[derive(Debug)]
pub(crate) struct WordOption {
    pub(crate) option: String,
    pub(crate) kind: u8,
    pub(crate) invert: bool,
    pub(crate) on: bool,
    pub(crate) list: Vec<String>,
    pub(crate) sources: Vec<u16>,
}

impl WordOption {
    /// The kinds, by their numbers in the data.
    pub(crate) const KINDS: [&str; 5] = ["switch", "off", "only", "add", "remove"];
}

impl Sourced {
    fn write(&self, o: &mut Out) {
        o.id(self.list);
        o.len(self.names.len());
        for name in &self.names {
            o.str(name);
        }
        o.len(self.pieces.len());
        for (end, sources) in &self.pieces {
            o.id(*end);
            o.ids(sources);
        }
        o.len(self.options.len());
        for option in &self.options {
            o.str(&option.option);
            o.0.push(option.kind);
            o.flag(option.invert);
            o.flag(option.on);
            o.len(option.list.len());
            for w in &option.list {
                o.str(w);
            }
            o.ids(&option.sources);
        }
    }
}

/// A change of a token's type (see `grammar::Remap`): token types, the
/// list of words (none: any text), whether the text is lowercased, the
/// characters stripped from its end, the text it must contain and the new
/// type.
#[derive(Debug)]
pub(crate) struct Remap {
    pub(crate) tokens: Vec<u16>,
    pub(crate) words: Option<u16>,
    pub(crate) lowercase: bool,
    pub(crate) strip: String,
    pub(crate) contains: String,
    pub(crate) to: u16,
}

impl Remap {
    fn write(&self, o: &mut Out) {
        o.ids(&self.tokens);
        o.opt(self.words);
        o.flag(self.lowercase);
        o.str(&self.strip);
        o.str(&self.contains);
        o.id(self.to);
    }
}

/// A set of characters: a bit per ASCII character and sorted ranges of
/// the others.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Set {
    pub(crate) ascii: u128,
    pub(crate) other: Vec<(u32, u32)>,
}

/// The classes of characters of automata: per ASCII character, and per run
/// of the others (its first character and its class).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Atoms {
    pub(crate) ascii: Vec<u8>,
    pub(crate) other: Vec<(u32, u8)>,
}

/// The tables of an automaton (see `engine::Dfa` in the library).
#[derive(Debug, Default)]
pub(crate) struct Dfa {
    pub(crate) atoms: u16,
    pub(crate) starts: Vec<u16>,
    pub(crate) terminals: u16,
    pub(crate) leaves: Vec<(u16, u16, u16, u16, u32, u16)>,
    pub(crate) trees: Vec<(u16, u16, u16)>,
    pub(crate) stays: Vec<(u128, bool)>,
    pub(crate) table: Vec<u16>,
    pub(crate) dense: Vec<u16>,
    pub(crate) width: u16,
    pub(crate) hot: u16,
    pub(crate) plain: u16,
}

/// The automaton of a rule with groups, for the backtracking matcher and
/// for finding groups.
#[derive(Debug, Default)]
pub(crate) struct Prog {
    pub(crate) start: u16,
    pub(crate) slots: u16,
    pub(crate) insts: Vec<Inst>,
    pub(crate) settled: Vec<u64>,
    /// The layout for matches of ASCII characters only, if there is one.
    pub(crate) ascii: Option<Vec<Piece>>,
}

/// A step of a [`Prog`].
#[derive(Debug, Clone, Copy)]
pub(crate) enum Inst {
    /// A character of the set, then the step.
    Set(u16, u16),
    Split(u16, u16),
    Save(u16, u16),
    Look(u16, u16),
    /// The group's text (ignoring case or not).
    Backref(u16, bool, u16),
    /// A lookahead (negated or not) with a backreference: its first step.
    SubLook(bool, u16, u16),
    /// The first step if the group has matched, else the second.
    Cond(u16, u16, u16),
    Match,
    Fail,
}

/// A test of the text at a position (each negated or not).
#[derive(Debug, Clone)]
pub(crate) enum Look {
    TextStart,
    LineStart,
    TextEnd,
    TextEndOrFinalNewline,
    LineEnd,
    /// `\b` (ASCII only or not), negated or not.
    Boundary(bool, bool),
    /// The character after is in the set.
    Next(u16, bool),
    /// The character before is in the set.
    Prev(u16, bool),
    /// The automaton matches at the position.
    Ahead(u16, bool),
    /// The automaton matches that many characters before the position.
    Behind(u32, u16, bool),
    /// One of the sequences matches at the position (ahead), or ends there
    /// starting that many characters before it (behind).
    Seqs(Vec<Vec<Step>>, Option<u32>, bool),
}

/// A step of a sequence of a lookaround.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// A character of the set.
    Char(u16),
    /// `$` with `re.MULTILINE`.
    LineEnd,
    /// `\Z`.
    TextEnd,
}

/// How a state finds the rule that matches.
#[derive(Debug)]
pub(crate) enum Find {
    /// Its automaton.
    Dfa(u16),
    /// Its automaton, with gates (rules the backtracking matcher checks).
    Gated(u16, Vec<Gate>),
}

/// A rule of a state that its automaton has as a gate: if the automaton
/// finds it, its check decides; if that fails, the automaton of the rules
/// after it (if any) goes on.
#[derive(Debug)]
pub(crate) struct Gate {
    pub(crate) rule: u16,
    pub(crate) check: Check,
    pub(crate) fallback: Option<u16>,
}

/// How a gate is checked: by the backtracking matcher with a program, by a
/// lookup of the match in a list of words, or by the program only where the
/// match is longer than a number of bytes.
#[derive(Debug)]
pub(crate) enum Check {
    Prog(u16),
    Words(u16),
    Long(u16, u16),
}

/// A state: how it finds its rule, the rule that wins where the character
/// at the position is none of the ASCII characters in the mask (Pygments'
/// `default`), and the actions of its rules.
#[derive(Debug)]
pub(crate) struct State {
    pub(crate) name: String,
    pub(crate) find: Find,
    pub(crate) shortcut: Option<(u16, u128)>,
    pub(crate) rules: Vec<Action>,
}

/// What a rule does: its tokens, then pops and pushes.
#[derive(Debug)]
pub(crate) struct Action {
    pub(crate) kind: Kind,
    pub(crate) pop: Option<u32>,
    pub(crate) push: Vec<Push>,
}

/// The tokens of a rule.
#[derive(Debug)]
pub(crate) enum Kind {
    Nothing,
    Token(u16),
    Using(Using),
    Groups(Groups, Vec<Group>),
    Callback(String, Groups, Vec<Arg>),
}

/// Another lexer (`this` for the same) and its stack of states.
#[derive(Debug, Clone)]
pub(crate) struct Using {
    pub(crate) lexer: String,
    pub(crate) stack: Vec<u16>,
}

/// What `bygroups` does with a group.
#[derive(Debug)]
pub(crate) enum Group {
    Skip,
    Token(u16),
    Using(Using),
    Callback(String, Vec<Arg>),
}

/// How the groups of a match are found, and how many slots they take
/// (two per group, the match included).
#[derive(Debug)]
pub(crate) struct Groups {
    pub(crate) slots: u16,
    pub(crate) find: Slots,
}

/// How the groups of a match are found.
#[derive(Debug)]
pub(crate) enum Slots {
    /// The backtracking matcher found them.
    Marks,
    /// From the bounds of the match.
    Layout(Vec<Piece>),
    /// By the program.
    Captures(u16),
}

/// A piece of a layout (see `engine::Piece` in the library).
#[derive(Debug)]
pub(crate) enum Piece {
    Fixed(u16, u16),
    Run(u16, u16, u32),
    Rest(u16),
    Maybe(u16),
    /// A group whose bounds are those of the next pieces (that many).
    Span(u16, u16),
}

/// A change of the stack.
#[derive(Debug)]
#[allow(clippy::enum_variant_names)]
pub(crate) enum Push {
    Pop,
    PushTop,
    State(u16),
    /// The state, unless the next character is an ASCII character not in
    /// the mask (where the state's default rule would pop it at once).
    Unless(u16, u128),
}

/// A value a callback's closure has.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Arg {
    Bool(bool),
    Int(i64),
    Token(u16),
    /// A state of the lexer.
    State(u16),
}

/// A pattern of the lexer's Python code: its automaton, the program of
/// the backtracking matcher if it checks it, and its groups.
#[derive(Debug)]
pub(crate) struct Pattern {
    pub(crate) name: String,
    pub(crate) dfa: u16,
    pub(crate) prog: Option<u16>,
    pub(crate) groups: Groups,
    /// Text that every match of a pattern searched for has (none if it is
    /// not searched for, or has no such text).
    pub(crate) literal: String,
}

/// The encoder.
struct Out(Vec<u8>);

impl Out {
    fn uint(&mut self, mut v: u64) {
        loop {
            let byte = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                self.0.push(byte);
                return;
            }
            self.0.push(byte | 0x80);
        }
    }

    fn len(&mut self, n: usize) {
        self.uint(n as u64);
    }

    /// A number that may be none (`u16::MAX`): plus one.
    fn id(&mut self, v: u16) {
        self.uint(u64::from(v.wrapping_add(1)));
    }

    fn opt(&mut self, v: Option<u16>) {
        self.id(v.unwrap_or(u16::MAX));
    }

    fn flag(&mut self, b: bool) {
        self.0.push(u8::from(b));
    }

    fn u128(&mut self, v: u128) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    fn str(&mut self, s: &str) {
        self.len(s.len());
        self.0.extend_from_slice(s.as_bytes());
    }

    fn ids(&mut self, list: &[u16]) {
        self.len(list.len());
        for &v in list {
            self.id(v);
        }
    }
}

/// The data of a lexer: the header, the base lexer if any (its grammar's
/// name and the checksum of its body), and the body, compressed after the
/// base's body (whose bytes repeats may refer to).
pub(crate) fn encode(body: &[u8], base: Option<(&str, &[u8])>) -> Vec<u8> {
    let mut o = Out(MAGIC.to_vec());
    o.0.push(VERSION);
    let prefix = if let Some((name, base)) = base {
        o.str(name);
        o.uint(checksum(base));
        base
    } else {
        o.str("");
        &[]
    };
    o.0.extend(crate::codec::compress(prefix, body));
    o.0
}

/// The checksum of a base lexer's body, so that data compressed after
/// another body is rejected: eight bytes at a time (the last padded with
/// zeros), each mixed in as `FxHash` does, after the length.
pub(crate) fn checksum(body: &[u8]) -> u64 {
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

/// The base lexer and the body of data that [`encode`] wrote (`None` if it
/// is not valid), given the bodies of possible bases.
pub(crate) fn decode<'a>(
    data: &[u8],
    base_body: impl Fn(&str) -> Option<&'a [u8]>,
) -> Option<(Option<String>, Vec<u8>)> {
    if data.get(..4) != Some(MAGIC.as_slice()) || data.get(4) != Some(&VERSION) {
        return None;
    }
    let mut at = 5;
    let len = usize::try_from(uint(data, &mut at)?).ok()?;
    let name = std::str::from_utf8(data.get(at..at + len)?)
        .ok()?
        .to_owned();
    at += len;
    if name.is_empty() {
        return Some((None, crate::codec::decompress(&[], data.get(at..)?)?));
    }
    let sum = uint(data, &mut at)?;
    let prefix = base_body(&name)?;
    if checksum(prefix) != sum {
        return None;
    }
    Some((
        Some(name),
        crate::codec::decompress(prefix, data.get(at..)?)?,
    ))
}

/// A varint at `at`, which it moves past it.
fn uint(data: &[u8], at: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let b = *data.get(*at)?;
        *at += 1;
        v |= u64::from(b & 0x7f) << shift;
        if b < 0x80 {
            return Some(v);
        }
    }
    None
}

impl Grammar {
    /// The data after the header, not compressed.
    /// Writes the lists of words and those of them its options change.
    fn write_words(&self, o: &mut Out) {
        o.len(self.words.len());
        for list in &self.words {
            o.len(list.len());
            for w in list {
                o.str(w);
            }
        }
        o.len(self.sourced.len());
        for sourced in &self.sourced {
            sourced.write(o);
        }
    }

    pub(crate) fn body(&self) -> Vec<u8> {
        let mut o = Out(Vec::new());
        o.str(&self.name);
        o.str(&self.title);
        o.len(self.aliases.len());
        for alias in &self.aliases {
            o.str(alias);
        }
        o.flag(self.extended);
        o.str(self.filter.as_deref().unwrap_or_default());
        o.str(self.context.as_deref().unwrap_or_default());
        o.len(self.start.len());
        for state in &self.start {
            o.str(state);
        }
        o.len(self.start_options.len());
        for (option, value, state) in &self.start_options {
            o.str(option);
            o.str(value);
            o.str(state);
        }
        o.len(self.variants.len());
        for (option, value, grammar) in &self.variants {
            o.str(option);
            o.str(value);
            o.str(grammar);
        }
        o.len(self.tokens.len());
        for t in &self.tokens {
            o.str(t);
        }
        self.write_words(&mut o);
        o.len(self.remaps.len());
        for remap in &self.remaps {
            remap.write(&mut o);
        }
        o.len(self.sets.len());
        for set in &self.sets {
            o.u128(set.ascii);
            o.len(set.other.len());
            for &(lo, hi) in &set.other {
                o.uint(u64::from(lo));
                o.uint(u64::from(hi - lo));
            }
        }
        o.len(self.atoms.len());
        for atoms in &self.atoms {
            o.0.extend_from_slice(&atoms.ascii);
            o.len(atoms.other.len());
            let mut last = 0;
            for &(start, atom) in &atoms.other {
                o.uint(u64::from(start - last));
                o.0.push(atom);
                last = start;
            }
        }
        o.len(self.dfas.len());
        for dfa in &self.dfas {
            encode_dfa(&mut o, dfa);
        }
        o.len(self.progs.len());
        for prog in &self.progs {
            encode_prog(&mut o, prog);
        }
        o.len(self.looks.len());
        for look in &self.looks {
            encode_look(&mut o, look);
        }
        o.len(self.states.len());
        for state in &self.states {
            o.str(&state.name);
            encode_find(&mut o, &state.find);
            match state.shortcut {
                Some((rule, mask)) => {
                    o.flag(true);
                    o.id(rule);
                    o.u128(mask);
                }
                None => o.flag(false),
            }
            o.len(state.rules.len());
            for action in &state.rules {
                encode_action(&mut o, action);
            }
        }
        o.len(self.patterns.len());
        for p in &self.patterns {
            o.str(&p.name);
            o.id(p.dfa);
            o.opt(p.prog);
            encode_groups(&mut o, &p.groups);
            o.str(&p.literal);
        }
        o.0
    }
}

fn encode_dfa(o: &mut Out, dfa: &Dfa) {
    o.id(dfa.atoms);
    o.ids(&dfa.starts);
    o.id(dfa.terminals);
    o.len(dfa.leaves.len());
    for &(delayed, eoi, except, to, row, stay) in &dfa.leaves {
        o.id(delayed);
        o.id(eoi);
        o.id(except);
        o.id(to);
        o.uint(u64::from(row));
        o.id(stay);
    }
    o.len(dfa.trees.len());
    for &(look, yes, no) in &dfa.trees {
        o.id(look);
        o.id(yes);
        o.id(no);
    }
    o.len(dfa.stays.len());
    for &(mask, other) in &dfa.stays {
        o.u128(mask);
        o.flag(other);
    }
    o.ids(&dfa.table);
    o.ids(&dfa.dense);
    o.id(dfa.width);
    o.id(dfa.hot);
    o.id(dfa.plain);
}

fn encode_prog(o: &mut Out, prog: &Prog) {
    o.id(prog.start);
    o.id(prog.slots);
    o.len(prog.insts.len());
    for inst in &prog.insts {
        match *inst {
            Inst::Set(set, next) => {
                o.0.push(0);
                o.id(set);
                o.id(next);
            }
            Inst::Split(a, b) => {
                o.0.push(1);
                o.id(a);
                o.id(b);
            }
            Inst::Save(slot, next) => {
                o.0.push(2);
                o.id(slot);
                o.id(next);
            }
            Inst::Look(look, next) => {
                o.0.push(3);
                o.id(look);
                o.id(next);
            }
            Inst::Backref(group, ignore_case, next) => {
                o.0.push(4);
                o.id(group);
                o.flag(ignore_case);
                o.id(next);
            }
            Inst::SubLook(negate, body, next) => {
                o.0.push(5);
                o.flag(negate);
                o.id(body);
                o.id(next);
            }
            Inst::Match => o.0.push(6),
            Inst::Fail => o.0.push(7),
            Inst::Cond(group, yes, no) => {
                o.0.push(8);
                o.id(group);
                o.id(yes);
                o.id(no);
            }
        }
    }
    o.len(prog.settled.len());
    for &mask in &prog.settled {
        // `u64::MAX` (nothing settled) the most common: as 0.
        o.uint(mask.wrapping_add(1));
    }
    match &prog.ascii {
        None => o.0.push(0),
        Some(pieces) => {
            o.0.push(1);
            encode_pieces(o, pieces);
        }
    }
}

fn encode_look(o: &mut Out, look: &Look) {
    match *look {
        Look::TextStart => o.0.push(0),
        Look::LineStart => o.0.push(1),
        Look::TextEnd => o.0.push(2),
        Look::TextEndOrFinalNewline => o.0.push(3),
        Look::LineEnd => o.0.push(4),
        Look::Boundary(ascii, negate) => {
            o.0.push(5);
            o.flag(ascii);
            o.flag(negate);
        }
        Look::Next(set, negate) => {
            o.0.push(6);
            o.id(set);
            o.flag(negate);
        }
        Look::Prev(set, negate) => {
            o.0.push(7);
            o.id(set);
            o.flag(negate);
        }
        Look::Ahead(dfa, negate) => {
            o.0.push(8);
            o.id(dfa);
            o.flag(negate);
        }
        Look::Behind(width, dfa, negate) => {
            o.0.push(9);
            o.uint(u64::from(width));
            o.id(dfa);
            o.flag(negate);
        }
        Look::Seqs(ref seqs, behind, negate) => {
            o.0.push(10);
            o.len(seqs.len());
            for seq in seqs {
                o.len(seq.len());
                for step in seq {
                    match *step {
                        Step::Char(set) => {
                            o.0.push(0);
                            o.id(set);
                        }
                        Step::LineEnd => o.0.push(1),
                        Step::TextEnd => o.0.push(2),
                    }
                }
            }
            match behind {
                Some(width) => o.uint(u64::from(width) + 1),
                None => o.uint(0),
            }
            o.flag(negate);
        }
    }
}

fn encode_find(o: &mut Out, find: &Find) {
    match find {
        Find::Dfa(dfa) => {
            o.0.push(0);
            o.id(*dfa);
        }
        Find::Gated(dfa, gates) => {
            o.0.push(1);
            o.id(*dfa);
            o.len(gates.len());
            for gate in gates {
                o.id(gate.rule);
                match gate.check {
                    Check::Prog(prog) => {
                        o.0.push(0);
                        o.id(prog);
                    }
                    Check::Words(list) => {
                        o.0.push(1);
                        o.id(list);
                    }
                    Check::Long(prog, most) => {
                        o.0.push(2);
                        o.id(prog);
                        o.id(most);
                    }
                }
                o.opt(gate.fallback);
            }
        }
    }
}

fn encode_using(o: &mut Out, using: &Using) {
    o.str(&using.lexer);
    o.ids(&using.stack);
}

fn encode_args(o: &mut Out, args: &[Arg]) {
    o.len(args.len());
    for arg in args {
        match *arg {
            Arg::Bool(b) => {
                o.0.push(0);
                o.flag(b);
            }
            Arg::Int(i) => {
                o.0.push(1);
                // Zigzag: the sign in the lowest bit.
                o.uint(if i < 0 {
                    (i.unsigned_abs() - 1) << 1 | 1
                } else {
                    i.unsigned_abs() << 1
                });
            }
            Arg::Token(t) => {
                o.0.push(2);
                o.id(t);
            }
            Arg::State(s) => {
                o.0.push(3);
                o.id(s);
            }
        }
    }
}

fn encode_groups(o: &mut Out, groups: &Groups) {
    o.id(groups.slots);
    match &groups.find {
        Slots::Marks => o.0.push(0),
        Slots::Layout(pieces) => {
            o.0.push(1);
            encode_pieces(o, pieces);
        }
        Slots::Captures(prog) => {
            o.0.push(2);
            o.id(*prog);
        }
    }
}

fn encode_pieces(o: &mut Out, pieces: &[Piece]) {
    o.len(pieces.len());
    for piece in pieces {
        match *piece {
            Piece::Fixed(group, width) => {
                o.0.push(0);
                o.id(group);
                o.id(width);
            }
            Piece::Run(group, set, max) => {
                o.0.push(1);
                o.id(group);
                o.id(set);
                o.uint(u64::from(max));
            }
            Piece::Rest(group) => {
                o.0.push(2);
                o.id(group);
            }
            Piece::Maybe(group) => {
                o.0.push(3);
                o.id(group);
            }
            Piece::Span(group, count) => {
                o.0.push(4);
                o.id(group);
                o.id(count);
            }
        }
    }
}

fn encode_action(o: &mut Out, action: &Action) {
    match &action.kind {
        Kind::Nothing => o.0.push(0),
        Kind::Token(t) => {
            o.0.push(1);
            o.id(*t);
        }
        Kind::Using(using) => {
            o.0.push(2);
            encode_using(o, using);
        }
        Kind::Groups(slots, groups) => {
            o.0.push(3);
            encode_groups(o, slots);
            o.len(groups.len());
            for group in groups {
                match group {
                    Group::Skip => o.0.push(0),
                    Group::Token(t) => {
                        o.0.push(1);
                        o.id(*t);
                    }
                    Group::Using(using) => {
                        o.0.push(2);
                        encode_using(o, using);
                    }
                    Group::Callback(name, args) => {
                        o.0.push(3);
                        o.str(name);
                        encode_args(o, args);
                    }
                }
            }
        }
        Kind::Callback(name, slots, args) => {
            o.0.push(4);
            o.str(name);
            encode_groups(o, slots);
            encode_args(o, args);
        }
    }
    match action.pop {
        Some(n) => o.uint(u64::from(n) + 1),
        None => o.uint(0),
    }
    o.len(action.push.len());
    for push in &action.push {
        match *push {
            Push::Pop => o.0.push(0),
            Push::PushTop => o.0.push(1),
            Push::State(id) => {
                o.0.push(2);
                o.id(id);
            }
            Push::Unless(id, mask) => {
                o.0.push(3);
                o.id(id);
                o.u128(mask);
            }
        }
    }
}
