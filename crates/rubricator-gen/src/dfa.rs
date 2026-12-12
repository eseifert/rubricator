// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Deterministic automata of the nondeterministic ones, with the match
//! Python's backtracking finds (leftmost-first).
//!
//! A state of the automaton (a *kernel*) is the ordered list of the
//! automaton's steps that the characters so far lead to, the preferred
//! first. Following its epsilon steps in that order gives the steps that
//! consume the next character and, if a rule matches here, the rule; the
//! steps after a match are dropped, as backtracking never gets to them.
//!
//! Atoms are the classes of characters that no set of the automaton tells
//! apart, so that the automaton has a transition per atom, not per
//! character.
//!
//! Epsilon steps may depend on looks (assertions, lookarounds). Most test
//! the character before the position or the one after, which the automaton
//! knows without testing: a kernel records what it needs to know of the
//! character before (the atom that led to it tells), and the next atom
//! tells the character after. A kernel's match therefore depends on the next
//! atom: it is recorded one step late, in the kernel the atom leads to
//! (`delayed`), or at the end of the text (`eoi`). Other looks (lookarounds
//! of more than a character) are tested at the position: a kernel that needs
//! them has a decision tree over them that leads to its *leaves*.

use std::collections::HashMap;

use crate::charset::{Category, CharSet, MAX};
use crate::nfa::{Inst, LookDef, Looks, Nfa};
use crate::parse::{Assert, Node};

/// The most kernels an automaton may have.
pub(crate) const MAX_KERNELS: usize = 20_000;

/// The start of the error of an automaton that would be too large.
pub(crate) const TOO_LARGE: &str = "more than";

/// The classes of characters of an automaton.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Atoms {
    pub(crate) count: usize,
    /// The atom of each ASCII character.
    pub(crate) ascii: Vec<u8>,
    /// From U+0080 on: the first character of a run of characters of the
    /// same atom, and the atom; sorted.
    pub(crate) other: Vec<(u32, u8)>,
}

impl Atoms {
    /// The atoms of the sets, and per set the atoms in it.
    fn new(sets: &[CharSet]) -> Result<(Atoms, Vec<Vec<usize>>), String> {
        let mut bounds = vec![0];
        for set in sets {
            for &(lo, hi) in set.ranges() {
                bounds.push(lo);
                if hi < MAX {
                    bounds.push(hi + 1);
                }
            }
        }
        bounds.push(0x80);
        bounds.sort_unstable();
        bounds.dedup();
        let words = sets.len().div_ceil(64);
        let mut index: HashMap<Vec<u64>, u8> = HashMap::new();
        let mut runs = Vec::with_capacity(bounds.len());
        let mut signatures = Vec::new();
        for &start in &bounds {
            let mut signature = vec![0u64; words];
            for (i, set) in sets.iter().enumerate() {
                if set.contains(start)
                    && let Some(word) = signature.get_mut(i / 64)
                {
                    *word |= 1 << (i % 64);
                }
            }
            let next = index.len();
            let atom = *index.entry(signature.clone()).or_insert_with(|| {
                signatures.push(signature);
                next as u8
            });
            if index.len() > 256 {
                return Err("more than 256 classes of characters".into());
            }
            runs.push((start, atom));
        }
        let atom_of = |c: u32| {
            let i = runs.partition_point(|&(start, _)| start <= c);
            runs.get(i.wrapping_sub(1)).map_or(0, |&(_, atom)| atom)
        };
        let ascii = (0..0x80).map(atom_of).collect();
        let mut other: Vec<(u32, u8)> = Vec::new();
        for &(start, atom) in runs.iter().filter(|&&(start, _)| start >= 0x80) {
            if other.last().is_none_or(|&(_, last)| last != atom) {
                other.push((start, atom));
            }
        }
        let members = (0..sets.len())
            .map(|i| {
                signatures
                    .iter()
                    .enumerate()
                    .filter(|(_, sig)| sig.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1))
                    .map(|(atom, _)| atom)
                    .collect()
            })
            .collect();
        Ok((
            Atoms {
                count: index.len(),
                ascii,
                other,
            },
            members,
        ))
    }
}

