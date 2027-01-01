// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! What the lexers share: the automata over classes of characters that
//! find the rule of a state that matches, the tests of assertions, the
//! matchers of groups and of rules with backreferences, the budget of steps
//! and what Pygments' `RegexLexer` does where no rule matches.
//!
//! A lexer's data (`crate::data::Grammar`) has the tables of its automata,
//! which match over *atoms*, classes of characters its patterns do not tell
//! apart: ASCII characters by a table, others by a sorted list of runs.

use std::ops::Range;
use std::sync::Arc;

use crate::Out;
use crate::Token;
use crate::custom::{Each, Words};
use crate::data::{Data, Grammar, Remaps};
use crate::options::Options;
use crate::tables::ALNUM;

/// A lexer: Pygments' name of it, its aliases and what it is.
pub(crate) struct Info {
    pub(crate) name: &'static str,
    pub(crate) aliases: &'static [&'static str],
    pub(crate) kind: Kind,
}

/// What a lexer is.
pub(crate) enum Kind {
    /// Pygments' `TextLexer` and `OutputLexer`: the text as one token of
    /// this type.
    Whole(Token),
    /// Generated from Pygments' grammar: its data.
    Data(&'static Data),
    /// Hand-written.
    Native(NativeFn),
    /// Another lexer, with the changes of token types of this one's data:
    /// a Pygments class whose own `get_tokens_unprocessed` changes the types
    /// of the tokens of the lexer it derives from.
    Remapped {
        lexer: &'static Info,
        data: &'static Data,
    },
    /// Pygments' `DelegatingLexer`: the text with `language`, what that
    /// makes `needle` of with `root`.
    Delegate {
        root: &'static Info,
        language: &'static Info,
        needle: Token,
        /// The states `language` starts in.
        stack: &'static [&'static str],
    },
}

/// Lexes a text (at an offset in the code) from a stack of states.
pub(crate) type NativeFn = fn(&str, usize, &[u16], &mut Cx<'_>);

impl Info {
    /// Lexes `t` (at `base` in the code) from the stack of states.
    pub(crate) fn lex(&'static self, t: &str, base: usize, stack: &[u16], cx: &mut Cx<'_>) {
        match self.kind {
            Kind::Whole(token) => cx.push(token, base, base + t.len()),
            Kind::Data(data) => match data.grammar() {
                Some(g) => crate::interp::lex(g, t, base, stack, cx),
                None => cx.push(Token::Text, base, base + t.len()),
            },
            Kind::Native(lex) => lex(t, base, stack, cx),
            Kind::Remapped { lexer, data } => match data.grammar() {
                Some(g) => {
                    let words = cx.words_of(g);
                    cx.enter(Stage {
                        filter: None,
                        remaps: g.remaps.as_ref().map(|r| r.with(&words)),
                        words,
                        state: 0,
                    });
                    lexer.lex(t, base, stack, cx);
                    cx.leave();
                }
                None => lexer.lex(t, base, stack, cx),
            },
            Kind::Delegate {
                root,
                language,
                needle,
                stack,
            } => crate::custom::delegate(cx, t, base, root, (language, stack), needle),
        }
    }

    /// The ids of these states of the lexer's grammar (`root` for those it
    /// does not have, and for a lexer without a grammar).
    pub(crate) fn states(&self, names: &[&str]) -> Vec<u16> {
        let grammar = match self.kind {
            Kind::Data(data) => data.grammar(),
            Kind::Remapped { lexer, .. } => return lexer.states(names),
            _ => None,
        };
        names
            .iter()
            .map(|name| grammar.and_then(|g| g.state(name)).unwrap_or(0))
            .collect()
    }
}

/// No rule matched.
pub(crate) const NONE: u16 = u16::MAX;

/// How deep `using(this)` lexes within itself; beyond, the text is plain.
const MAX_DEPTH: u32 = 32;

/// The classes of characters of an automaton.
pub(crate) struct Atoms {
    pub(crate) ascii: [u8; 128],
    /// From U+0080 on: the first character of each run of characters of
    /// one atom (sorted), and the atom of each run.
    pub(crate) starts: Vec<u32>,
    pub(crate) other: Vec<u8>,
}

/// A set of characters: a bit per ASCII character, and sorted ranges.
pub(crate) struct Set {
    pub(crate) ascii: u128,
    pub(crate) other: Vec<(u32, u32)>,
}

impl Set {
    pub(crate) fn contains(&self, c: u32) -> bool {
        if c < 0x80 {
            return self.ascii >> c & 1 == 1;
        }
        let i = self.other.partition_point(|&(_, hi)| hi < c);
        self.other.get(i).is_some_and(|&(lo, _)| lo <= c)
    }
}

/// The character at `p` (not ASCII, `b` being UTF-8) and its length.
fn decode(b: &[u8], p: usize) -> (u32, usize) {
    let first = b.get(p).map_or(0, |&c| u32::from(c));
    let cont = |i: usize| b.get(p + i).map_or(0, |&c| u32::from(c & 0x3f));
    if first < 0xe0 {
        ((first & 0x1f) << 6 | cont(1), 2)
    } else if first < 0xf0 {
        ((first & 0x0f) << 12 | cont(1) << 6 | cont(2), 3)
    } else {
        (
            (first & 0x07) << 18 | cont(1) << 12 | cont(2) << 6 | cont(3),
            4,
        )
    }
}

/// The character at `p`, if there is one.
#[inline]
fn char_at(b: &[u8], p: usize) -> Option<u32> {
    let &c = b.get(p)?;
    Some(if c < 0x80 {
        u32::from(c)
    } else {
        decode(b, p).0
    })
}

/// The start of the character before `p`, if there is one.
#[inline]
fn char_start_before(b: &[u8], p: usize) -> Option<usize> {
    let mut i = p.checked_sub(1)?;
    while i > 0 && b.get(i).is_some_and(|&c| c & 0xc0 == 0x80) {
        i -= 1;
    }
    Some(i)
}

/// The atom of the non-ASCII character at `p` and where the next starts.
#[cold]
#[inline(never)]
fn atom_other(b: &[u8], p: usize, atoms: &Atoms) -> (u8, usize) {
    if let [atom] = atoms.other.as_slice() {
        // One atom for all: no need to decode.
        let len = match b.get(p) {
            Some(&c) if c >= 0xf0 => 4,
            Some(&c) if c >= 0xe0 => 3,
            _ => 2,
        };
        return (*atom, p + len);
    }
    let (c, len) = decode(b, p);
    let i = atoms.starts.partition_point(|&start| start <= c);
    let atom = atoms.other.get(i.wrapping_sub(1)).copied().unwrap_or(0);
    (atom, p + len)
}

/// No next state.
const DEAD: u16 = u16::MAX;

/// A deterministic automaton that matches the rules of a state (or the
/// pattern of a lookaround) at a position, as tables.
///
/// Its states are *leaves* and *tree nodes*: a tree node tests a look and
/// goes on to a leaf or a tree node (numbered after the leaves). A leaf has
/// the rule that matched before the last character (the automaton knows a
/// match only once it sees the character after it), the rule that matches if
/// the text ends, and its transitions: a row of `table` (one state per atom,
/// shared by leaves with the same row) but for one atom, its exception.
pub(crate) struct Dfa {
    /// Its classes of characters (in `Grammar::atoms`).
    pub(crate) atoms: u16,
    /// The class of each ASCII character (a copy of its classes').
    pub(crate) ascii: [u8; 128],
    /// The state to start in at the start of the text (0) or after a
    /// character of atom `a` (`a + 1`); just one if it is the same.
    pub(crate) starts: Vec<u16>,
    /// The state to start in after each ASCII character, if there is more
    /// than one start (see [`starts_by_byte`]; empty if not).
    pub(crate) ascii_starts: Vec<u16>,
    /// The first terminal leaf: they lead nowhere and come last.
    pub(crate) terminals: u16,
    /// Per leaf: the rule that matched before the last character and the
    /// rule that matches at the end of the text (`NONE` if none), the atom
    /// of the exception (`NONE` if none), its next state, where its row
    /// starts in `table`, and its table in `Grammar::stays` (0: none).
    pub(crate) leaves: Vec<(u16, u16, u16, u16, u32, u16)>,
    /// Per tree node: the look, the next state if it holds and if not.
    pub(crate) trees: Vec<(u16, u16, u16)>,
    /// Rows of next states (`DEAD`: none), one entry per atom.
    pub(crate) table: Vec<u16>,
    /// The rows of the hot leaves (the first `hot`), `1 << shift` entries
    /// each (a power of two at least the number of atoms, so that finding a
    /// row is a shift): their next state per atom (`DEAD`: none), without
    /// exception.
    pub(crate) dense: Vec<u16>,
    pub(crate) shift: u32,
    pub(crate) hot: usize,
    /// The first hot leaves (the first `plain`) are *plain*: no match
    /// before their last character and no character that leads back to
    /// them, so that `run` needs only their row to go on.
    pub(crate) plain: usize,
}

impl Default for Dfa {
    /// An automaton that matches nothing.
    fn default() -> Dfa {
        Dfa {
            atoms: 0,
            ascii: [0; 128],
            starts: Vec::new(),
            ascii_starts: Vec::new(),
            terminals: 0,
            leaves: Vec::new(),
            trees: Vec::new(),
            table: Vec::new(),
            dense: Vec::new(),
            shift: 0,
            hot: 0,
            plain: 0,
        }
    }
}

/// The table of `Dfa::stays` of a mask of ASCII characters, and of the
/// other characters (`other`).
pub(crate) fn stay(mask: u128, other: bool) -> [bool; 256] {
    let mut table = [other; 256];
    for (c, slot) in table.iter_mut().take(128).enumerate() {
        *slot = mask >> c & 1 == 1;
    }
    table
}

/// `Dfa::ascii_starts` of the atoms and starts of an automaton.
pub(crate) fn starts_by_byte(atoms: &Atoms, starts: &[u16]) -> Vec<u16> {
    atoms
        .ascii
        .iter()
        .map(|&a| starts.get(usize::from(a) + 1).copied().unwrap_or(DEAD))
        .collect()
}

/// The atom of the character before `p` (+ 1), 0 at the start.
fn atom_before(b: &[u8], p: usize, atoms: &Atoms) -> usize {
    match p.checked_sub(1).and_then(|i| b.get(i)) {
        None => 0,
        Some(&c) if c < 0x80 => {
            usize::from(atoms.ascii.get(usize::from(c)).copied().unwrap_or(0)) + 1
        }
        Some(_) => {
            char_start_before(b, p).map_or(0, |i| usize::from(atom_other(b, i, atoms).0) + 1)
        }
    }
}

/// The rule of automaton `d` of the grammar that matches at `p0` (the first
/// in order, as Python's `re` tries them) and the end of its match, or
/// `NONE`. Without budget left, `NONE`: a lookaround that a state's
/// automaton tests at each character could otherwise scan to the end of
/// the text each time, all within one token, before the budget is checked.
pub(crate) fn run(g: &Grammar, d: u16, b: &[u8], p0: usize, fuel: &mut usize) -> (u16, usize) {
    if *fuel == 0 {
        return (NONE, p0);
    }
    g.dfas
        .get(usize::from(d))
        .map_or((NONE, p0), |dfa| run_dfa(g, dfa, b, p0, fuel))
}

/// The rule of the automaton (of the grammar) that matches at `p0` (the
/// first in order, as Python's `re` tries them) and the end of its match,
/// or `NONE`.
// Inlined where a lexer runs its states' automata.
#[inline(always)]
#[allow(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    clippy::inline_always
)]
pub(crate) fn run_dfa(
    g: &Grammar,
    dfa: &Dfa,
    b: &[u8],
    p0: usize,
    fuel: &mut usize,
) -> (u16, usize) {
    let ascii = &dfa.ascii;
    let atoms = || g.atoms.get(usize::from(dfa.atoms));
    let mut p = p0;
    // Where the last character started.
    let mut q = p0;
    let (mut rule, mut end) = (NONE, p0);
    let start = if dfa.starts.len() == 1 {
        dfa.starts.first().copied()
    } else {
        match p0.checked_sub(1).and_then(|i| b.get(i)) {
            Some(&c) if c < 0x80 => dfa.ascii_starts.get(usize::from(c)).copied(),
            _ => atoms().and_then(|atoms| dfa.starts.get(atom_before(b, p0, atoms)).copied()),
        }
    };
    let mut s = usize::from(start.unwrap_or(DEAD));
    loop {
        if s >= dfa.leaves.len() {
            s = resolve(g, dfa, s, b, p, q, fuel);
        }
        // The leaves that lead to leaves.
        let next = loop {
            // Plain leaves on ASCII characters: just their rows.
            if s < dfa.plain {
                while let Some(&c) = b.get(p)
                    && c < 0x80
                {
                    q = p;
                    p += 1;
                    let a = ascii.get(usize::from(c)).copied().unwrap_or(0);
                    s = usize::from(
                        dfa.dense
                            .get((s << dfa.shift) + usize::from(a))
                            .copied()
                            .unwrap_or(DEAD),
                    );
                    if s >= dfa.plain {
                        break;
                    }
                }
                if s >= usize::from(dfa.terminals) {
                    break s as u16;
                }
            }
            let Some(&(delayed, eoi, except, to, row, stay)) = dfa.leaves.get(s) else {
                break DEAD;
            };
            if stay != 0 {
                p = skip(g, stay, b, p, &mut q);
            }
            if delayed != NONE {
                (rule, end) = (delayed, q);
            }
            q = p;
            let Some(&c) = b.get(p) else {
                if eoi != NONE {
                    (rule, end) = (eoi, p);
                }
                break DEAD;
            };
            let a = if c < 0x80 {
                p += 1;
                ascii.get(usize::from(c)).copied().unwrap_or(0)
            } else {
                let (a, next) = atoms().map_or((0, p + 1), |atoms| atom_other(b, p, atoms));
                p = next;
                a
            };
            let next = if s < dfa.hot {
                dfa.dense
                    .get((s << dfa.shift) + usize::from(a))
                    .copied()
                    .unwrap_or(DEAD)
            } else if u16::from(a) == except {
                to
            } else {
                dfa.table
                    .get(row as usize + usize::from(a))
                    .copied()
                    .unwrap_or(DEAD)
            };
            if next >= dfa.terminals {
                break next;
            }
            s = usize::from(next);
        };
        if next == DEAD {
            break;
        }
        s = usize::from(next);
        if s < dfa.leaves.len() {
            // A terminal leaf: its match, and no further.
            if let Some(&(delayed, ..)) = dfa.leaves.get(s)
                && delayed != NONE
            {
                (rule, end) = (delayed, q);
            }
            break;
        }
    }
    *fuel = fuel.saturating_sub(p - p0 + 1);
    (rule, end)
}

