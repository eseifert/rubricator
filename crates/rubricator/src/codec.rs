// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Decompression of the data of lexers (see `docs/format.md` and the
//! generator's `codec.rs`, which writes it): sequences of a run of bytes as
//! they are and a repeat of bytes before (perhaps at one of the last three
//! distances), their parts coded with canonical Huffman codes of at most
//! [`MAX_BITS`] bits, whose lengths come first.

use crate::data::Invalid;

type Result<T> = std::result::Result<T, Invalid>;

/// The shortest repeat.
const MIN_MATCH: usize = 4;

/// The longest code: one table of `1 << MAX_BITS` entries decodes a symbol.
const MAX_BITS: u32 = 11;

/// The number of symbols of the alphabets: bytes, lengths of runs of bytes
/// and of repeats, distances.
const ALPHABETS: [usize; 4] = [256, 100, 100, 103];

/// The distances a repeat may reuse at first.
const RECENT: [usize; 3] = [1, 4, 8];

/// A decoding table: per [`MAX_BITS`] bits (the first the lowest), the
/// symbol they start with and the length of its code (`symbol << 4 |
/// length`; 0 if no code starts so).
type Table = [u16; 1 << MAX_BITS];

/// The table of a code given by the lengths of its symbols' codes, four
/// bits each, two to a byte (0: no code). Rejects lengths beyond
/// [`MAX_BITS`] and more codes than the bits allow.
fn table(packed: &[u8], symbols: usize) -> Result<Box<Table>> {
    let lengths = packed.iter().flat_map(|&b| [b & 15, b >> 4]).take(symbols);
    let mut count = [0u32; MAX_BITS as usize + 1];
    for len in lengths.clone() {
        *count
            .get_mut(usize::from(len))
            .ok_or(Invalid("code too long"))? += 1;
    }
    // The first code of each length; the codes of a length follow in the
    // order of their symbols (canonical).
    count[0] = 0;
    let mut next = [0u32; MAX_BITS as usize + 1];
    let mut code = 0;
    for len in 1..=MAX_BITS as usize {
        code = (code + count.get(len - 1).copied().unwrap_or(0)) << 1;
        if let Some(n) = next.get_mut(len) {
            *n = code;
        }
    }
    let mut table = Box::new([0u16; 1 << MAX_BITS]);
    for (symbol, len) in lengths.enumerate().filter(|&(_, len)| len > 0) {
        let len = u32::from(len);
        let slot = next.get_mut(len as usize).ok_or(Invalid("code too long"))?;
        let code = *slot;
        *slot += 1;
        if code >= 1 << len {
            return Err(Invalid("too many codes"));
        }
        let reversed = code.reverse_bits() >> (32 - len);
        let entry = (symbol as u16) << 4 | len as u16;
        for i in (reversed as usize..1 << MAX_BITS).step_by(1 << len) {
            if let Some(e) = table.get_mut(i) {
                *e = entry;
            }
        }
    }
    Ok(table)
}

/// Bits, read the lowest first; beyond the end of the data they are zeros,
/// which [`Bits::check`] tells apart.
struct Bits<'a> {
    data: &'a [u8],
    /// The next byte not in `buffer`.
    at: usize,
    buffer: u64,
    count: u32,
}

// Inlined: decompressing takes a fifth less time so (C++'s data).
#[allow(clippy::inline_always)]
impl Bits<'_> {
    /// At least 56 bits in the buffer (zeros beyond the end).
    #[inline(always)]
    fn refill(&mut self) {
        if self.count >= 56 {
            return;
        }
        if let Some(word) = self.data.get(self.at..self.at + 8) {
            let word = u64::from_le_bytes(word.try_into().unwrap_or_default());
            self.buffer |= word << self.count;
            let bytes = (63 - self.count) / 8;
            self.at += bytes as usize;
            self.count += bytes * 8;
        } else {
            while self.count <= 56 {
                let byte = self.data.get(self.at).copied().unwrap_or(0);
                self.buffer |= u64::from(byte) << self.count;
                self.at += 1;
                self.count += 8;
            }
        }
    }

    /// The next `n` bits (at most 32).
    #[inline(always)]
    fn take(&mut self, n: u32) -> u64 {
        self.refill();
        let v = self.buffer & ((1 << n) - 1);
        self.buffer >>= n;
        self.count -= n;
        v
    }

    /// The next symbol of a code.
    #[inline(always)]
    fn symbol(&mut self, table: &Table) -> Result<usize> {
        self.refill();
        self.decode(table)
    }

    /// The next symbol of a code, of the bits in the buffer (at least
    /// [`MAX_BITS`] of them).
    #[inline(always)]
    fn decode(&mut self, table: &Table) -> Result<usize> {
        let index = (self.buffer & ((1 << MAX_BITS) - 1)) as usize;
        let entry = table.get(index).copied().unwrap_or(0);
        let len = u32::from(entry & 15);
        if len == 0 {
            return Err(Invalid("no such code"));
        }
        self.buffer >>= len;
        self.count -= len;
        Ok(usize::from(entry >> 4))
    }

    /// A number given by a symbol and its extra bits: 0 to 3 as they are,
    /// then four symbols per power of two, by the two bits after the highest.
    #[inline(always)]
    fn number(&mut self, symbol: usize) -> usize {
        if symbol < 4 {
            return symbol;
        }
        let extra = (symbol - 4) / 4;
        ((4 | ((symbol - 4) % 4)) << extra) | self.take(extra as u32) as usize
    }

    /// Whether the bits read were in the data, and the data ends with them.
    fn check(&self) -> Result<()> {
        let read = self.at * 8 - self.count as usize;
        if read > self.data.len() * 8 || read.div_ceil(8) != self.data.len() {
            return Err(Invalid("data ends elsewhere"));
        }
        Ok(())
    }
}