/// The decision tree of a kernel.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Tree {
    /// A look tested at the position: the tree if it holds, and if not.
    Look(usize, Box<Tree>, Box<Tree>),
    /// A look tested where the last character started (after a transition
    /// on a character that the look needs to be tested for).
    LookBefore(usize, Box<Tree>, Box<Tree>),
    Leaf(usize),
    /// Goes on with the tree of a kernel (after a test after a transition).
    Kernel(usize),
    /// No next state.
    Dead,
}

/// Where the transitions of deferred tests (see `Tree::LookBefore`) are
/// numbered from: after the kernels, once they are all known.
const DEFERRED: usize = 1 << 40;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Leaf {
    /// The rule that matched before the last character (it ends there).
    pub(crate) delayed: Option<u32>,
    /// The rule that matches here if the text ends here.
    pub(crate) eoi: Option<u32>,
    /// The next kernel per atom.
    pub(crate) next: Vec<Option<usize>>,
}

#[derive(Debug, Clone)]
pub(crate) struct Dfa {
    pub(crate) atoms: Atoms,
    /// The kernel to start in after each atom (index 1 for atom 0, ...),
    /// or at the start of the text (index 0).
    pub(crate) starts: Vec<usize>,
    /// The decision tree of each kernel.
    pub(crate) kernels: Vec<Tree>,
    pub(crate) leaves: Vec<Leaf>,
}

/// Whether there is no character before the position (bit of `prev`).
const NO_PREVIOUS: u64 = 1 << 63;

/// How the automaton learns whether a look holds.
#[derive(Debug, Clone, Copy)]
enum Kind {
    /// The character before is in the feature's set, or there is none
    /// (`none`).
    Prev {
        feature: Option<usize>,
        none: bool,
        negate: bool,
    },
    /// The character after is in the feature's set, or there is none.
    Next {
        feature: Option<usize>,
        eoi: bool,
        negate: bool,
    },
    /// The characters before and after differ in the feature (`\b`).
    Boundary { feature: usize, negate: bool },
    /// Tested at the position; with what must hold of the character after
    /// (`Some(.., true)`) or before for it to hold, if anything: in the
    /// feature's set (or there is none, at the end of the text if `eoi`),
    /// and whether the test is negated.
    Test(Option<(Pre, bool)>),
}

/// What must hold of a character next to the position for a look to hold.
#[derive(Debug, Clone, Copy)]
struct Pre {
    feature: Option<usize>,
    ahead: bool,
    /// Whether it may hold at the end of the text (ahead) or at its start.
    edge: bool,
}

/// What the automaton knows of the character after the position.
#[derive(Debug, Clone, Copy)]
enum Next {
    Unknown,
    End,
    Atom(usize),
}

/// The result of following the epsilon steps of a kernel.
enum Closure {
    /// The look must be tested first.
    Needs(usize),
    /// The character after must be known first.
    NeedsNext,
    /// The rule that matches, and the steps that consume a character.
    Done(Option<u32>, Vec<usize>),
}

/// A kernel: its steps, what it knows of the character before (a mask of
/// features, `NO_PREVIOUS`), and the rule that matched one character ago.
type Kernel = (Vec<usize>, u64, Option<u32>);

struct Builder<'n> {
    nfa: &'n Nfa,
    /// The most kernels.
    limit: usize,
    /// The trees of transitions with deferred tests (`DEFERRED + i`).
    deferred: Vec<Tree>,
    kinds: Vec<Kind>,
    /// Per set of the automaton, its atoms.
    members: Vec<Vec<usize>>,
    /// Per feature, whether each atom is in it.
    features: Vec<Vec<bool>>,
    atoms: usize,
    kernels: Vec<Kernel>,
    kernel_index: HashMap<Kernel, usize>,
    leaves: Vec<Leaf>,
    leaf_index: HashMap<Leaf, usize>,
    seen: Vec<u32>,
    generation: u32,
}