/// Past the characters from `p` on that lead the leaf back to itself (its
/// table `stay` in `Grammar::stays`); `q` gets where the last of them
/// starts.
#[inline]
fn skip(g: &Grammar, stay: u16, b: &[u8], p: usize, last: &mut usize) -> usize {
    let Some(table) = g.stays.get(usize::from(stay)) else {
        return p;
    };
    let rest = b.get(p..).unwrap_or_default();
    // An index of a byte into 256 entries is always in bounds.
    #[allow(clippy::indexing_slicing)]
    let count = rest
        .iter()
        .position(|&c| !table[usize::from(c)])
        .unwrap_or(rest.len());
    if count == 0 {
        return p;
    }
    let end = p + count;
    // The start of the last character (which may not be ASCII if all others
    // lead back too).
    *last = match b.get(end - 1) {
        Some(&c) if c < 0x80 => end - 1,
        _ => char_start_before(b, end).unwrap_or(end - 1),
    };
    end
}

/// The bit of a look of a tree node that tests it at the start of the last
/// character (`q`), not at the position.
const BEFORE: u16 = 0x8000;

/// The leaf that the tree node `s` leads to at `p` (or `q`, the start of the
/// last character, for looks that are tested there).
#[cold]
#[inline(never)]
#[allow(clippy::many_single_char_names)]
fn resolve(
    g: &Grammar,
    dfa: &Dfa,
    mut s: usize,
    b: &[u8],
    p: usize,
    q: usize,
    fuel: &mut usize,
) -> usize {
    let leaves = dfa.leaves.len();
    while s >= leaves {
        let Some(&(look, yes, no)) = dfa.trees.get(s - leaves) else {
            return usize::from(DEAD);
        };
        let at = if look & BEFORE != 0 { q } else { p };
        s = usize::from(if self::look(g, look & !BEFORE, b, at, fuel) {
            yes
        } else {
            no
        });
    }
    s
}

/// A test of the text at a position (see [`look`]), each negated or not.
pub(crate) enum Look {
    TextStart,
    LineStart,
    TextEnd,
    TextEndOrFinalNewline,
    LineEnd,
    /// `\b` (ASCII only or not).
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
    /// starting that many characters before it (behind); with the ASCII
    /// characters at which one of them may match (a bit each), and whether
    /// one of them does match at those (sequences of one character).
    Seqs(Vec<Vec<Step>>, Option<u32>, bool, (u128, bool)),
}

