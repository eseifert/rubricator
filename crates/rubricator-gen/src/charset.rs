// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sets of characters (Unicode code points) as sorted, disjoint ranges, and
//! the character classes of Python's `re`.

use std::collections::HashMap;
use std::sync::OnceLock;

#[path = "../../rubricator/src/tables.rs"]
#[allow(dead_code)]
mod lib_tables;

/// The largest code point.
pub(crate) const MAX: u32 = 0x10_ffff;

/// A set of code points: sorted, disjoint, non-adjacent ranges.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct CharSet(Vec<(u32, u32)>);

impl CharSet {
    pub(crate) fn empty() -> CharSet {
        CharSet(Vec::new())
    }

    pub(crate) fn full() -> CharSet {
        CharSet(vec![(0, MAX)])
    }

    pub(crate) fn single(c: u32) -> CharSet {
        CharSet(vec![(c, c)])
    }

    pub(crate) fn range(lo: u32, hi: u32) -> CharSet {
        CharSet(vec![(lo, hi)])
    }

    pub(crate) fn from_ranges(ranges: impl IntoIterator<Item = (u32, u32)>) -> CharSet {
        let mut ranges: Vec<_> = ranges.into_iter().collect();
        ranges.sort_unstable();
        let mut out: Vec<(u32, u32)> = Vec::with_capacity(ranges.len());
        for (lo, hi) in ranges {
            match out.last_mut() {
                Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
                _ => out.push((lo, hi)),
            }
        }
        CharSet(out)
    }

    pub(crate) fn ranges(&self) -> &[(u32, u32)] {
        &self.0
    }

    pub(crate) fn contains(&self, c: u32) -> bool {
        let i = self.0.partition_point(|&(_, hi)| hi < c);
        self.0.get(i).is_some_and(|&(lo, _)| lo <= c)
    }

    pub(crate) fn union(&self, other: &CharSet) -> CharSet {
        CharSet::from_ranges(self.0.iter().chain(&other.0).copied())
    }

    pub(crate) fn negate(&self) -> CharSet {
        let mut out = Vec::new();
        let mut next = 0;
        for &(lo, hi) in &self.0 {
            if lo > next {
                out.push((next, lo - 1));
            }
            next = hi + 1;
        }
        if next <= MAX {
            out.push((next, MAX));
        }
        CharSet(out)
    }

    #[cfg(test)]
    pub(crate) fn intersect(&self, other: &CharSet) -> CharSet {
        self.negate().union(&other.negate()).negate()
    }

    /// The set with every character that Python's `re` matches with one of
    /// its characters when it ignores case (only ASCII ones if `ascii`).
    pub(crate) fn case_insensitive(&self, ascii: bool) -> CharSet {
        let mut extra = Vec::new();
        if ascii {
            for c in u32::from(b'A')..=u32::from(b'Z') {
                if self.contains(c) || self.contains(c + 32) {
                    extra.push((c, c));
                    extra.push((c + 32, c + 32));
                }
            }
        } else {
            for class in crate::tables::CASE_CLASSES {
                if class.iter().any(|&c| self.contains(c)) {
                    extra.extend(class.iter().map(|&c| (c, c)));
                }
            }
        }
        self.union(&CharSet::from_ranges(extra))
    }
}

/// Python's `\d` (Unicode category Nd), `\w` (`str.isalnum()` and `_`),
/// `\s` (`str.isspace()`) and their ASCII forms (the `a` flag).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Category {
    Digit,
    Word,
    Space,
}

impl Category {
    pub(crate) fn set(self, ascii: bool) -> CharSet {
        static CACHE: OnceLock<HashMap<(u8, bool), CharSet>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| {
            let mut map = HashMap::new();
            for cat in [Category::Digit, Category::Word, Category::Space] {
                for ascii in [false, true] {
                    map.insert((cat as u8, ascii), cat.compute(ascii));
                }
            }
            map
        });
        cache.get(&(self as u8, ascii)).cloned().unwrap_or_default()
    }

    fn compute(self, ascii: bool) -> CharSet {
        let ranges = |list: &[(u32, u32)]| CharSet::from_ranges(list.iter().copied());
        match (self, ascii) {
            (Category::Digit, true) => CharSet::range(0x30, 0x39),
            (Category::Digit, false) => ranges(lib_tables::DECIMAL),
            (Category::Word, true) => {
                CharSet::from_ranges([(0x30, 0x39), (0x41, 0x5a), (0x5f, 0x5f), (0x61, 0x7a)])
            }
            (Category::Word, false) => ranges(lib_tables::ALNUM).union(&CharSet::single(0x5f)),
            (Category::Space, true) => CharSet::from_ranges([(0x09, 0x0d), (0x20, 0x20)]),
            (Category::Space, false) => CharSet::from_ranges([
                (0x09, 0x0d),
                (0x1c, 0x20),
                (0x85, 0x85),
                (0xa0, 0xa0),
                (0x1680, 0x1680),
                (0x2000, 0x200a),
                (0x2028, 0x2029),
                (0x202f, 0x202f),
                (0x205f, 0x205f),
                (0x3000, 0x3000),
            ]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations() {
        let a = CharSet::from_ranges([(5, 9), (1, 3), (4, 4), (20, 30)]);
        assert_eq!(a.ranges(), &[(1, 9), (20, 30)]);
        assert_eq!(a.negate().ranges(), &[(0, 0), (10, 19), (31, MAX)]);
        assert_eq!(a.negate().negate(), a);
        let b = CharSet::range(8, 25);
        assert_eq!(a.intersect(&b).ranges(), &[(8, 9), (20, 25)]);
        assert!(a.contains(9) && !a.contains(10));
    }

    #[test]
    fn case() {
        let k = CharSet::single(u32::from('k')).case_insensitive(false);
        assert_eq!(k.ranges(), &[(0x4b, 0x4b), (0x6b, 0x6b), (0x212a, 0x212a)]);
        let k = CharSet::single(u32::from('k')).case_insensitive(true);
        assert_eq!(k.ranges(), &[(0x4b, 0x4b), (0x6b, 0x6b)]);
    }
}