impl Builder<'_> {
    fn kernel(&mut self, kernel: Kernel) -> Result<usize, String> {
        if let Some(&k) = self.kernel_index.get(&kernel) {
            return Ok(k);
        }
        if self.kernels.len() >= self.limit {
            return Err(format!("{TOO_LARGE} {} states", self.limit));
        }
        self.kernels.push(kernel.clone());
        self.kernel_index.insert(kernel, self.kernels.len() - 1);
        Ok(self.kernels.len() - 1)
    }

    /// The bits of the character before that the looks reachable from
    /// `steps` without consuming need.
    fn relevant(&mut self, steps: &[usize]) -> u64 {
        self.generation += 1;
        let mut stack: Vec<usize> = steps.to_vec();
        let mut mask = 0;
        while let Some(s) = stack.pop() {
            let Some(seen) = self.seen.get_mut(s) else {
                continue;
            };
            if *seen == self.generation {
                continue;
            }
            *seen = self.generation;
            match self.nfa.insts.get(s) {
                Some(Inst::Split(targets)) => stack.extend(targets),
                Some(Inst::Save(_, next)) => stack.push(*next),
                Some(Inst::Look(look, next)) => {
                    match self.kinds.get(*look) {
                        Some(&Kind::Prev { feature, none, .. }) => {
                            mask |= feature.map_or(0, |f| 1 << f);
                            if none {
                                mask |= NO_PREVIOUS;
                            }
                        }
                        Some(&Kind::Boundary { feature, .. }) => mask |= 1 << feature,
                        Some(&Kind::Test(Some((pre, _)))) if !pre.ahead => {
                            mask |= pre.feature.map_or(0, |f| 1 << f);
                            if pre.edge {
                                mask |= NO_PREVIOUS;
                            }
                        }
                        _ => {}
                    }
                    stack.push(*next);
                }
                _ => {}
            }
        }
        mask
    }

    /// Whether a look holds, as far as the automaton knows.
    fn look(
        &self,
        look: usize,
        prev: u64,
        next: Next,
        tested: &[(usize, bool)],
    ) -> Result<bool, Closure> {
        let in_next = |feature: Option<usize>, eoi: bool| match next {
            Next::Unknown => Err(Closure::NeedsNext),
            Next::End => Ok(eoi),
            Next::Atom(a) => Ok(feature
                .and_then(|f| self.features.get(f))
                .and_then(|atoms| atoms.get(a))
                .copied()
                .unwrap_or(false)),
        };
        match self.kinds.get(look).copied().unwrap_or(Kind::Test(None)) {
            Kind::Prev {
                feature,
                none,
                negate,
            } => {
                let hit =
                    feature.is_some_and(|f| prev >> f & 1 == 1) || none && prev & NO_PREVIOUS != 0;
                Ok(hit != negate)
            }
            Kind::Next {
                feature,
                eoi,
                negate,
            } => Ok(in_next(feature, eoi)? != negate),
            Kind::Boundary { feature, negate } => {
                let before = prev >> feature & 1 == 1;
                Ok((before != in_next(Some(feature), false)?) != negate)
            }
            Kind::Test(pre) => {
                if let Some((pre, negate)) = pre {
                    if pre.ahead && pre.edge && matches!(next, Next::End) {
                        // At the end of the text (`$` without `re.M`).
                        return Ok(!negate);
                    }
                    let possible = if pre.ahead {
                        in_next(pre.feature, pre.edge)?
                    } else {
                        pre.feature.is_some_and(|f| prev >> f & 1 == 1)
                            || pre.edge && prev & NO_PREVIOUS != 0
                    };
                    if !possible {
                        return Ok(negate);
                    }
                }
                match tested.iter().find(|(l, _)| *l == look) {
                    Some(&(_, holds)) => Ok(holds),
                    None => Err(Closure::Needs(look)),
                }
            }
        }
    }

    /// Follows the epsilon steps from `steps` in order.
    fn closure(
        &mut self,
        steps: &[usize],
        prev: u64,
        next: Next,
        tested: &[(usize, bool)],
    ) -> Closure {
        self.generation += 1;
        let mut stack: Vec<usize> = steps.iter().rev().copied().collect();
        let mut sets = Vec::new();
        while let Some(s) = stack.pop() {
            let Some(seen) = self.seen.get_mut(s) else {
                continue;
            };
            if *seen == self.generation {
                continue;
            }
            *seen = self.generation;
            match self.nfa.insts.get(s) {
                Some(Inst::Set(..)) => sets.push(s),
                Some(Inst::Split(targets)) => stack.extend(targets.iter().rev()),
                Some(Inst::Save(_, to)) => stack.push(*to),
                // Where a step that comes first already went, the look
                // changes nothing (and needs no test).
                Some(Inst::Look(_, to)) if self.seen.get(*to) == Some(&self.generation) => {}
                Some(Inst::Look(look, to)) => match self.look(*look, prev, next, tested) {
                    Ok(true) => stack.push(*to),
                    Ok(false) => {}
                    Err(needs) => return needs,
                },
                Some(Inst::Match(rule)) => return Closure::Done(Some(*rule), sets),
                // The automata of states have no backreferences.
                Some(Inst::Fail | Inst::Backref(..) | Inst::SubLook(..) | Inst::Cond(..))
                | None => {}
            }
        }
        Closure::Done(None, sets)
    }

    fn tree(&mut self, k: usize, tested: &mut Vec<(usize, bool)>) -> Result<Tree, String> {
        let Some((steps, prev, delayed)) = self.kernels.get(k).cloned() else {
            return Err("no kernel".into());
        };
        // The rule and steps per atom, and at the end.
        let mut per_atom = Vec::with_capacity(self.atoms);
        let eoi;
        match self.closure(&steps, prev, Next::Unknown, tested) {
            Closure::Needs(look) => return self.branch(k, look, tested),
            Closure::Done(rule, sets) => {
                per_atom = vec![(rule, sets); self.atoms];
                eoi = rule;
            }
            Closure::NeedsNext => {
                for a in 0..self.atoms {
                    match self.closure(&steps, prev, Next::Atom(a), tested) {
                        // Only after this atom: tested where it starts.
                        Closure::Needs(_) => per_atom.push((None, Vec::new())),
                        Closure::Done(rule, sets) => per_atom.push((rule, sets)),
                        Closure::NeedsNext => return Err("next character unknown".into()),
                    }
                }
                eoi = match self.closure(&steps, prev, Next::End, tested) {
                    Closure::Needs(look) => return self.branch(k, look, tested),
                    Closure::Done(rule, _) => rule,
                    Closure::NeedsNext => return Err("next character unknown".into()),
                };
            }
        }
        let mut next = Vec::with_capacity(self.atoms);
        for (a, (rule, sets)) in per_atom.into_iter().enumerate() {
            if let Closure::Needs(_) = self.closure(&steps, prev, Next::Atom(a), tested) {
                let mut tested_here = tested.clone();
                next.push(match self.deferred(&steps, prev, a, &mut tested_here)? {
                    Tree::Dead => None,
                    Tree::Kernel(k) => Some(k),
                    tree => {
                        self.deferred.push(tree);
                        Some(DEFERRED + self.deferred.len() - 1)
                    }
                });
                continue;
            }
            next.push(self.transition(a, rule, &sets)?);
        }
        let leaf = Leaf { delayed, eoi, next };
        let n = self.leaves.len();
        let i = *self.leaf_index.entry(leaf.clone()).or_insert(n);
        if i == n {
            self.leaves.push(leaf);
        }
        Ok(Tree::Leaf(i))
    }

    /// The tree of the transition on atom `a` from `steps` whose looks need
    /// tests (made where the atom's character starts).
    fn deferred(
        &mut self,
        steps: &[usize],
        prev: u64,
        a: usize,
        tested: &mut Vec<(usize, bool)>,
    ) -> Result<Tree, String> {
        match self.closure(steps, prev, Next::Atom(a), tested) {
            Closure::Needs(look) => {
                tested.push((look, true));
                let yes = self.deferred(steps, prev, a, tested)?;
                if let Some(last) = tested.last_mut() {
                    last.1 = false;
                }
                let no = self.deferred(steps, prev, a, tested)?;
                tested.pop();
                Ok(if yes == no {
                    yes
                } else {
                    Tree::LookBefore(look, Box::new(yes), Box::new(no))
                })
            }
            Closure::Done(rule, sets) => Ok(match self.transition(a, rule, &sets)? {
                Some(k) => Tree::Kernel(k),
                None => Tree::Dead,
            }),
            Closure::NeedsNext => Err("next character unknown".into()),
        }
    }

    /// Sorts the threads of each rule that needs no order among them (they
    /// come together, as the rules are tried in order), so that kernels
    /// that differ only in their order are one.
    fn unorder(&self, targets: &mut [usize]) {
        let rule = |s: usize| self.nfa.rules.get(s).copied().unwrap_or(u32::MAX);
        let mut start = 0;
        while start < targets.len() {
            let r = targets.get(start).map_or(u32::MAX, |&s| rule(s));
            let mut end = start + 1;
            while end < targets.len() && targets.get(end).is_some_and(|&s| rule(s) == r) {
                end += 1;
            }
            if self.nfa.unordered.get(r as usize).copied().unwrap_or(false)
                && let Some(run) = targets.get_mut(start..end)
            {
                run.sort_unstable();
            }
            start = end;
        }
    }

    /// The kernel that atom `a` leads to from the steps `sets` (when `rule`
    /// matches before it), or None.
    fn transition(
        &mut self,
        a: usize,
        rule: Option<u32>,
        sets: &[usize],
    ) -> Result<Option<usize>, String> {
        {
            let mut targets: Vec<usize> = Vec::new();
            for &s in sets {
                if let Some(&Inst::Set(set, target)) = self.nfa.insts.get(s)
                    && self
                        .members
                        .get(set)
                        .is_some_and(|atoms| atoms.contains(&a))
                    && !targets.contains(&target)
                {
                    targets.push(target);
                }
            }
            if targets.is_empty() && rule.is_none() {
                return Ok(None);
            }
            self.unorder(&mut targets);
            let prev = self.prev_of(a) & self.relevant(&targets);
            Ok(Some(self.kernel((targets, prev, rule))?))
        }
    }

    fn branch(
        &mut self,
        k: usize,
        look: usize,
        tested: &mut Vec<(usize, bool)>,
    ) -> Result<Tree, String> {
        tested.push((look, true));
        let yes = self.tree(k, tested)?;
        if let Some(last) = tested.last_mut() {
            last.1 = false;
        }
        let no = self.tree(k, tested)?;
        tested.pop();
        Ok(if yes == no {
            yes
        } else {
            Tree::Look(look, Box::new(yes), Box::new(no))
        })
    }

    /// The features of the characters of an atom.
    fn prev_of(&self, atom: usize) -> u64 {
        self.features
            .iter()
            .enumerate()
            .filter(|(_, atoms)| atoms.get(atom).copied().unwrap_or(false))
            .fold(0, |mask, (f, _)| mask | 1 << f)
    }
}