/// A step of a sequence of a lookaround.
#[derive(Clone, Copy)]
pub(crate) enum Step {
    /// A character of the set.
    Char(u16),
    /// `$` with `re.MULTILINE`.
    LineEnd,
    /// `\Z`.
    TextEnd,
}

/// Whether the sequence of a lookaround matches at `p`.
fn matches(g: &Grammar, seq: &[Step], b: &[u8], mut p: usize) -> bool {
    for &step in seq {
        match step {
            Step::Char(set) => {
                let Some(c) = char_at(b, p) else {
                    return false;
                };
                if !g.sets.get(usize::from(set)).is_some_and(|s| s.contains(c)) {
                    return false;
                }
                p += char_len(b, p);
            }
            Step::LineEnd => {
                if !line_end(b, p) {
                    return false;
                }
            }
            Step::TextEnd => {
                if p < b.len() {
                    return false;
                }
            }
        }
    }
    true
}

/// Whether look `id` of the grammar holds at `p`.
pub(crate) fn look(g: &Grammar, id: u16, b: &[u8], p: usize, fuel: &mut usize) -> bool {
    let set = |s: u16| g.sets.get(usize::from(s));
    match g.looks.get(usize::from(id)) {
        Some(Look::TextStart) => p == 0,
        Some(Look::LineStart) => line_start(b, p),
        Some(Look::TextEnd) => p >= b.len(),
        Some(Look::TextEndOrFinalNewline) => text_end_or_final_newline(b, p),
        Some(Look::LineEnd) => line_end(b, p),
        Some(&Look::Boundary(ascii, negate)) => boundary(b, p, ascii) != negate,
        Some(&Look::Next(s, negate)) => set(s).is_some_and(|s| next_in(b, p, s)) != negate,
        Some(&Look::Prev(s, negate)) => set(s).is_some_and(|s| prev_in(b, p, s)) != negate,
        Some(&Look::Ahead(d, negate)) => (run(g, d, b, p, fuel).0 != NONE) != negate,
        Some(&Look::Behind(width, d, negate)) => {
            usize::try_from(width)
                .ok()
                .and_then(|w| back(b, p, w))
                .is_some_and(|s| run(g, d, b, s, fuel).0 != NONE)
                != negate
        }
        Some(&Look::Seqs(_, None, negate, (first, exact)))
            if b.get(p)
                .is_some_and(|&c| c < 0x80 && (exact || first >> c & 1 == 0)) =>
        {
            // The ASCII character decides.
            let c = b.get(p).copied().unwrap_or(0);
            (first >> c & 1 == 1) != negate
        }
        Some(Look::Seqs(seqs, behind, negate, _)) => {
            let start = match behind {
                None => Some(p),
                Some(width) => usize::try_from(*width).ok().and_then(|w| back(b, p, w)),
            };
            start.is_some_and(|s| seqs.iter().any(|seq| matches(g, seq, b, s))) != *negate
        }
        None => false,
    }
}

/// Whether the character at `p` is in the set.
pub(crate) fn next_in(b: &[u8], p: usize, set: &Set) -> bool {
    char_at(b, p).is_some_and(|c| set.contains(c))
}

/// Whether the character before `p` is in the set.
pub(crate) fn prev_in(b: &[u8], p: usize, set: &Set) -> bool {
    char_start_before(b, p)
        .and_then(|i| char_at(b, i))
        .is_some_and(|c| set.contains(c))
}

/// The position `n` characters before `p`, if there are as many.
pub(crate) fn back(b: &[u8], p: usize, n: usize) -> Option<usize> {
    let mut p = p;
    for _ in 0..n {
        p = char_start_before(b, p)?;
    }
    Some(p)
}

/// Python's `\w` (with `re.ASCII` if `ascii`): `str.isalnum()` or `_`.
pub(crate) fn word(c: Option<u32>, ascii: bool) -> bool {
    c.is_some_and(|c| {
        if c < 0x80 {
            (c as u8).is_ascii_alphanumeric() || c == u32::from(b'_')
        } else if ascii {
            false
        } else {
            let i = ALNUM.partition_point(|&(_, hi)| hi < c);
            ALNUM.get(i).is_some_and(|&(lo, _)| lo <= c)
        }
    })
}

/// Python's `\b` (with `re.ASCII` if `ascii`).
pub(crate) fn boundary(b: &[u8], p: usize, ascii: bool) -> bool {
    let before = char_start_before(b, p).and_then(|i| char_at(b, i));
    word(before, ascii) != word(char_at(b, p), ascii)
}

/// `^` with `re.MULTILINE`.
pub(crate) fn line_start(b: &[u8], p: usize) -> bool {
    p == 0 || b.get(p - 1) == Some(&b'\n')
}

/// `$` with `re.MULTILINE`.
pub(crate) fn line_end(b: &[u8], p: usize) -> bool {
    p >= b.len() || b.get(p) == Some(&b'\n')
}

/// `$` without `re.MULTILINE`.
pub(crate) fn text_end_or_final_newline(b: &[u8], p: usize) -> bool {
    p >= b.len() || p + 1 == b.len() && b.get(p) == Some(&b'\n')
}

/// The state of a lexer that lexes a text: where the tokens go, the steps
/// it may still take and how deep `using(this)` nests.
pub(crate) struct Cx<'o> {
    pub(crate) out: &'o mut Out,
    /// The text that the tokens' ranges are in.
    text: &'o str,
    /// The lexers' own options for the lexers that run (the defaults for
    /// those that Pygments makes without them).
    pub(crate) options: &'o Options,
    /// What the lexers running do to their tokens (outermost first): each
    /// stage applies to the tokens of the lexers it runs, as a subclass's
    /// `get_tokens_unprocessed` sees all that its base class yields.
    stages: Vec<Stage>,
    /// The token types that a stage may change, and those before each
    /// stage.
    watched: TokenSet,
    saved: Vec<TokenSet>,
    /// Steps of the automata left: on input that makes the rules look far
    /// ahead again and again, the rest of the text is plain once it runs
    /// out, which keeps the time linear.
    pub(crate) fuel: usize,
    depth: u32,
    threads: Threads,
    /// The slots of the last match of [`backtrack`].
    marks: Vec<usize>,
    /// The stack of [`backtrack`] and of [`bounded`].
    frames: Vec<Back>,
    /// The steps and positions [`bounded`] has been at, a bit each.
    visited: Vec<u64>,
    /// The opcodes the Csound code defines, for the rest of the text (also
    /// in the other sections of a document), as Pygments' lexer keeps them
    /// in its class.
    #[cfg(feature = "lexers-csound")]
    pub(crate) csound_opcodes: std::collections::HashSet<String>,
    /// The lists of words of grammars (by their addresses) under options
    /// that change them, made once for all the lexes of a text.
    words: Vec<(usize, Options, Arc<[Words]>)>,
}

impl<'o> Cx<'o> {
    /// The lists of words of a grammar under the options of this lex: its
    /// own (made with the defaults) unless the options set one that
    /// changes them. (Called on every lex, also of parts of the code, as
    /// with `using(this)`.)
    #[inline]
    pub(crate) fn words_of(&mut self, g: &Grammar) -> Arc<[Words]> {
        if g.sourced.is_empty() || !self.options.has_own() {
            Arc::clone(&g.words)
        } else {
            self.changed_words(g)
        }
    }

    /// [`Cx::words_of`] with some of the lexers' own options set.
    #[cold]
    fn changed_words(&mut self, g: &Grammar) -> Arc<[Words]> {
        if !g.sourced.iter().any(|s| s.changed_by(self.options)) {
            return Arc::clone(&g.words);
        }
        let key = std::ptr::from_ref(g) as usize;
        if let Some((.., words)) = self
            .words
            .iter()
            .find(|(k, options, _)| *k == key && options == self.options)
        {
            return Arc::clone(words);
        }
        let mut lists: Vec<Words> = g.words.to_vec();
        for s in &g.sourced {
            if let Some(list) = lists.get_mut(s.list()) {
                *list = Words::new(s.words(s.all(), self.options));
            }
        }
        let words: Arc<[Words]> = lists.into();
        self.words
            .push((key, self.options.clone(), Arc::clone(&words)));
        words
    }

