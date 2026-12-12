// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Base lexers: many lexers are near-copies of another (CUDA, Arduino and
//! SWIG of C++, ...), so a lexer's data is compressed after
//! the body of a base lexer's, and repeats refer into it. The near-copies
//! differ in lists of words, which change their automata throughout, so
//! that sharing identical parts would miss most of what they have in common.
//!
//! A base's data is built with the features of the lexers that use it, so
//! that no build carries data it does not use but for near-copies. A base
//! comes with the lexer anyway if the lexer's feature enables the base's
//! (the lexers of its module, those it uses); another may be the base of a
//! near-copy: if what the lexer saves outweighs most of what a build without
//! the base would carry besides, and the base is in the library or the
//! lexer's own data crate (CUDA and Arduino after C++). A base may have a base,
//! up to [`MAX_DEPTH`], so that decoding a lexer decompresses a few bodies at
//! most.

use std::collections::{BTreeMap, BTreeSet};

use crate::model;

/// A lexer with data.
pub(crate) struct Lexer {
    /// The crate that has its data.
    pub(crate) krate: &'static str,
    /// Its feature, and the features that it enables (itself included).
    pub(crate) feature: String,
    pub(crate) enabled: BTreeSet<String>,
    /// The data, not compressed.
    pub(crate) body: Vec<u8>,
}

/// Bytes of a sample of a body: the hashes of the 8 bytes at every position
/// whose hash is a multiple of [`SAMPLE`], sorted.
const SAMPLE: u64 = 8;

/// The candidates for a lexer's base tried by compressing: the most similar
/// of those that come with it, and of the others.
const CANDIDATES: usize = 3;

/// The most bases that a lexer's base may have in turn, and so the most
/// bodies decompressed for a lexer beyond its own (the library's limit).
pub(crate) const MAX_DEPTH: usize = 3;