/// The deterministic automaton of `nfa`, matching at a position.
#[allow(clippy::too_many_lines)]
pub(crate) fn build(nfa: &Nfa, looks: &Looks, limit: usize) -> Result<Dfa, String> {
    // The sets that looks test the characters around the position against.
    let mut features: Vec<CharSet> = Vec::new();
    let feature = |features: &mut Vec<CharSet>, set: CharSet| {
        let i = features.iter().position(|f| *f == set).unwrap_or_else(|| {
            features.push(set);
            features.len() - 1
        });
        Some(i)
    };
    let newline = CharSet::single(u32::from('\n'));
    let kinds: Vec<Kind> = looks
        .defs
        .iter()
        .map(|def| match def {
            LookDef::Assert(Assert::TextStart) => Kind::Prev {
                feature: None,
                none: true,
                negate: false,
            },
            LookDef::Assert(Assert::LineStart) => Kind::Prev {
                feature: feature(&mut features, newline.clone()),
                none: true,
                negate: false,
            },
            LookDef::Assert(Assert::TextEnd) => Kind::Next {
                feature: None,
                eoi: true,
                negate: false,
            },
            LookDef::Assert(Assert::LineEnd) => Kind::Next {
                feature: feature(&mut features, newline.clone()),
                eoi: true,
                negate: false,
            },
            LookDef::Assert(Assert::Boundary { ascii } | Assert::NotBoundary { ascii }) => {
                Kind::Boundary {
                    feature: feature(&mut features, Category::Word.set(*ascii)).unwrap_or(0),
                    negate: matches!(def, LookDef::Assert(Assert::NotBoundary { .. })),
                }
            }
            LookDef::Around {
                node: Node::Set(set),
                ahead,
                negate,
            } => {
                if *ahead {
                    Kind::Next {
                        feature: feature(&mut features, set.clone()),
                        eoi: false,
                        negate: *negate,
                    }
                } else {
                    Kind::Prev {
                        feature: feature(&mut features, set.clone()),
                        none: false,
                        negate: *negate,
                    }
                }
            }
            // The end, or a line end that is the last character.
            LookDef::Assert(Assert::TextEndOrFinalNewline) => Kind::Test(Some((
                Pre {
                    feature: feature(&mut features, newline.clone()),
                    ahead: true,
                    edge: true,
                },
                false,
            ))),
            // A lookaround of more than a character must start (end) with
            // a character it can start (end) with, unless it can match
            // nothing.
            LookDef::Around {
                node,
                ahead,
                negate,
            } => {
                let (set, nullable) = if *ahead {
                    crate::emit::first_of(node)
                } else {
                    crate::emit::last_of(node)
                };
                // (Within the features a kernel can tell apart.)
                let known = features.contains(&set) || features.len() < 48;
                Kind::Test((!nullable && known).then(|| {
                    (
                        Pre {
                            feature: feature(&mut features, set),
                            ahead: *ahead,
                            edge: false,
                        },
                        *negate,
                    )
                }))
            }
        })
        .collect();
    if features.len() >= 63 {
        return Err("too many sets in looks".into());
    }
    let mut sets = nfa.sets.clone();
    sets.extend(features.iter().cloned());
    let (atoms, mut members) = Atoms::new(&sets)?;
    let feature_members = members.split_off(nfa.sets.len());
    let mut builder = Builder {
        nfa,
        limit,
        deferred: Vec::new(),
        kinds,
        members,
        features: feature_members
            .iter()
            .map(|list| (0..atoms.count).map(|a| list.contains(&a)).collect())
            .collect(),
        atoms: atoms.count,
        kernels: Vec::new(),
        kernel_index: HashMap::new(),
        leaves: Vec::new(),
        leaf_index: HashMap::new(),
        seen: vec![0; nfa.insts.len()],
        generation: 0,
    };
    let relevant = builder.relevant(&[nfa.start]);
    let mut starts = vec![builder.kernel((vec![nfa.start], NO_PREVIOUS & relevant, None))?];
    for a in 0..atoms.count {
        let prev = builder.prev_of(a) & relevant;
        starts.push(builder.kernel((vec![nfa.start], prev, None))?);
    }
    let mut trees = Vec::new();
    let mut k = 0;
    while k < builder.kernels.len() {
        trees.push(builder.tree(k, &mut Vec::new())?);
        k += 1;
    }
    // The deferred tests come after the kernels.
    let count = trees.len();
    let mut leaves = builder.leaves;
    for leaf in &mut leaves {
        for n in leaf.next.iter_mut().flatten() {
            if *n >= DEFERRED {
                *n = count + (*n - DEFERRED);
            }
        }
    }
    trees.append(&mut builder.deferred);
    Ok(minimize(&Dfa {
        atoms,
        starts,
        kernels: trees,
        leaves,
    }))
}