    pub(crate) fn new(out: &'o mut Out, text: &'o str) -> Cx<'o> {
        Cx {
            out,
            text,
            options: &crate::options::DEFAULT,
            stages: Vec::new(),
            watched: TokenSet::default(),
            saved: Vec::new(),
            fuel: text.len().saturating_mul(64).saturating_add(16384),
            depth: 0,
            threads: Threads::default(),
            marks: Vec::new(),
            frames: Vec::new(),
            visited: Vec::new(),
            #[cfg(feature = "lexers-csound")]
            csound_opcodes: std::collections::HashSet::new(),
            words: Vec::new(),
        }
    }

    /// Adds a token (`start..end` in the text), as the stages of the lexers
    /// running change it, innermost first.
    #[inline]
    pub(crate) fn push(&mut self, token: Token, start: usize, end: usize) {
        if self.watched.contains(token) {
            self.push_below(self.stages.len(), token, start, end);
        } else {
            self.out.push(token, start, end);
        }
    }

    /// Runs a stage for the tokens from now on (until [`Cx::leave`]).
    pub(crate) fn enter(&mut self, stage: Stage) {
        self.saved.push(self.watched);
        if let Some((_, types)) = stage.filter {
            self.watched.add(types);
        }
        if let Some(remaps) = &stage.remaps {
            remaps.watch(&mut self.watched);
        }
        self.stages.push(stage);
    }

    /// Ends the innermost stage.
    pub(crate) fn leave(&mut self) {
        self.stages.pop();
        self.watched = self.saved.pop().unwrap_or_default();
    }

    /// Adds a token through the stages below `level`: the filter of each
    /// (which may split it; its parts go on from there), then its remaps.
    fn push_below(&mut self, level: usize, token: Token, start: usize, end: usize) {
        let text = || self.text.get(start..end).unwrap_or_default();
        let mut token = token;
        let mut level = level;
        while let Some(below) = level.checked_sub(1) {
            level = below;
            let Some(stage) = self.stages.get_mut(level) else {
                break;
            };
            if let Some((filter, types)) = stage.filter
                && (types.is_empty() || types.contains(&token))
            {
                let mut parts = Vec::new();
                let Some(t) = filter(&stage.words, &mut stage.state, token, text(), &mut parts)
                else {
                    let mut at = start;
                    for (part, len) in parts {
                        let piece = self.text.get(at..at + len).unwrap_or_default();
                        let part = self
                            .stages
                            .get(level)
                            .and_then(|s| s.remaps.as_ref())
                            .map_or(part, |r| r.remap(part, piece));
                        self.push_below(level, part, at, at + len);
                        at += len;
                    }
                    return;
                };
                token = t;
            }
            if let Some(remaps) = self.stages.get(level).and_then(|s| s.remaps.as_ref()) {
                token = remaps.remap(token, text());
            }
        }
        self.out.push(token, start, end);
    }

    /// Lexes `t[start..end]` with `lexer` (Pygments' `using`) with the
    /// default options, or makes it plain text if that nests too deep.
    pub(crate) fn using(
        &mut self,
        lexer: &'static Info,
        t: &str,
        base: usize,
        (start, end): (usize, usize),
        stack: &[u16],
    ) {
        self.with_default_options(|cx| {
            cx.using_with_options(lexer, t, base, (start, end), stack);
        });
    }

    /// [`Cx::using`] with the options of the lexers that run, for a lexer
    /// that Pygments makes with them (`get_lexer_by_name(name,
    /// **self.options)`).
    pub(crate) fn using_with_options(
        &mut self,
        lexer: &'static Info,
        t: &str,
        base: usize,
        (start, end): (usize, usize),
        stack: &[u16],
    ) {
        self.nested(t, base, (start, end), |text, at, cx| {
            lexer.lex(text, at, stack, cx);
        });
    }

    /// [`Cx::using`] with these options, for a lexer that Pygments makes
    /// with options of its own choosing.
    pub(crate) fn using_with(
        &mut self,
        lexer: &'static Info,
        t: &str,
        base: usize,
        (start, end): (usize, usize),
        options: &Options,
    ) {
        let text = t.get(start..end).unwrap_or_default();
        match self.tokens_with(lexer, text, &[], options) {
            Some(tokens) => {
                for (token, range) in tokens.ranges() {
                    self.push(token, base + start + range.start, base + start + range.end);
                }
            }
            None => self.push(Token::Text, base + start, base + end),
        }
    }

    /// `f` with the default options, for lexers that Pygments makes
    /// without the options of the lexer that uses them.
    pub(crate) fn with_default_options<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let options = std::mem::replace(&mut self.options, &crate::options::DEFAULT);
        let result = f(self);
        self.options = options;
        result
    }

    /// Lexes `t[start..end]` with the grammar (Pygments' `using(this)`), or
    /// makes it plain text if that nests too deep.
    pub(crate) fn using_grammar(
        &mut self,
        g: &Grammar,
        t: &str,
        base: usize,
        (start, end): (usize, usize),
        stack: &[u16],
    ) {
        self.nested(t, base, (start, end), |text, at, cx| {
            crate::interp::lex(g, text, at, stack, cx);
        });
    }

    /// `lex` of `t[start..end]` (at its place in the code), one level
    /// deeper, or the text as plain text if that nests too deep.
    fn nested(
        &mut self,
        t: &str,
        base: usize,
        (start, end): (usize, usize),
        lex: impl FnOnce(&str, usize, &mut Cx<'o>),
    ) {
        if self.depth >= MAX_DEPTH {
            self.push(Token::Text, base + start, base + end);
            return;
        }
        self.depth += 1;
        lex(t.get(start..end).unwrap_or_default(), base + start, self);
        self.depth -= 1;
    }

    /// The tokens `lex` makes of the whole of `text` (which need not be part
    /// of the code: their ranges are in `text`), not joined, or None if that
    /// nests too deep. They take from this lexer's budget; the lexer has
    /// the options of the lexers that run.
    pub(crate) fn tokens_of(
        &mut self,
        lexer: &'static Info,
        text: &str,
        stack: &[u16],
    ) -> Option<Out> {
        self.tokens_with(lexer, text, stack, self.options)
    }

    /// [`Cx::tokens_of`] with these options.
    fn tokens_with(
        &mut self,
        lexer: &'static Info,
        text: &str,
        stack: &[u16],
        options: &Options,
    ) -> Option<Out> {
        if self.depth >= MAX_DEPTH {
            return None;
        }
        let mut out = Out::unjoined();
        let mut cx = Cx::new(&mut out, text);
        cx.options = options;
        cx.fuel = self.fuel;
        cx.depth = self.depth + 1;
        cx.swap_scratch(self);
        lexer.lex(text, 0, stack, &mut cx);
        self.fuel = cx.fuel;
        cx.swap_scratch(self);
        Some(out)
    }

    /// The text that the tokens' ranges are in.
    pub(crate) fn source(&self) -> &'o str {
        self.text
    }

    /// The tokens `lex` adds, not joined and without the changes of types
    /// of the lexers running (all that a lexer's own
    /// `get_tokens_unprocessed` gets from its rules), on this lexer's
    /// budget.
    pub(crate) fn collect(&mut self, lex: impl FnOnce(&mut Cx<'_>)) -> Vec<(Token, Range<usize>)> {
        let mut out = Out::unjoined();
        let mut cx = Cx::new(&mut out, self.text);
        cx.fuel = self.fuel;
        cx.depth = self.depth;
        cx.swap_scratch(self);
        lex(&mut cx);
        self.fuel = cx.fuel;
        cx.swap_scratch(self);
        out.ranges().collect()
    }

    /// Swaps the buffers of the matchers with those of `other`.
    fn swap_scratch(&mut self, other: &mut Cx<'_>) {
        std::mem::swap(&mut self.threads, &mut other.threads);
        std::mem::swap(&mut self.marks, &mut other.marks);
        std::mem::swap(&mut self.frames, &mut other.frames);
        std::mem::swap(&mut self.visited, &mut other.visited);
    }

    /// The slots of the last match of [`backtrack`].
    pub(crate) fn marks(&self, slots: &mut [usize]) {
        for (slot, &mark) in slots.iter_mut().zip(&self.marks) {
            *slot = mark;
        }
    }

    /// The token of group `i` (Pygments' `bygroups`), if it took part and
    /// is not empty.
    pub(crate) fn group(&mut self, token: Token, base: usize, slots: &[usize], i: usize) {
        if let (Some(&start), Some(&end)) = (slots.get(2 * i), slots.get(2 * i + 1))
            && start < end
            && end != usize::MAX
        {
            self.push(token, base + start, base + end);
        }
    }
}

/// A set of token types.
#[derive(Clone, Copy, Default)]
pub(crate) struct TokenSet([u64; 4]);

impl TokenSet {
    /// Adds these types (all if none).
    pub(crate) fn add(&mut self, types: &[Token]) {
        if types.is_empty() {
            self.0 = [u64::MAX; 4];
        }
        for &t in types {
            let i = t as usize;
            if let Some(word) = self.0.get_mut(i / 64) {
                *word |= 1 << (i % 64);
            } else {
                // More types than the set holds: all of them, to be safe.
                self.0 = [u64::MAX; 4];
            }
        }
    }

