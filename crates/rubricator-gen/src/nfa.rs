// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Nondeterministic automata (Thompson's construction) of the syntax trees.
//!
//! Alternatives keep their order (a `Split` lists its targets from the
//! preferred one), so that following them in order finds the match Python's
//! backtracking finds. Assertions and lookarounds are `Look` steps, which
//! the automata leave to tests of the text at the position.

use std::collections::HashMap;

use crate::charset::CharSet;
use crate::parse::{Assert, Node};

/// The largest automaton the generator builds.
const MAX_INSTS: usize = 200_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Inst {
    /// Consumes a character of the set (an index into `Nfa::sets`).
    Set(usize, usize),
    /// Goes on with each target, the first preferred.
    Split(Vec<usize>),
    /// Records the position in a capture slot.
    Save(u32, usize),
    /// Goes on if the look (an index into `Looks`) holds at the position.
    Look(usize, usize),
    /// Goes on if the program from `.1` (which ends in `Match`) matches here
    /// (does not, if `.0`): a lookahead with a backreference (for the
    /// backtracking matcher only).
    SubLook(bool, usize, usize),
    /// Matches what group `.0` matched (for the backtracking matcher only).
    Backref(u32, bool, usize),
    /// Goes on with `.1` if group `.0` has matched, else with `.2` (for the
    /// backtracking matcher only).
    Cond(u32, usize, usize),
    /// A match of the rule.
    Match(u32),
    Fail,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Nfa {
    pub(crate) insts: Vec<Inst>,
    /// The rule of each step (`u32::MAX` for the split between them).
    pub(crate) rules: Vec<u32>,
    /// Per rule, whether its threads need no order among themselves (a
    /// gate, whose match only tells that the rule may match).
    pub(crate) unordered: Vec<bool>,
    pub(crate) sets: Vec<CharSet>,
    pub(crate) start: usize,
}

/// A test of the text at a position.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum LookDef {
    Assert(Assert),
    /// A lookahead or lookbehind of a pattern.
    Around {
        node: Node,
        ahead: bool,
        negate: bool,
    },
}

/// The looks of a grammar, each once.
#[derive(Debug, Default)]
pub(crate) struct Looks {
    pub(crate) defs: Vec<LookDef>,
    index: HashMap<LookDef, usize>,
}

impl Looks {
    pub(crate) fn intern(&mut self, def: LookDef) -> usize {
        if let Some(&i) = self.index.get(&def) {
            return i;
        }
        self.defs.push(def.clone());
        self.index.insert(def, self.defs.len() - 1);
        self.defs.len() - 1
    }
}

struct Builder<'l> {
    nfa: Nfa,
    set_index: HashMap<CharSet, usize>,
    looks: &'l mut Looks,
    captures: bool,
}

