// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The compression of the data of lexers (see `docs/format.md`): LZ77 into
//! sequences (a run of bytes as they are, then a repeat of bytes before,
//! perhaps at one of the last three distances), whose parts are coded with
//! Huffman codes of their own, written in the data. The library's
//! `codec.rs` reads it.

/// The shortest repeat.
const MIN_MATCH: usize = 4;

/// The longest code, so that one table of `1 << MAX_BITS` entries decodes.
const MAX_BITS: u8 = 11;

/// The number of symbols of each alphabet, in the order of the codes:
/// bytes, lengths of runs of bytes and of repeats (by [`bucket`]),
/// distances (three reused ones, then by [`bucket`]).
const ALPHABETS: [usize; 4] = [256, 100, 100, 103];

/// The distances a repeat may reuse at first.
const RECENT: [usize; 3] = [1, 4, 8];

/// The symbol of a number and its extra bits (their count and value): 0 to
/// 3 as they are, then four symbols per power of two, by the two bits after
/// the highest.
fn bucket(v: usize) -> (usize, u8, u64) {
    if v < 4 {
        return (v, 0, 0);
    }
    let high = usize::BITS - 1 - v.leading_zeros();
    let extra = high - 2;
    (
        4 + (high as usize - 2) * 4 + ((v >> extra) & 3),
        extra as u8,
        (v & ((1 << extra) - 1)) as u64,
    )
}

/// A sequence: bytes as they are (`literal` of them), then a repeat of
/// `length` bytes (none at the end) from `distance` back, which is the one
/// used `reuse` repeats before if it is one of the last three.
struct Sequence {
    literal: usize,
    length: usize,
    distance: usize,
    reuse: Option<usize>,
}

/// Finds repeats: the positions with the same four bytes, chained.
struct Finder<'a> {
    data: &'a [u8],
    head: Vec<usize>,
    prev: Vec<usize>,
}

impl<'a> Finder<'a> {
    const BITS: u32 = 16;
    const CHAIN: usize = 128;

    fn new(data: &'a [u8]) -> Finder<'a> {
        Finder {
            data,
            head: vec![usize::MAX; 1 << Self::BITS],
            prev: vec![usize::MAX; data.len()],
        }
    }

    fn hash(&self, i: usize) -> usize {
        self.data.get(i..i + MIN_MATCH).map_or(0, |b| {
            let word = b.iter().fold(0u32, |w, &c| w << 8 | u32::from(c));
            (word.wrapping_mul(0x9e37_79b1) >> (32 - Self::BITS)) as usize
        })
    }

    fn insert(&mut self, i: usize) {
        if i + MIN_MATCH <= self.data.len() {
            let h = self.hash(i);
            if let (Some(head), Some(prev)) = (self.head.get_mut(h), self.prev.get_mut(i)) {
                *prev = *head;
                *head = i;
            }
        }
    }

    /// The bytes that start at `a` and at `b` have in common.
    fn common(&self, a: usize, b: usize) -> usize {
        let (Some(x), Some(y)) = (self.data.get(a..), self.data.get(b..)) else {
            return 0;
        };
        x.iter().zip(y).take_while(|(p, q)| p == q).count()
    }

    /// The longest repeat at `i` of bytes before it: length and distance.
    fn longest(&self, i: usize) -> (usize, usize) {
        let mut best = (0, 0);
        let mut j = self.head.get(self.hash(i)).copied().unwrap_or(usize::MAX);
        for _ in 0..Self::CHAIN {
            if j == usize::MAX || i + MIN_MATCH > self.data.len() {
                break;
            }
            let len = self.common(j, i);
            if len > best.0 {
                best = (len, i - j);
            }
            j = self.prev.get(j).copied().unwrap_or(usize::MAX);
        }
        best
    }
}

/// The sequences of `data` after `prefix`: at each position a repeat at a
/// distance used before if it is about as long as the longest, else the
/// longest unless the next position has a longer one (lazy matching).
fn sequences(prefix: &[u8], data: &[u8]) -> Vec<Sequence> {
    let start = prefix.len();
    let all = [prefix, data].concat();
    let mut finder = Finder::new(&all);
    for k in 0..start {
        finder.insert(k);
    }
    let mut out = Vec::new();
    let mut recent = RECENT;
    let (mut literal, mut i) = (start, start);
    while i < all.len() {
        let (mut len, mut distance) = finder.longest(i);
        let mut reuse = None;
        for (slot, &d) in recent.iter().enumerate() {
            let l = i.checked_sub(d).map_or(0, |from| finder.common(from, i));
            if l >= MIN_MATCH && l + 1 >= len {
                (len, distance, reuse) = (l, d, Some(slot));
                break;
            }
        }
        if len < MIN_MATCH || (reuse.is_none() && finder.longest(i + 1).0 > len + 1) {
            finder.insert(i);
            i += 1;
            continue;
        }
        out.push(Sequence {
            literal: i - literal,
            length: len,
            distance,
            reuse,
        });
        recent = remember(recent, reuse, distance);
        for k in i..i + len {
            finder.insert(k);
        }
        i += len;
        literal = i;
    }
    out.push(Sequence {
        literal: all.len() - literal,
        length: 0,
        distance: 0,
        reuse: None,
    });
    out
}

/// The last three distances after a repeat at `distance`, which was the
/// one at `reuse` of them if it is one.
fn remember(recent: [usize; 3], reuse: Option<usize>, distance: usize) -> [usize; 3] {
    let [a, b, c] = recent;
    match reuse {
        Some(0) => recent,
        Some(1) => [b, a, c],
        Some(_) => [c, a, b],
        None => [distance, a, b],
    }
}

/// Bits, the lowest first.
#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    buffer: u64,
    count: u32,
}