    /// Whether the type is in the set (a type past its end always is).
    #[inline]
    pub(crate) fn contains(&self, t: Token) -> bool {
        let i = t as usize;
        self.0
            .get(i / 64)
            .is_none_or(|word| word >> (i % 64) & 1 == 1)
    }
}

/// What a lexer does to all the tokens while it runs (also to those of the
/// lexers it uses): its filter of single tokens, then its changes of token
/// types.
pub(crate) struct Stage {
    /// The filter and the token types it changes (all if none).
    pub(crate) filter: Option<(Each, &'static [Token])>,
    /// The lexer's lists of words (for the filter).
    pub(crate) words: Arc<[Words]>,
    /// The filter's state, from token to token.
    pub(crate) state: u32,
    pub(crate) remaps: Option<Arc<Remaps>>,
}

/// A piece of a rule that is a sequence of pieces whose bounds follow from
/// the match (see [`layout`]); each with its group (0: none).
pub(crate) enum Piece {
    /// A fixed number of characters.
    Fixed(u16, u16),
    /// The characters of the set, at most as many as given; what follows
    /// cannot start with one of them (before the rest; or the rest can do
    /// without them, so that taking all of them is right), or what comes
    /// before cannot end with one of them (after the rest).
    Run(u16, u16, u32),
    /// What is left between the pieces before it and the fixed pieces after
    /// it.
    Rest(u16),
    /// The rest, of an optional group that cannot match nothing: it took
    /// no part in the match if the rest is empty.
    Maybe(u16),
    /// A group whose bounds are those of the next pieces (that many; before
    /// the rest).
    Span(u16, u16),
}

/// The length of the character at `p` (1 at the end).
fn char_len(b: &[u8], p: usize) -> usize {
    match b.get(p) {
        Some(&c) if c >= 0x80 => decode(b, p).1,
        _ => 1,
    }
}

/// The positions of the groups of a match from `start` to `end` of a rule
/// that is a sequence of pieces whose bounds follow from the match.
#[allow(clippy::many_single_char_names)]
pub(crate) fn layout(
    sets: &[Set],
    pieces: &[Piece],
    b: &[u8],
    (start, end): (usize, usize),
    slots: &mut [usize],
) {
    let mut p = start;
    let mut rest = None;
    // The span being found: its group, its start and the pieces left.
    let mut span: Option<(u16, usize, u16)> = None;
    for (i, piece) in pieces.iter().enumerate() {
        let from = p;
        if let Piece::Span(group, count) = *piece {
            span = Some((group, p, count));
            continue;
        }
        match *piece {
            Piece::Fixed(group, width) => {
                for _ in 0..width {
                    p += char_len(b, p);
                }
                set(slots, group, from, p);
            }
            Piece::Run(group, chars, max) => {
                let Some(chars) = sets.get(usize::from(chars)) else {
                    continue;
                };
                let mut n = 0;
                while n < max && p < end && char_at(b, p).is_some_and(|c| chars.contains(c)) {
                    p += char_len(b, p);
                    n += 1;
                }
                set(slots, group, from, p);
            }
            Piece::Rest(group) => {
                rest = Some((i, group, false));
                break;
            }
            Piece::Maybe(group) => {
                rest = Some((i, group, true));
                break;
            }
            Piece::Span(..) => {}
        }
        if let Some((group, at, left)) = span {
            if left <= 1 {
                set(slots, group, at, p);
                span = None;
            } else {
                span = Some((group, at, left - 1));
            }
        }
    }
    let Some((i, group, optional)) = rest else {
        return;
    };
    let mut e = end;
    for piece in pieces.iter().skip(i + 1).rev() {
        let to = e;
        match *piece {
            Piece::Fixed(group, width) => {
                e = back(b, e, usize::from(width)).unwrap_or(e);
                set(slots, group, e, to);
            }
            Piece::Run(group, chars, max) => {
                let Some(chars) = sets.get(usize::from(chars)) else {
                    continue;
                };
                let mut n = 0;
                while n < max
                    && e > p
                    && let Some(s) = char_start_before(b, e)
                    && char_at(b, s).is_some_and(|c| chars.contains(c))
                {
                    e = s;
                    n += 1;
                }
                set(slots, group, e, to);
            }
            Piece::Rest(_) | Piece::Maybe(_) | Piece::Span(..) => {}
        }
    }
    if !optional || p < e {
        set(slots, group, p, e);
    }
}

fn set(slots: &mut [usize], group: u16, start: usize, end: usize) {
    if group != 0 {
        let i = 2 * usize::from(group);
        if let Some(s) = slots.get_mut(i) {
            *s = start;
        }
        if let Some(s) = slots.get_mut(i + 1) {
            *s = end;
        }
    }
}

/// The span of group `i`, if it took part in the match.
pub(crate) fn span(slots: &[usize], i: usize) -> Option<(usize, usize)> {
    match (slots.get(2 * i), slots.get(2 * i + 1)) {
        (Some(&start), Some(&end)) if start != usize::MAX && end != usize::MAX => {
            Some((start, end))
        }
        _ => None,
    }
}

/// Pygments' `RegexLexer` where no rule matches at `*pos`: a line end
/// (a token of type `newline`: whitespace, or text in an
/// `ExtendedRegexLexer`) resets the stack to the root state, any other
/// character is an error.
pub(crate) fn no_match(
    b: &[u8],
    base: usize,
    pos: &mut usize,
    stack: &mut Vec<u16>,
    cx: &mut Cx<'_>,
    newline: Token,
) {
    let start = *pos;
    if b.get(start) == Some(&b'\n') {
        stack.clear();
        stack.push(0);
        cx.push(newline, base + start, base + start + 1);
        *pos += 1;
    } else {
        let len = match b.get(start) {
            Some(&c) if c >= 0x80 => decode(b, start).1,
            _ => 1,
        };
        cx.push(Token::Error, base + start, base + start + len);
        *pos += len;
    }
    cx.fuel = cx.fuel.saturating_sub(1);
}

/// The state on top of the stack (the root state if it is empty).
#[inline]
pub(crate) fn top(stack: &[u16]) -> u16 {
    stack.last().copied().unwrap_or(0)
}

/// Pops `n` states (Pygments' `#pop:n`), keeping the root state.
pub(crate) fn pop(stack: &mut Vec<u16>, n: usize) {
    stack.truncate(stack.len().saturating_sub(n).max(1));
}

/// Pygments' `#pop` in a list of new states.
pub(crate) fn pop_one(stack: &mut Vec<u16>) {
    if stack.len() > 1 {
        stack.pop();
    }
}

/// Pygments' `#push`.
pub(crate) fn push_top(stack: &mut Vec<u16>) {
    if let Some(&top) = stack.last() {
        stack.push(top);
    }
}

/// A step of the automaton of a rule with groups (see [`captures`]).
pub(crate) enum Inst {
    /// Consumes a character of the set (in `Grammar::sets`) and goes on.
    Set(u16, u16),
    /// Goes on with the first, then the second.
    Split(u16, u16),
    /// Records the position in a slot.
    Save(u16, u16),
    /// Goes on if the look holds.
    Look(u16, u16),
    /// Consumes what the group matched, ignoring case if so (for
    /// [`backtrack`] only).
    Backref(u16, bool, u16),
    /// Goes on if the steps from the second (up to their `Match`) match
    /// here, or if they do not if the first is true: a lookahead with a
    /// backreference (for [`backtrack`] only).
    SubLook(bool, u16, u16),
    /// The first step if the group has matched, else the second: a
    /// conditional group (for [`backtrack`] only).
    Cond(u16, u16, u16),
    Match,
    Fail,
}

/// Code put together from pieces of a text, with tokens of the text to
/// insert between them, which [`Spliced::splice`] puts together with those of
/// the code as Pygments' `do_insertions` does.
#[derive(Default)]
pub(crate) struct Spliced {
    pub(crate) code: String,
    /// Per piece: where it starts in the code and in the text.
    runs: Vec<(usize, usize)>,
    /// Where in the code, and the token (its range in the text).
    insertions: Vec<(usize, Token, Range<usize>)>,
}

impl Spliced {
    /// Adds `t[start..end]` to the code.
    pub(crate) fn push(&mut self, t: &str, start: usize, end: usize) {
        // A piece that goes on where the last one ended in the text extends
        // its run (as lines of a Makefile do between directives).
        let len = self.code.len();
        if !matches!(self.runs.last(), Some(&(c, s)) if s + (len - c) == start) {
            self.runs.push((len, start));
        }
        self.code.push_str(t.get(start..end).unwrap_or_default());
    }

    /// Inserts the token (`start..end` in the text) at the end of the code.
    pub(crate) fn insert(&mut self, token: Token, start: usize, end: usize) {
        self.insertions.push((self.code.len(), token, start..end));
    }