/// Appends the data that `compressed` stands for to `out`: its length (at
/// most `max`), the number of sequences, the lengths of the four codes, then
/// the sequences, whose repeats may reach back into `out` as far as
/// `window` (the body of the base lexer, as if it came first).
pub(crate) fn decompress(
    compressed: &[u8],
    out: &mut Vec<u8>,
    window: usize,
    max: usize,
) -> Result<()> {
    let mut at = 0;
    let mut uint = || -> Result<usize> {
        let mut v: u64 = 0;
        for shift in (0..64).step_by(7) {
            let b = *compressed.get(at).ok_or(Invalid("data ends early"))?;
            at += 1;
            v |= u64::from(b & 0x7f) << shift;
            if b < 0x80 {
                return usize::try_from(v).map_err(|_| Invalid("number too large"));
            }
        }
        Err(Invalid("number too long"))
    };
    let size = uint()?;
    let count = uint()?;
    // Repeats make at most a few thousand bytes of a byte of the data or
    // of the base's body.
    let base = out.len().saturating_sub(window);
    if size > max || size > (compressed.len() + base).saturating_mul(4096) {
        return Err(Invalid("data too large"));
    }
    let mut tables = Vec::with_capacity(ALPHABETS.len());
    for symbols in ALPHABETS {
        let packed = compressed
            .get(at..at + symbols.div_ceil(2))
            .ok_or(Invalid("data ends early"))?;
        at += symbols.div_ceil(2);
        tables.push(table(packed, symbols)?);
    }
    let [literals, runs, lengths, distances] = tables.as_slice() else {
        return Err(Invalid("codes missing"));
    };
    let mut bits = Bits {
        data: compressed.get(at..).unwrap_or_default(),
        at: 0,
        buffer: 0,
        count: 0,
    };
    out.reserve_exact(size);
    let end = out.len() + size;
    let mut recent = RECENT;
    for _ in 0..count {
        let symbol = bits.symbol(runs)?;
        let literal = bits.number(symbol);
        if literal > end - out.len() {
            return Err(Invalid("run beyond the data"));
        }
        // Five codes at most fill the 56 bits of a refill.
        let mut left = literal;
        while left > 0 {
            bits.refill();
            for _ in 0..left.min(5) {
                // Bytes have symbols below 256.
                out.push(bits.decode(literals)? as u8);
            }
            left -= left.min(5);
        }
        if out.len() == end {
            break;
        }
        let symbol = bits.symbol(lengths)?;
        let len = MIN_MATCH + bits.number(symbol);
        let symbol = bits.symbol(distances)?;
        let [last, second, third] = recent;
        let distance;
        (distance, recent) = match symbol {
            0 => (last, recent),
            1 => (second, [second, last, third]),
            2 => (third, [third, last, second]),
            _ => {
                let distance = bits.number(symbol - 3);
                (distance, [distance, last, second])
            }
        };
        if len > end - out.len() {
            return Err(Invalid("repeat beyond the data"));
        }
        let from = out
            .len()
            .checked_sub(distance)
            .filter(|&from| distance > 0 && from >= window)
            .ok_or(Invalid("repeat before the start"))?;
        // A repeat may overlap what it makes: copied in pieces of what is
        // there already, each up to the end.
        let mut copied = 0;
        while copied < len {
            let at = from + copied;
            let n = (len - copied).min(out.len() - at);
            out.extend_from_within(at..at + n);
            copied += n;
        }
    }
    if out.len() != end {
        return Err(Invalid("data ends early"));
    }
    bits.check()
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::{decompress, table};

    #[test]
    fn codes_are_checked() {
        // Two codes of one bit, and one of two bits besides: too many.
        assert!(table(&[0x11], 2).is_ok());
        assert!(table(&[0x11, 0x02], 3).is_err());
        // Longer than 11 bits.
        assert!(table(&[0x0c], 1).is_err());
        // One code: half the table has none, which decoding rejects.
        let one = table(&[0x01], 1).unwrap();
        assert_eq!(one.iter().filter(|&&e| e == 0).count(), 1024);
    }

    #[test]
    fn data_must_end_where_its_bits_do() {
        let (_, data) = crate::generated::DATA
            .iter()
            .find(|(_, data)| data.bytes()[5] == 0)
            .unwrap();
        // The compressed body follows the header without a base.
        let body = &data.bytes()[6..];
        let mut out = Vec::new();
        assert!(decompress(body, &mut out, 0, 1 << 24).is_ok());
        let mut longer = body.to_vec();
        longer.push(0);
        assert!(decompress(&longer, &mut Vec::new(), 0, 1 << 24).is_err());
        assert!(decompress(&body[..body.len() - 1], &mut Vec::new(), 0, 1 << 24).is_err());
        // Its length beyond the most allowed.
        assert!(decompress(body, &mut Vec::new(), 0, out.len() - 1).is_err());
    }
}