impl Bits {
    fn put(&mut self, count: u8, value: u64) {
        self.buffer |= value << self.count;
        self.count += u32::from(count);
        while self.count >= 8 {
            self.bytes.push(self.buffer as u8);
            self.buffer >>= 8;
            self.count -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.count > 0 {
            self.bytes.push(self.buffer as u8);
        }
        self.bytes
    }
}

/// A canonical Huffman code: per symbol, the length of its code (0 if it
/// does not occur, at most [`MAX_BITS`]) and the code, its bits reversed
/// (as they are written, the lowest first).
struct Code {
    lengths: Vec<u8>,
    codes: Vec<u64>,
}

impl Code {
    /// The code of the lengths: by length, then by symbol.
    fn new(lengths: Vec<u8>) -> Code {
        let mut codes = vec![0u64; lengths.len()];
        let mut next = 0u64;
        for len in 1..=MAX_BITS {
            for (code, _) in codes.iter_mut().zip(&lengths).filter(|&(_, &l)| l == len) {
                *code = reverse(next, len);
                next += 1;
            }
            next <<= 1;
        }
        Code { lengths, codes }
    }

    fn put(&self, bits: &mut Bits, symbol: usize) {
        if let (Some(&len), Some(&code)) = (self.lengths.get(symbol), self.codes.get(symbol)) {
            bits.put(len, code);
        }
    }

    /// The lengths, four bits each, two to a byte.
    fn write(&self, out: &mut Vec<u8>) {
        for pair in self.lengths.chunks(2) {
            if let [low, rest @ ..] = pair {
                out.push(low | rest.first().copied().unwrap_or(0) << 4);
            }
        }
    }