    /// Whether there is anything to insert.
    pub(crate) fn has_insertions(&self) -> bool {
        !self.insertions.is_empty()
    }

    /// The tokens of the code and the insertions, put together by [`splice`].
    pub(crate) fn splice(
        &self,
        found: impl IntoIterator<Item = (Token, Range<usize>)>,
        add: impl FnMut(Token, Range<usize>),
    ) {
        let runs = self.runs.iter().copied();
        splice(runs, self.insertions.iter().cloned(), found, add);
    }
}

/// The tokens `found` in code put together from pieces of a text (their
/// ranges are in the code, in order) and the insertions between the pieces,
/// put together as Pygments' `do_insertions` does, in the text: an insertion
/// goes before the token that ends after its place (splitting it), and the
/// empty tokens go, if there are insertions. `runs` has where each piece
/// starts in the code and in the text, `insertions` where in the code each
/// one goes, and the token (its range in the text); both in order.
pub(crate) fn splice(
    mut runs: impl Iterator<Item = (usize, usize)>,
    mut insertions: impl Iterator<Item = (usize, Token, Range<usize>)>,
    found: impl IntoIterator<Item = (Token, Range<usize>)>,
    mut add: impl FnMut(Token, Range<usize>),
) {
    // Where in the text a place in the code is: the pieces between
    // insertions are runs of the text. The places come in order, so the run
    // moves only forward.
    let mut run = (0, 0);
    let mut next_run = runs.next();
    let mut piece = |token: Token, from: usize, to: usize| {
        while let Some(next) = next_run
            && next.0 <= from
        {
            run = next;
            next_run = runs.next();
        }
        let start = run.1 + (from - run.0);
        (token, start..start + (to - from))
    };
    let mut pending = insertions.next();
    if pending.is_none() {
        for (token, range) in found {
            let (token, range) = piece(token, range.start, range.end);
            add(token, range);
        }
        return;
    }
    for (token, range) in found {
        let mut from = range.start;
        while let Some((index, inserted, text)) = &pending
            && *index <= range.end
        {
            let index = *index;
            if index > from {
                let (token, range) = piece(token, from, index);
                add(token, range);
            }
            add(*inserted, text.clone());
            from = from.max(index);
            pending = insertions.next();
        }
        if from < range.end {
            let (token, range) = piece(token, from, range.end);
            add(token, range);
        }
    }
    for (_, token, text) in pending.into_iter().chain(insertions) {
        add(token, text);
    }
}

/// What [`backtrack`] goes back to.
enum Back {
    /// Another way: the step and the position.
    Try(u16, usize),
    /// A slot's value before the way that failed.
    Restore(u16, usize),
}

/// The end of the match of `prog` at `start` as Python's backtracking finds
/// it (for rules with backreferences; their groups go to `Cx::marks`), or
/// None. Every step takes from the budget: without any left, there is no
/// match (and the lexer makes the rest plain text).
#[allow(clippy::many_single_char_names)]
pub(crate) fn backtrack(
    g: &Grammar,
    prog: &Prog,
    b: &[u8],
    start: usize,
    cx: &mut Cx<'_>,
) -> Option<usize> {
    let Cx {
        fuel,
        marks,
        frames,
        ..
    } = cx;
    marks.clear();
    marks.resize(usize::from(prog.slots), usize::MAX);
    frames.clear();
    let end = descend(g, prog, b, prog.start, start, marks, frames, fuel)?;
    if let Some(m) = marks.get_mut(0) {
        *m = start;
    }
    if let Some(m) = marks.get_mut(1) {
        *m = end;
    }
    Some(end)
}

/// The end of the first match of the steps from `pc` at `p` (as Python's
/// backtracking finds it), with the frames above those there now; they are
/// gone again after. Lookaheads with backreferences descend once more (as
/// deep as the pattern nests them).
#[allow(clippy::many_single_char_names, clippy::too_many_arguments)]
fn descend(
    g: &Grammar,
    prog: &Prog,
    b: &[u8],
    pc: u16,
    p: usize,
    marks: &mut [usize],
    frames: &mut Vec<Back>,
    fuel: &mut usize,
) -> Option<usize> {
    let floor = frames.len();
    frames.push(Back::Try(pc, p));
    let mut found = None;
    'frames: while frames.len() > floor {
        let Some(frame) = frames.pop() else { break };
        let (mut pc, mut p) = match frame {
            Back::Restore(slot, value) => {
                if let Some(m) = marks.get_mut(usize::from(slot)) {
                    *m = value;
                }
                continue;
            }
            Back::Try(pc, p) => (pc, p),
        };
        loop {
            if *fuel == 0 {
                break 'frames;
            }
            *fuel -= 1;
            match prog.insts.get(usize::from(pc)) {
                Some(&Inst::Set(set, next)) => match char_at(b, p) {
                    Some(c) if g.sets.get(usize::from(set)).is_some_and(|s| s.contains(c)) => {
                        p += char_len(b, p);
                        pc = next;
                    }
                    _ => break,
                },
                Some(&Inst::Split(first, second)) => {
                    // A way that starts with a character it does not find
                    // here ends there: neither tried nor kept.
                    let c = char_at(b, p);
                    let (way, other) = if fails(g, prog, first, c) {
                        (second, first)
                    } else if fails(g, prog, second, c) {
                        (first, second)
                    } else {
                        frames.push(Back::Try(second, p));
                        pc = first;
                        continue;
                    };
                    // Two steps per character, one of them taken above.
                    let run = looped(g, prog, b, pc, (way, other), p, fuel.div_ceil(2));
                    if run > 0 {
                        p += run;
                        *fuel = fuel.saturating_sub(2 * run - 1);
                    } else {
                        pc = way;
                    }
                }
                Some(&Inst::Save(slot, next)) => {
                    if let Some(m) = marks.get_mut(usize::from(slot)) {
                        frames.push(Back::Restore(slot, *m));
                        *m = p;
                    }
                    pc = next;
                }
                Some(&Inst::Look(id, next)) => {
                    if !look(g, id, b, p, fuel) {
                        break;
                    }
                    pc = next;
                }
                Some(&Inst::SubLook(negate, body, next)) => {
                    if sub_look(g, prog, b, body, p, marks, frames, fuel) == negate {
                        break;
                    }
                    pc = next;
                }
                Some(&Inst::Cond(group, yes, no)) => {
                    let group = usize::from(group);
                    let matched = marks.get(2 * group).is_some_and(|&s| s != usize::MAX)
                        && marks.get(2 * group + 1).is_some_and(|&e| e != usize::MAX);
                    pc = if matched { yes } else { no };
                }
                Some(&Inst::Backref(group, ignore_case, next)) => {
                    let group = usize::from(group);
                    let (Some(&s), Some(&e)) = (marks.get(2 * group), marks.get(2 * group + 1))
                    else {
                        break;
                    };
                    let Some(text) = b.get(s..e) else { break };
                    let Some(len) = same(b, p, text, ignore_case) else {
                        break;
                    };
                    *fuel = fuel.saturating_sub(len);
                    p += len;
                    pc = next;
                }
                Some(Inst::Match) => {
                    found = Some(p);
                    break 'frames;
                }
                Some(Inst::Fail) | None => break,
            }
        }
    }
    frames.truncate(floor);
    found
}

/// Whether the lookahead from step `body` matches at `p`. Its groups keep
/// what it matched (if it is a positive one); going back before it, they
/// are as they were. (Apart from [`descend`]'s loop, which stays faster
/// without it.)
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn sub_look(
    g: &Grammar,
    prog: &Prog,
    b: &[u8],
    body: u16,
    p: usize,
    marks: &mut [usize],
    frames: &mut Vec<Back>,
    fuel: &mut usize,
) -> bool {
    for (slot, &m) in (0u16..).zip(marks.iter()) {
        frames.push(Back::Restore(slot, m));
    }
    descend(g, prog, b, body, p, marks, frames, fuel).is_some()
}

/// Whether step `pc` consumes a character of a set that `c` (the character
/// at the position, if any) is not in.
#[inline]
fn fails(g: &Grammar, prog: &Prog, pc: u16, c: Option<u32>) -> bool {
    matches!(prog.insts.get(usize::from(pc)), Some(&Inst::Set(set, _))
        if !c.is_some_and(|c| g.sets.get(usize::from(set)).is_some_and(|s| s.contains(c))))
}