/// The hashes that sample a body.
fn sketch(body: &[u8]) -> Vec<u64> {
    let mut hashes: Vec<u64> = body
        .windows(8)
        .map(|w| {
            w.iter().fold(0xcbf2_9ce4_8422_2325, |h: u64, &b| {
                (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
            })
        })
        .filter(|h| h % SAMPLE == 0)
        .collect();
    hashes.sort_unstable();
    hashes.dedup();
    hashes
}

/// The number of hashes two sorted lists have in common.
fn common(mine: &[u64], other: &[u64]) -> usize {
    let (mut at_mine, mut at_other, mut both) = (0, 0, 0);
    while let (Some(x), Some(y)) = (mine.get(at_mine), other.get(at_other)) {
        match x.cmp(y) {
            std::cmp::Ordering::Less => at_mine += 1,
            std::cmp::Ordering::Greater => at_other += 1,
            std::cmp::Ordering::Equal => {
                both += 1;
                at_mine += 1;
                at_other += 1;
            }
        }
    }
    both
}

/// The base of each lexer that has one (see above): per lexer, the most
/// similar lexers that may be its base are tried, the gains sorted, and each
/// taken, the largest first, unless the lexer has a base already, or it
/// would make a cycle or a chain of more than [`MAX_DEPTH`] bases. A gain must be
/// worth the decoding (at least 1 KiB and a tenth of the lexer's data).
pub(crate) fn choose(lexers: &BTreeMap<String, Lexer>) -> BTreeMap<String, String> {
    let all: Vec<(&String, &Lexer)> = lexers.iter().collect();
    let sketches: Vec<Vec<u64>> = in_parallel(&all, |(_, l)| sketch(&l.body));
    let alone: Vec<usize> = in_parallel(&all, |(_, l)| model::compress(&[], &l.body).len());
    let size = |i: usize| alone.get(i).copied().unwrap_or(0);
    let lexer = |i: usize| all.get(i).map(|(_, l)| *l);
    // Whether the data of `j` comes with that of `i` anyway.
    let free = |i: usize, j: usize| match (lexer(i), lexer(j)) {
        (Some(l), Some(b)) => l.enabled.contains(&b.feature),
        _ => false,
    };
    // Per lexer, the most similar lexers that may be its base.
    let pairs: Vec<(usize, usize)> = (0..all.len())
        .flat_map(|i| {
            let mine = sketches.get(i).map_or(&[][..], Vec::as_slice);
            let mut scores: Vec<(usize, usize)> = (0..all.len())
                .filter(|&j| j != i)
                .filter_map(|j| {
                    let n = common(mine, sketches.get(j)?);
                    (n > 0 && 4 * n >= mine.len()).then_some((n, j))
                })
                .collect();
            scores.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            let (with, without): (Vec<_>, Vec<_>) =
                scores.into_iter().partition(|&(_, j)| free(i, j));
            let best = |list: Vec<(usize, usize)>| list.into_iter().take(CANDIDATES);
            best(with).chain(best(without)).map(move |(_, j)| (i, j))
        })
        .collect();
    let with: Vec<usize> = in_parallel(&pairs, |&(i, j)| match (all.get(i), all.get(j)) {
        (Some((_, l)), Some((name, b))) => model::compress(&b.body, &l.body).len() + name.len() + 6,
        _ => usize::MAX,
    });
    let mut gains: Vec<(usize, usize, usize)> = pairs
        .iter()
        .zip(&with)
        .filter_map(|(&(i, j), &with)| {
            let gain = size(i).saturating_sub(with);
            (gain >= 1024 && gain * 10 >= size(i)).then_some((gain, i, j))
        })
        .collect();
    gains.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut parent: Vec<Option<usize>> = vec![None; all.len()];
    // Per feature, the data its builds carry for the bases taken so far.
    let mut carried: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
    for &(gain, i, j) in &gains {
        let Some(l) = lexer(i) else { continue };
        let with_feature = carried.entry(&l.feature).or_default();
        // What a build of `i` alone would carry besides: `j` and its bases.
        let (mut cost, mut near, mut k) = (0, true, Some(j));
        let mut chain = Vec::new();
        while let Some(x) = k {
            let Some(b) = lexer(x) else { break };
            if !free(i, x) && !with_feature.contains(&x) {
                cost += size(x);
                near &= b.krate == "rubricator" || b.krate == l.krate;
            }
            chain.push(x);
            k = parent.get(x).copied().flatten();
        }
        if near && 4 * gain >= 3 * cost && link(&mut parent, i, j) {
            with_feature.extend(chain);
        }
    }
    parent
        .iter()
        .zip(&all)
        .filter_map(|(p, (name, _))| Some(((*name).clone(), (*all.get((*p)?)?.0).clone())))
        .collect()
}

/// Makes `j` the base of `i` (and says whether it did) unless `i` has one, or it would make a cycle or
/// a chain of more than [`MAX_DEPTH`] bases.
fn link(parent: &mut [Option<usize>], i: usize, j: usize) -> bool {
    if parent.get(i).copied().flatten().is_none()
        && let Some(above) = chain(parent, j, i)
        && above + below(parent, i) <= MAX_DEPTH
        && let Some(p) = parent.get_mut(i)
    {
        *p = Some(j);
        return true;
    }
    false
}
/// The number of lexers from `j` up its bases, itself included (None if
/// `i` is among them: a cycle).
fn chain(parent: &[Option<usize>], j: usize, i: usize) -> Option<usize> {
    let (mut k, mut n) = (Some(j), 0);
    while let Some(x) = k {
        if x == i {
            return None;
        }
        n += 1;
        k = parent.get(x).copied().flatten();
    }
    Some(n)
}

/// The longest chain of lexers whose bases lead to `i`, below it.
fn below(parent: &[Option<usize>], i: usize) -> usize {
    (0..parent.len())
        .filter_map(|x| {
            let (mut k, mut n) = (Some(x), 0);
            while let Some(y) = k {
                if y == i {
                    return Some(n);
                }
                n += 1;
                k = parent.get(y).copied().flatten();
            }
            None
        })
        .max()
        .unwrap_or(0)
}

/// `f` of each item, on all cores, in order.
fn in_parallel<T: Sync, R: Send + Default + Clone>(
    items: &[T],
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(vec![R::default(); items.len()]);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    let r = f(item);
                    if let Ok(mut results) = results.lock()
                        && let Some(slot) = results.get_mut(i)
                    {
                        *slot = r;
                    }
                }
            });
        }
    });
    results.into_inner().unwrap_or_default()
}