    /// The symbol of each code of [`MAX_BITS`] bits (read the lowest first)
    /// with its length (none: no code).
    fn table(&self) -> Vec<Option<(usize, u8)>> {
        let mut table = vec![None; 1 << MAX_BITS];
        for (symbol, (&len, &code)) in self.lengths.iter().zip(&self.codes).enumerate() {
            if len > 0 {
                for entry in table.iter_mut().skip(code as usize).step_by(1 << len) {
                    *entry = Some((symbol, len));
                }
            }
        }
        table
    }
}

fn reverse(code: u64, len: u8) -> u64 {
    (0..len).fold(0, |r, k| r << 1 | (code >> k & 1))
}

/// Huffman code lengths of `counts`, at most [`MAX_BITS`]: the counts are
/// halved (keeping those that occur) until the longest code is short enough.
/// A symbol alone gets a code of one bit.
fn lengths(counts: &[usize]) -> Vec<u8> {
    let mut counts = counts.to_vec();
    loop {
        let lengths = huffman(&counts);
        if lengths.iter().all(|&l| l <= MAX_BITS) {
            return lengths;
        }
        for c in counts.iter_mut().filter(|c| **c > 0) {
            *c = c.div_ceil(2);
        }
    }
}

fn huffman(counts: &[usize]) -> Vec<u8> {
    let mut lengths = vec![0u8; counts.len()];
    // Trees: their count and their symbols, the least frequent last (ties
    // by their first symbol, so that the order of merging is fixed).
    let mut trees: Vec<(usize, Vec<usize>)> = counts
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c > 0)
        .map(|(s, &c)| (c, vec![s]))
        .collect();
    if let [(_, only)] = trees.as_slice()
        && let Some(len) = only.first().and_then(|&s| lengths.get_mut(s))
    {
        *len = 1;
        return lengths;
    }
    while trees.len() > 1 {
        trees.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.first().cmp(&a.1.first())));
        let (Some((ca, mut sa)), Some((cb, sb))) = (trees.pop(), trees.pop()) else {
            break;
        };
        for &s in sa.iter().chain(&sb) {
            if let Some(len) = lengths.get_mut(s) {
                *len += 1;
            }
        }
        sa.extend(sb);
        sa.sort_unstable();
        trees.push((ca + cb, sa));
    }
    lengths
}

/// The symbols of a sequence: per alphabet, the symbol and its extra bits.
fn symbols(s: &Sequence) -> [Option<(usize, u8, u64)>; 3] {
    let literal = Some(bucket(s.literal));
    if s.length == 0 {
        return [literal, None, None];
    }
    let distance = if let Some(slot) = s.reuse {
        (slot, 0, 0)
    } else {
        let (symbol, n, extra) = bucket(s.distance);
        (3 + symbol, n, extra)
    };
    [literal, Some(bucket(s.length - MIN_MATCH)), Some(distance)]
}

/// `data` compressed after `prefix` (see the module): its length, the
/// number of sequences, the lengths of the four codes, then the bits of the
/// sequences (per sequence: the run's length, its bytes, the repeat's
/// length and distance).
pub(crate) fn compress(prefix: &[u8], data: &[u8]) -> Vec<u8> {
    let sequences = sequences(prefix, data);
    let mut counts = ALPHABETS.map(|n| vec![0usize; n]);
    let mut rest = data;
    for s in &sequences {
        let (bytes, after) = rest.split_at(s.literal.min(rest.len()));
        let [literals, others @ ..] = &mut counts;
        for &b in bytes {
            if let Some(c) = literals.get_mut(usize::from(b)) {
                *c += 1;
            }
        }
        for (counts, (symbol, _, _)) in others
            .iter_mut()
            .zip(symbols(s))
            .filter_map(|(c, s)| Some((c, s?)))
        {
            if let Some(c) = counts.get_mut(symbol) {
                *c += 1;
            }
        }
        rest = after.get(s.length..).unwrap_or_default();
    }
    let codes = counts.map(|c| Code::new(lengths(&c)));
    let mut out = Vec::new();
    uint(&mut out, data.len() as u64);
    uint(&mut out, sequences.len() as u64);
    for code in &codes {
        code.write(&mut out);
    }
    let [literals, others @ ..] = &codes;
    let mut bits = Bits::default();
    let mut rest = data;
    for s in &sequences {
        let (bytes, after) = rest.split_at(s.literal.min(rest.len()));
        for (i, (code, (symbol, n, extra))) in others
            .iter()
            .zip(symbols(s))
            .filter_map(|(c, s)| Some((c, s?)))
            .enumerate()
        {
            code.put(&mut bits, symbol);
            bits.put(n, extra);
            if i == 0 {
                for &b in bytes {
                    literals.put(&mut bits, usize::from(b));
                }
            }
        }
        rest = after.get(s.length..).unwrap_or_default();
    }
    out.extend(bits.finish());
    out
}