/// How many ASCII characters from `p` on (at most `most`) the loop at the
/// split `pc` can only go on with: its one way is a set that leads back to
/// the split, the other a set without these characters, so that nothing is
/// kept to go back to. 0 if the split is no such loop.
#[inline]
fn looped(
    g: &Grammar,
    prog: &Prog,
    b: &[u8],
    pc: u16,
    (way, other): (u16, u16),
    p: usize,
    most: usize,
) -> usize {
    let inst = |pc: u16| prog.insts.get(usize::from(pc));
    let ascii = |set: u16| g.sets.get(usize::from(set)).map_or(0, |s| s.ascii);
    let (Some(&Inst::Set(set, next)), Some(&Inst::Set(out, _))) = (inst(way), inst(other)) else {
        return 0;
    };
    if next != pc {
        return 0;
    }
    let only = ascii(set) & !ascii(out);
    b.get(p..)
        .unwrap_or_default()
        .iter()
        .take(most)
        .take_while(|&&c| c < 0x80 && only >> c & 1 == 1)
        .count()
}

/// The length of what at `p` is `text` (ignoring case as Python's `re` does
/// for backreferences: the simple lowercase of each character), if it is.
fn same(b: &[u8], p: usize, text: &[u8], ignore_case: bool) -> Option<usize> {
    if !ignore_case {
        return b.get(p..)?.starts_with(text).then_some(text.len());
    }
    let lower = |c: u32| {
        let c = char::from_u32(c).unwrap_or_default();
        let mut l = c.to_lowercase();
        match (l.next(), l.next()) {
            (Some(one), None) => one,
            _ => c,
        }
    };
    let (mut done, mut end) = (0, p);
    while done < text.len() {
        if lower(char_at(text, done)?) != lower(char_at(b, end)?) {
            return None;
        }
        done += char_len(text, done);
        end += char_len(b, end);
    }
    Some(end - p)
}

/// The rule found by the automaton of the rules from `first` on, numbered
/// among all rules of the state.
pub(crate) fn offset(found: (u16, usize), first: u16) -> (u16, usize) {
    if found.0 == NONE {
        found
    } else {
        (found.0.saturating_add(first), found.1)
    }
}

/// The automaton of a rule with groups.
pub(crate) struct Prog {
    pub(crate) start: u16,
    /// The number of slots (two per group, group 0 included).
    pub(crate) slots: u16,
    pub(crate) insts: Vec<Inst>,
    /// Per step, the slots that every way from it to the match records
    /// after its last character, if no other slot is recorded on the way
    /// (`u64::MAX` if not): once every thread is at such a step with the
    /// same slots, the rest of the slots are the end of the match.
    pub(crate) settled: Vec<u64>,
    /// The layout of a match of ASCII characters only, if there is one (the
    /// sets of its runs are apart from what is around them only there).
    pub(crate) ascii: Option<Vec<Piece>>,
}

#[derive(Default)]
struct Threads {
    current: Vec<u16>,
    next: Vec<u16>,
    /// The slots of the threads, `slots.len()` per thread.
    current_slots: Vec<usize>,
    next_slots: Vec<usize>,
    seen: Vec<u32>,
    generation: u32,
    stack: Vec<Frame>,
    scratch: Vec<usize>,
}

enum Frame {
    Explore(u16),
    Restore(usize, usize),
}

/// The most bits [`bounded`] marks the steps and positions it has been at
/// with (one per step of the program and position of the match).
const BOUNDED_BITS: usize = 1 << 18;

/// The positions of the groups of the match of `prog` from `start` to
/// `end` (which the automaton of the state found) into `slots` (group i in
/// slots 2i and 2i + 1, `usize::MAX` where a group took no part), as
/// Python's backtracking sets them: by its layout for a match of ASCII
/// characters only, by [`bounded`] for short matches, else by a Pike VM that
/// keeps the threads in the order of preference.
pub(crate) fn captures(
    g: &Grammar,
    prog: &Prog,
    b: &[u8],
    start: usize,
    end: usize,
    cx: &mut Cx<'_>,
    slots: &mut [usize],
) -> bool {
    if let Some(pieces) = &prog.ascii
        && b.get(start..end).is_some_and(<[u8]>::is_ascii)
    {
        layout(&g.sets, pieces, b, (start, end), slots);
        return true;
    }
    if (end - start + 1).saturating_mul(prog.insts.len()) <= BOUNDED_BITS {
        bounded(g, prog, b, start, end, cx, slots)
    } else {
        pike(g, prog, b, start, end, cx, slots)
    }
}

/// [`captures`] by backtracking as Python's `re` does, but never twice from
/// the same step at the same position: that way failed before (what follows
/// a step depends only on the step and the position, as the programs of
/// [`captures`] have no backreferences), which keeps the time linear in the
/// steps times the length of the match.
#[allow(clippy::many_single_char_names)]
fn bounded(
    g: &Grammar,
    prog: &Prog,
    b: &[u8],
    start: usize,
    end: usize,
    cx: &mut Cx<'_>,
    slots: &mut [usize],
) -> bool {
    let Cx {
        fuel,
        frames,
        visited,
        ..
    } = cx;
    let len = end - start + 1;
    visited.clear();
    visited.resize((prog.insts.len() * len).div_ceil(64), 0);
    frames.clear();
    frames.push(Back::Try(prog.start, start));
    while let Some(frame) = frames.pop() {
        let (mut pc, mut p) = match frame {
            Back::Restore(slot, value) => {
                if let Some(s) = slots.get_mut(usize::from(slot)) {
                    *s = value;
                }
                continue;
            }
            Back::Try(pc, p) => (pc, p),
        };
        loop {
            let bit = usize::from(pc) * len + (p - start);
            let Some(word) = visited.get_mut(bit / 64) else {
                break;
            };
            if *word >> (bit % 64) & 1 == 1 {
                break;
            }
            *word |= 1 << (bit % 64);
            *fuel = fuel.saturating_sub(1);
            match prog.insts.get(usize::from(pc)) {
                Some(&Inst::Set(set, next)) => match char_at(b, p) {
                    Some(c)
                        if p < end
                            && g.sets.get(usize::from(set)).is_some_and(|s| s.contains(c)) =>
                    {
                        p += char_len(b, p);
                        pc = next;
                    }
                    _ => break,
                },
                Some(&Inst::Split(first, second)) => {
                    frames.push(Back::Try(second, p));
                    pc = first;
                }
                Some(&Inst::Save(slot, next)) => {
                    if let Some(s) = slots.get_mut(usize::from(slot)) {
                        frames.push(Back::Restore(slot, *s));
                        *s = p;
                    }
                    pc = next;
                }
                Some(&Inst::Look(id, next)) => {
                    if !look(g, id, b, p, fuel) {
                        break;
                    }
                    pc = next;
                }
                Some(Inst::Match) if p == end => {
                    frames.clear();
                    return true;
                }
                _ => break,
            }
        }
    }
    false
}

/// [`captures`] by a Pike VM.
#[allow(clippy::too_many_lines)]
fn pike(
    g: &Grammar,
    prog: &Prog,
    b: &[u8],
    start: usize,
    end: usize,
    cx: &mut Cx<'_>,
    slots: &mut [usize],
) -> bool {
    let th = &mut cx.threads;
    let fuel = &mut cx.fuel;
    let n = slots.len();
    if th.seen.len() < prog.insts.len() {
        th.seen.resize(prog.insts.len(), 0);
    }
    th.current.clear();
    th.current_slots.clear();
    th.scratch.clear();
    th.scratch.resize(n, usize::MAX);
    th.generation = th.generation.wrapping_add(1);
    let mut matched = false;
    let mut pos = start;
    {
        let Threads {
            next,
            next_slots,
            seen,
            generation,
            stack,
            scratch,
            ..
        } = th;
        next.clear();
        next_slots.clear();
        if add(
            g,
            prog,
            b,
            pos,
            fuel,
            prog.start,
            scratch,
            (next, next_slots),
            seen,
            *generation,
            stack,
        ) && pos == end
        {
            slots.copy_from_slice(scratch);
            matched = true;
        }
    }
    std::mem::swap(&mut th.current, &mut th.next);
    std::mem::swap(&mut th.current_slots, &mut th.next_slots);
    while !matched && pos < end && !th.current.is_empty() {
        if settled(prog, th, n, end, slots) {
            return true;
        }
        let Some(c) = char_at(b, pos) else { break };
        let len = match b.get(pos) {
            Some(&c) if c >= 0x80 => decode(b, pos).1,
            _ => 1,
        };
        let next_pos = pos + len;
        *fuel = fuel.saturating_sub(th.current.len());
        th.generation = th.generation.wrapping_add(1);
        th.next.clear();
        th.next_slots.clear();
        let Threads {
            current,
            next,
            current_slots,
            next_slots,
            seen,
            generation,
            stack,
            scratch,
        } = th;
        for (i, &pc) in current.iter().enumerate() {
            let Some(&Inst::Set(set, to)) = prog.insts.get(usize::from(pc)) else {
                continue;
            };
            if !g.sets.get(usize::from(set)).is_some_and(|s| s.contains(c)) {
                continue;
            }
            scratch.clear();
            scratch.extend_from_slice(current_slots.get(i * n..(i + 1) * n).unwrap_or_default());
            if add(
                g,
                prog,
                b,
                next_pos,
                fuel,
                to,
                scratch,
                (next, next_slots),
                seen,
                *generation,
                stack,
            ) {
                if next_pos == end {
                    slots.copy_from_slice(scratch);
                    matched = true;
                }
                // Threads after a match are never preferred to it.
                break;
            }
        }
        std::mem::swap(&mut th.current, &mut th.next);
        std::mem::swap(&mut th.current_slots, &mut th.next_slots);
        pos = next_pos;
    }
    matched
}