/// The automaton with equivalent kernels merged (Moore's algorithm):
/// kernels are equivalent if their trees test the same looks and lead to
/// leaves with the same rules and equivalent next kernels.
fn minimize(dfa: &Dfa) -> Dfa {
    let mut block = vec![0usize; dfa.kernels.len()];
    let mut count = 1;
    loop {
        let mut index: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut next_block = Vec::with_capacity(block.len());
        for (k, tree) in dfa.kernels.iter().enumerate() {
            // A block only splits: the signature starts with the old one.
            let mut signature = vec![block.get(k).copied().unwrap_or(0)];
            signature_of(tree, dfa, &block, &mut signature);
            let n = index.len();
            next_block.push(*index.entry(signature).or_insert(n));
        }
        let new_count = index.len();
        block = next_block;
        if new_count == count {
            break;
        }
        count = new_count;
    }
    // One kernel per block, its first; leaves with the next blocks.
    let mut kernels = Vec::with_capacity(count);
    let mut leaves = Vec::new();
    let mut leaf_index: HashMap<Leaf, usize> = HashMap::new();
    let mut done = vec![false; count];
    for (k, tree) in dfa.kernels.iter().enumerate() {
        let b = block.get(k).copied().unwrap_or(0);
        if done.get(b).copied().unwrap_or(true) {
            continue;
        }
        if let Some(d) = done.get_mut(b) {
            *d = true;
        }
        kernels.push(remap(tree, dfa, &block, &mut leaves, &mut leaf_index));
    }
    Dfa {
        atoms: dfa.atoms.clone(),
        starts: dfa
            .starts
            .iter()
            .map(|&k| block.get(k).copied().unwrap_or(0))
            .collect(),
        kernels,
        leaves,
    }
}