impl Builder<'_> {
    fn push(&mut self, inst: Inst) -> Result<usize, String> {
        if self.nfa.insts.len() >= MAX_INSTS {
            return Err("automaton too large".into());
        }
        self.nfa.insts.push(inst);
        Ok(self.nfa.insts.len() - 1)
    }

    fn set(&mut self, set: &CharSet) -> usize {
        if let Some(&i) = self.set_index.get(set) {
            return i;
        }
        self.nfa.sets.push(set.clone());
        self.set_index.insert(set.clone(), self.nfa.sets.len() - 1);
        self.nfa.sets.len() - 1
    }

    /// The start of `node`, which goes on to `next`.
    fn compile(&mut self, node: &Node, next: usize) -> Result<usize, String> {
        match node {
            Node::Empty => Ok(next),
            Node::Fail => self.push(Inst::Fail),
            Node::Set(set) => {
                let set = self.set(set);
                self.push(Inst::Set(set, next))
            }
            Node::Concat(items) => {
                let mut next = next;
                for item in items.iter().rev() {
                    next = self.compile(item, next)?;
                }
                Ok(next)
            }
            Node::Alt(alternatives) => {
                let mut targets = Vec::with_capacity(alternatives.len());
                for alternative in alternatives {
                    targets.push(self.compile(alternative, next)?);
                }
                self.push(Inst::Split(targets))
            }
            Node::Group(index, inner) => {
                if !self.captures {
                    return self.compile(inner, next);
                }
                let close = self.push(Inst::Save(index * 2 + 1, next))?;
                let start = self.compile(inner, close)?;
                self.push(Inst::Save(index * 2, start))
            }
            Node::Assert(assert) => {
                let look = self.looks.intern(LookDef::Assert(*assert));
                self.push(Inst::Look(look, next))
            }
            Node::Look {
                node,
                ahead,
                negate,
            } if crate::emit::has_backref(node) => {
                if !self.captures || !*ahead {
                    return Err("backreference in a lookbehind or an automaton".into());
                }
                let matched = self.push(Inst::Match(u32::MAX))?;
                let body = self.compile(node, matched)?;
                self.push(Inst::SubLook(*negate, body, next))
            }
            Node::Look {
                node,
                ahead,
                negate,
            } => {
                let look = self.looks.intern(LookDef::Around {
                    node: (**node).clone(),
                    ahead: *ahead,
                    negate: *negate,
                });
                self.push(Inst::Look(look, next))
            }
            Node::Repeat {
                node,
                min,
                max,
                greedy,
            } => self.repeat(node, *min, *max, *greedy, next),
            Node::Backref(group, ignore_case) => {
                if !self.captures {
                    return Err("backreference in an automaton".into());
                }
                self.push(Inst::Backref(*group, *ignore_case, next))
            }
            Node::Cond { group, yes, no } => {
                if !self.captures {
                    return Err("conditional group in an automaton".into());
                }
                let yes = self.compile(yes, next)?;
                let no = self.compile(no, next)?;
                self.push(Inst::Cond(*group, yes, no))
            }
        }
    }

    fn repeat(
        &mut self,
        node: &Node,
        min: u32,
        max: Option<u32>,
        greedy: bool,
        next: usize,
    ) -> Result<usize, String> {
        let order = |body: usize, skip: usize| {
            if greedy {
                vec![body, skip]
            } else {
                vec![skip, body]
            }
        };
        let mut tail = match max {
            None => {
                // A loop: the split goes back to the body.
                let split = self.push(Inst::Split(Vec::new()))?;
                let body = self.compile(node, split)?;
                if let Some(inst) = self.nfa.insts.get_mut(split) {
                    *inst = Inst::Split(order(body, next));
                }
                split
            }
            Some(max) => {
                if max < min {
                    return Err("min repeat greater than max repeat".into());
                }
                let mut tail = next;
                for _ in min..max {
                    let body = self.compile(node, tail)?;
                    tail = self.push(Inst::Split(order(body, next)))?;
                }
                tail
            }
        };
        for _ in 0..min {
            tail = self.compile(node, tail)?;
        }
        Ok(tail)
    }
}

/// An automaton that tries `patterns` in order at a position and matches
/// with the first that matches (`Match(i)` for the i-th), recording the
/// groups if `captures` (group i in slots 2i and 2i + 1).
pub(crate) fn build(patterns: &[&Node], looks: &mut Looks, captures: bool) -> Result<Nfa, String> {
    let mut builder = Builder {
        nfa: Nfa::default(),
        set_index: HashMap::new(),
        looks,
        captures,
    };
    let mut starts = Vec::with_capacity(patterns.len());
    for (i, node) in patterns.iter().enumerate() {
        let index = u32::try_from(i).map_err(|_| "too many rules")?;
        let matched = builder.push(Inst::Match(index))?;
        starts.push(builder.compile(node, matched)?);
        let n = builder.nfa.insts.len();
        builder.nfa.rules.resize(n, index);
    }
    builder.nfa.start = match starts.as_slice() {
        [start] => *start,
        _ => builder.push(Inst::Split(starts))?,
    };
    let n = builder.nfa.insts.len();
    builder.nfa.rules.resize(n, u32::MAX);
    builder.nfa.unordered = vec![false; patterns.len()];
    Ok(builder.nfa)
}

/// The number of characters every match of `node` has, if it is fixed (as
/// Python requires of lookbehinds).
pub(crate) fn fixed_width(node: &Node) -> Option<u32> {
    match node {
        Node::Empty | Node::Assert(_) | Node::Look { .. } => Some(0),
        Node::Fail | Node::Backref(..) => None,
        Node::Cond { yes, no, .. } => fixed_width(yes).filter(|&w| fixed_width(no) == Some(w)),
        Node::Set(_) => Some(1),
        Node::Group(_, inner) => fixed_width(inner),
        Node::Concat(items) => items
            .iter()
            .try_fold(0u32, |sum, item| sum.checked_add(fixed_width(item)?)),
        Node::Alt(alternatives) => {
            let mut widths = alternatives.iter().map(fixed_width);
            let first = widths.next()??;
            widths.all(|w| w == Some(first)).then_some(first)
        }
        Node::Repeat { node, min, max, .. } => {
            let width = fixed_width(node)?;
            (width == 0 || Some(*min) == *max).then(|| width.saturating_mul(*min))
        }
    }
}