/// Whether every thread is at a step whose remaining slots are the end of
/// the match, with the same slots; if so, `slots` gets them.
fn settled(prog: &Prog, th: &Threads, n: usize, end: usize, slots: &mut [usize]) -> bool {
    let Some(&first) = th.current.first() else {
        return false;
    };
    let mask = prog
        .settled
        .get(usize::from(first))
        .copied()
        .unwrap_or(u64::MAX);
    if mask == u64::MAX {
        return false;
    }
    let Some(first_slots) = th.current_slots.get(..n) else {
        return false;
    };
    for (i, &pc) in th.current.iter().enumerate().skip(1) {
        if prog.settled.get(usize::from(pc)) != Some(&mask)
            || th.current_slots.get(i * n..(i + 1) * n) != Some(first_slots)
        {
            return false;
        }
    }
    slots.copy_from_slice(first_slots);
    for (i, slot) in slots.iter_mut().enumerate() {
        if i < 64 && mask >> i & 1 == 1 {
            *slot = end;
        }
    }
    true
}

/// Adds the threads that `pc` leads to at `pos` without consuming, in
/// order, to `list`; true if one of them matches (the rest are dropped,
/// and `scratch` has the slots of the match).
#[allow(clippy::too_many_arguments)]
fn add(
    g: &Grammar,
    prog: &Prog,
    b: &[u8],
    pos: usize,
    fuel: &mut usize,
    pc: u16,
    scratch: &mut [usize],
    list: (&mut Vec<u16>, &mut Vec<usize>),
    seen: &mut [u32],
    generation: u32,
    stack: &mut Vec<Frame>,
) -> bool {
    let (threads, slots) = list;
    stack.clear();
    stack.push(Frame::Explore(pc));
    while let Some(frame) = stack.pop() {
        let pc = match frame {
            Frame::Restore(slot, value) => {
                if let Some(s) = scratch.get_mut(slot) {
                    *s = value;
                }
                continue;
            }
            Frame::Explore(pc) => pc,
        };
        let Some(mark) = seen.get_mut(usize::from(pc)) else {
            continue;
        };
        if *mark == generation {
            continue;
        }
        *mark = generation;
        match prog.insts.get(usize::from(pc)) {
            Some(Inst::Set(..)) => {
                threads.push(pc);
                slots.extend_from_slice(scratch);
            }
            Some(&Inst::Split(first, second)) => {
                stack.push(Frame::Explore(second));
                stack.push(Frame::Explore(first));
            }
            Some(&Inst::Save(slot, to)) => {
                let slot = usize::from(slot);
                if let Some(s) = scratch.get_mut(slot) {
                    stack.push(Frame::Restore(slot, *s));
                    *s = pos;
                }
                stack.push(Frame::Explore(to));
            }
            Some(&Inst::Look(id, to)) => {
                if look(g, id, b, pos, fuel) {
                    stack.push(Frame::Explore(to));
                }
            }
            // The slots as they are now are the match's.
            Some(Inst::Match) => return true,
            Some(Inst::Fail | Inst::Backref(..) | Inst::SubLook(..) | Inst::Cond(..)) | None => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{Cx, Inst, Prog, Set, TokenSet, bounded, descend, pike};
    use crate::data::Grammar;
    use crate::{Out, Token};

    #[test]
    fn token_sets_hold_what_was_added() {
        let mut set = TokenSet::default();
        assert!(!set.contains(Token::Name));
        set.add(&[Token::Name, Token::Whitespace]);
        assert!(set.contains(Token::Name) && set.contains(Token::Whitespace));
        assert!(!set.contains(Token::NameBuiltin) && !set.contains(Token::Comment));
        set.add(&[]);
        assert!(set.contains(Token::Comment));
    }

    fn set(c: u8) -> Set {
        Set {
            ascii: 1 << c,
            other: Vec::new(),
        }
    }

    /// `(a|ab)(c|bcd)(d*)`, as the generator writes it (sets a, b, c, d).
    fn grammar() -> (Grammar, Prog) {
        let g = Grammar {
            sets: vec![set(b'a'), set(b'b'), set(b'c'), set(b'd')],
            ..Grammar::default()
        };
        let prog = Prog {
            start: 0,
            slots: 8,
            insts: vec![
                Inst::Save(2, 1),
                Inst::Split(2, 3),
                Inst::Set(0, 6),
                Inst::Set(0, 4),
                Inst::Set(1, 6),
                Inst::Fail,
                Inst::Save(3, 7),
                Inst::Save(4, 8),
                Inst::Split(9, 10),
                Inst::Set(2, 13),
                Inst::Set(1, 11),
                Inst::Set(2, 12),
                Inst::Set(3, 13),
                Inst::Save(5, 14),
                Inst::Save(6, 15),
                Inst::Split(16, 17),
                Inst::Set(3, 15),
                Inst::Save(7, 18),
                Inst::Match,
            ],
            settled: vec![u64::MAX; 19],
            ascii: None,
        };
        (g, prog)
    }

    /// `[ax\u{e9}]*b` (or `[ax\u{e9}]*?b`): the loop's characters are taken at
    /// once, for the same steps as one by one: two per character, and the
    /// split, the `b` and the match at the end.
    #[test]
    fn loops_take_the_steps_of_their_characters() {
        let g = Grammar {
            sets: vec![
                Set {
                    ascii: 1 << b'a' | 1 << b'x',
                    other: vec![(0xe9, 0xe9)],
                },
                set(b'b'),
            ],
            ..Grammar::default()
        };
        for ways in [(1, 2), (2, 1)] {
            let prog = Prog {
                start: 0,
                slots: 2,
                insts: vec![
                    Inst::Split(ways.0, ways.1),
                    Inst::Set(0, 0),
                    Inst::Set(1, 3),
                    Inst::Match,
                ],
                settled: vec![u64::MAX; 4],
                ascii: None,
            };
            let find = |text: &str, mut fuel: usize| {
                let b = text.as_bytes();
                let found = descend(&g, &prog, b, 0, 0, &mut [], &mut Vec::new(), &mut fuel);
                (found, fuel)
            };
            for text in [
                "b",
                "ab",
                "axaxb",
                "a\u{e9}xb",
                "\u{e9}\u{e9}ab",
                "aaaaaaaab",
            ] {
                let steps = 2 * (text.chars().count() - 1) + 3;
                assert_eq!(find(text, 100), (Some(text.len()), 100 - steps), "{text}");
                assert_eq!(find(text, steps), (Some(text.len()), 0), "{text}");
                for fuel in 0..steps {
                    assert_eq!(find(text, fuel), (None, 0), "{text} {fuel}");
                }
            }
            for text in ["", "a", "axa", "aac", "a\u{e9}"] {
                assert_eq!(find(text, 100).0, None, "{text}");
            }
        }
    }

    #[test]
    fn both_matchers_find_the_groups_python_finds() {
        const M: usize = usize::MAX;
        let (g, prog) = grammar();
        for (text, end, expected) in [
            ("abcd", 4, [M, M, 0, 1, 1, 4, 4, 4]),
            ("abcdd", 5, [M, M, 0, 1, 1, 4, 4, 5]),
            ("acdd", 4, [M, M, 0, 1, 1, 2, 2, 4]),
            ("abbcd", 5, [M, M, 0, 2, 2, 5, 5, 5]),
        ] {
            for matcher in [bounded, pike] {
                let mut out = Out::default();
                let mut cx = Cx::new(&mut out, text);
                let mut slots = [M; 8];
                assert!(matcher(
                    &g,
                    &prog,
                    text.as_bytes(),
                    0,
                    end,
                    &mut cx,
                    &mut slots
                ));
                assert_eq!(slots, expected, "{text}");
            }
            let mut out = Out::default();
            let mut cx = Cx::new(&mut out, text);
            let mut slots = [M; 8];
            assert!(!bounded(
                &g,
                &prog,
                text.as_bytes(),
                0,
                1,
                &mut cx,
                &mut slots
            ));
            assert_eq!(slots, [M; 8]);
        }
    }
}