fn signature_of(tree: &Tree, dfa: &Dfa, block: &[usize], out: &mut Vec<usize>) {
    match tree {
        Tree::Look(look, yes, no) | Tree::LookBefore(look, yes, no) => {
            out.extend([if matches!(tree, Tree::Look(..)) { 1 } else { 2 }, *look]);
            signature_of(yes, dfa, block, out);
            signature_of(no, dfa, block, out);
        }
        Tree::Kernel(k) => out.extend([3, block.get(*k).copied().unwrap_or(0)]),
        Tree::Dead => out.push(4),
        Tree::Leaf(leaf) => {
            out.push(0);
            if let Some(leaf) = dfa.leaves.get(*leaf) {
                out.push(leaf.delayed.map_or(0, |r| r as usize + 1));
                out.push(leaf.eoi.map_or(0, |r| r as usize + 1));
                out.extend(
                    leaf.next
                        .iter()
                        .map(|n| n.and_then(|k| block.get(k)).map_or(0, |b| b + 1)),
                );
            }
        }
    }
}

fn remap(
    tree: &Tree,
    dfa: &Dfa,
    block: &[usize],
    leaves: &mut Vec<Leaf>,
    leaf_index: &mut HashMap<Leaf, usize>,
) -> Tree {
    match tree {
        Tree::Look(look, yes, no) => Tree::Look(
            *look,
            Box::new(remap(yes, dfa, block, leaves, leaf_index)),
            Box::new(remap(no, dfa, block, leaves, leaf_index)),
        ),
        Tree::LookBefore(look, yes, no) => Tree::LookBefore(
            *look,
            Box::new(remap(yes, dfa, block, leaves, leaf_index)),
            Box::new(remap(no, dfa, block, leaves, leaf_index)),
        ),
        Tree::Kernel(k) => Tree::Kernel(block.get(*k).copied().unwrap_or(0)),
        Tree::Dead => Tree::Dead,
        Tree::Leaf(leaf) => {
            let leaf = dfa.leaves.get(*leaf).map_or_else(
                || Leaf {
                    delayed: None,
                    eoi: None,
                    next: Vec::new(),
                },
                |leaf| Leaf {
                    delayed: leaf.delayed,
                    eoi: leaf.eoi,
                    next: leaf
                        .next
                        .iter()
                        .map(|n| n.and_then(|k| block.get(k).copied()))
                        .collect(),
                },
            );
            let n = leaves.len();
            let i = *leaf_index.entry(leaf.clone()).or_insert(n);
            if i == n {
                leaves.push(leaf);
            }
            Tree::Leaf(i)
        }
    }
}