fn uint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn read_uint(data: &[u8], at: &mut usize) -> Option<usize> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let b = *data.get(*at)?;
        *at += 1;
        v |= u64::from(b & 0x7f) << shift;
        if b < 0x80 {
            return usize::try_from(v).ok();
        }
    }
    None
}

/// Bits read the lowest first (none beyond the end).
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn get(&mut self, n: u8) -> Option<u64> {
        (0..n).try_fold(0, |v, k| {
            let b = self.data.get(self.at / 8)? >> (self.at % 8) & 1;
            self.at += 1;
            Some(v | u64::from(b) << k)
        })
    }

    /// The bits there are of the next `n`, beyond the end zeros, not taken.
    fn peek(&self, n: u8) -> u64 {
        (0..u64::from(n)).fold(0, |v, k| {
            let at = self.at + k as usize;
            let b = self.data.get(at / 8).map_or(0, |b| b >> (at % 8) & 1);
            v | u64::from(b) << k
        })
    }

    fn symbol(&mut self, table: &[Option<(usize, u8)>]) -> Option<usize> {
        let (symbol, len) = (*table.get(self.peek(MAX_BITS) as usize)?)?;
        self.get(len)?;
        Some(symbol)
    }

    /// A number of [`bucket`]'s symbol.
    fn number(&mut self, symbol: usize) -> Option<usize> {
        if symbol < 4 {
            return Some(symbol);
        }
        let extra = (symbol - 4) / 4;
        let high = (4 | ((symbol - 4) % 4)) << extra;
        Some(high | usize::try_from(self.get(u8::try_from(extra).ok()?)?).ok()?)
    }
}

/// The data that [`compress`] made after `prefix` (None if it is not such
/// data), for the generator to read what it wrote before.
pub(crate) fn decompress(prefix: &[u8], data: &[u8]) -> Option<Vec<u8>> {
    let mut at = 0;
    let n = read_uint(data, &mut at)?;
    let count = read_uint(data, &mut at)?;
    let mut tables = Vec::new();
    for size in ALPHABETS {
        let packed = data.get(at..at + size.div_ceil(2))?;
        at += size.div_ceil(2);
        let lengths = packed
            .iter()
            .flat_map(|b| [b & 15, b >> 4])
            .take(size)
            .collect();
        tables.push(Code::new(lengths).table());
    }
    let [literals, runs, lengths, distances] = tables.as_slice() else {
        return None;
    };
    let mut bits = Reader {
        data: data.get(at..)?,
        at: 0,
    };
    let mut out = prefix.to_vec();
    let mut recent = RECENT;
    for _ in 0..count {
        let symbol = bits.symbol(runs)?;
        for _ in 0..bits.number(symbol)? {
            out.push(u8::try_from(bits.symbol(literals)?).ok()?);
        }
        if out.len() >= prefix.len() + n {
            break;
        }
        let symbol = bits.symbol(lengths)?;
        let length = MIN_MATCH + bits.number(symbol)?;
        let symbol = bits.symbol(distances)?;
        let (distance, reuse) = match symbol {
            0..3 => (*recent.get(symbol)?, Some(symbol)),
            _ => (bits.number(symbol - 3)?, None),
        };
        recent = remember(recent, reuse, distance);
        let from = out.len().checked_sub(distance)?;
        for k in from..from + length {
            out.push(*out.get(k)?);
        }
    }
    (out.len() == prefix.len() + n).then(|| out.split_off(prefix.len()))
}
