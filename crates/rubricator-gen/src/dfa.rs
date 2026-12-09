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
//! Where an epsilon step depends on a look (an assertion, a lookaround),
//! the kernel has a decision tree: the looks it needs, tested at the
//! position, lead to its *leaves*, each of which has the rule that matches
//! (if one does) and, per class of characters (*atom*), the next kernel.
//!
//! Atoms are the classes of characters that no set of the automaton tells
//! apart, so that the automaton has a transition per atom, not per
//! character.

use std::collections::HashMap;

use crate::charset::{CharSet, MAX};
use crate::nfa::{Inst, Nfa};

/// The most kernels an automaton may have.
const MAX_KERNELS: usize = 50_000;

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
    /// A look: the tree if it holds, and if not.
    Look(usize, Box<Tree>, Box<Tree>),
    Leaf(usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Leaf {
    /// The rule that matches here.
    pub(crate) matched: Option<u32>,
    /// The next kernel per atom.
    pub(crate) next: Vec<Option<usize>>,
}

#[derive(Debug, Clone)]
pub(crate) struct Dfa {
    pub(crate) atoms: Atoms,
    /// The decision tree of each kernel; the first is the start.
    pub(crate) kernels: Vec<Tree>,
    pub(crate) leaves: Vec<Leaf>,
}

/// The result of following the epsilon steps of a kernel.
enum Closure {
    /// The look must be known first.
    Needs(usize),
    /// The rule that matches, and the steps that consume a character.
    Done(Option<u32>, Vec<usize>),
}

struct Builder<'n> {
    nfa: &'n Nfa,
    members: Vec<Vec<usize>>,
    /// The number of atoms.
    atoms: usize,
    kernels: Vec<Vec<usize>>,
    kernel_index: HashMap<Vec<usize>, usize>,
    leaves: Vec<Leaf>,
    leaf_index: HashMap<(Option<u32>, Vec<usize>), usize>,
    seen: Vec<u32>,
    generation: u32,
}

impl Builder<'_> {
    fn kernel(&mut self, steps: Vec<usize>) -> Result<usize, String> {
        if let Some(&k) = self.kernel_index.get(&steps) {
            return Ok(k);
        }
        if self.kernels.len() >= MAX_KERNELS {
            return Err(format!("more than {MAX_KERNELS} states"));
        }
        self.kernels.push(steps.clone());
        self.kernel_index.insert(steps, self.kernels.len() - 1);
        Ok(self.kernels.len() - 1)
    }

    /// Follows the epsilon steps from `kernel` in order, with the looks of
    /// `known` (the others unknown).
    fn closure(&mut self, kernel: &[usize], known: &[(usize, bool)]) -> Closure {
        self.generation += 1;
        let mut stack: Vec<usize> = kernel.iter().rev().copied().collect();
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
                Some(Inst::Save(_, next)) => stack.push(*next),
                Some(Inst::Look(look, next)) => match known.iter().find(|(l, _)| l == look) {
                    Some((_, true)) => stack.push(*next),
                    Some((_, false)) => {}
                    None => return Closure::Needs(*look),
                },
                Some(Inst::Match(rule)) => return Closure::Done(Some(*rule), sets),
                Some(Inst::Fail) | None => {}
            }
        }
        Closure::Done(None, sets)
    }

    fn tree(&mut self, kernel: &[usize], known: &mut Vec<(usize, bool)>) -> Result<Tree, String> {
        match self.closure(kernel, known) {
            Closure::Needs(look) => {
                known.push((look, true));
                let yes = self.tree(kernel, known)?;
                if let Some(last) = known.last_mut() {
                    last.1 = false;
                }
                let no = self.tree(kernel, known)?;
                known.pop();
                Ok(if yes == no {
                    yes
                } else {
                    Tree::Look(look, Box::new(yes), Box::new(no))
                })
            }
            Closure::Done(matched, sets) => Ok(Tree::Leaf(self.leaf(matched, sets)?)),
        }
    }

    fn leaf(&mut self, matched: Option<u32>, sets: Vec<usize>) -> Result<usize, String> {
        let key = (matched, sets);
        if let Some(&leaf) = self.leaf_index.get(&key) {
            return Ok(leaf);
        }
        let (matched, sets) = key.clone();
        let count = self.atoms;
        let mut next: Vec<Vec<usize>> = vec![Vec::new(); count];
        for &s in &sets {
            if let Some(&Inst::Set(set, target)) = self.nfa.insts.get(s) {
                for &atom in self.members.get(set).into_iter().flatten() {
                    if let Some(list) = next.get_mut(atom)
                        && !list.contains(&target)
                    {
                        list.push(target);
                    }
                }
            }
        }
        let mut targets = Vec::with_capacity(count);
        for steps in next {
            targets.push(if steps.is_empty() {
                None
            } else {
                Some(self.kernel(steps)?)
            });
        }
        self.leaves.push(Leaf {
            matched,
            next: targets,
        });
        self.leaf_index.insert(key, self.leaves.len() - 1);
        Ok(self.leaves.len() - 1)
    }
}

/// The deterministic automaton of `nfa`, matching at a position.
pub(crate) fn build(nfa: &Nfa) -> Result<Dfa, String> {
    let (atoms, members) = Atoms::new(&nfa.sets)?;
    let mut builder = Builder {
        nfa,
        members,
        atoms: atoms.count,
        kernels: Vec::new(),
        kernel_index: HashMap::new(),
        leaves: Vec::new(),
        leaf_index: HashMap::new(),
        seen: vec![0; nfa.insts.len()],
        generation: 0,
    };
    builder.kernel(vec![nfa.start])?;
    let mut trees = Vec::new();
    let mut i = 0;
    while let Some(kernel) = builder.kernels.get(i).cloned() {
        trees.push(builder.tree(&kernel, &mut Vec::new())?);
        i += 1;
    }
    Ok(minimize(&Dfa {
        atoms,
        kernels: trees,
        leaves: builder.leaves,
    }))
}

/// The automaton with equivalent kernels merged (Moore's algorithm):
/// kernels are equivalent if their trees test the same looks and lead to
/// leaves with the same rule and equivalent next kernels.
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
        kernels,
        leaves,
    }
}

fn signature_of(tree: &Tree, dfa: &Dfa, block: &[usize], out: &mut Vec<usize>) {
    match tree {
        Tree::Look(look, yes, no) => {
            out.extend([1, *look]);
            signature_of(yes, dfa, block, out);
            signature_of(no, dfa, block, out);
        }
        Tree::Leaf(leaf) => {
            out.push(0);
            if let Some(leaf) = dfa.leaves.get(*leaf) {
                out.push(leaf.matched.map_or(0, |r| r as usize + 1));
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
        Tree::Leaf(leaf) => {
            let leaf = dfa.leaves.get(*leaf).map_or_else(
                || Leaf {
                    matched: None,
                    next: Vec::new(),
                },
                |leaf| Leaf {
                    matched: leaf.matched,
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
