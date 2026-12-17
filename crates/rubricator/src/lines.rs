// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Lines as Python's `str.splitlines` splits text: after `\n`, `\r`,
//! `\r\n`, `\v`, `\f`, `\x1c` to `\x1e`, `\x85`, `\u2028` and `\u2029`.

/// The bytes that may start a line end: the ASCII ones, and the first
/// bytes of `\x85` (C2 85) and of `\u2028` and `\u2029` (E2 80 A8, A9).
/// A table is faster to look up than comparing each byte with them.
#[allow(
    clippy::indexing_slicing,
    reason = "evaluated when compiled: an index out of bounds fails the build"
)]
const STARTS: [bool; 256] = {
    let mut table = [false; 256];
    let mut c = 0;
    while c < 256 {
        table[c] = matches!(c, 0x0a..=0x0d | 0x1c..=0x1e | 0xc2 | 0xe2);
        c += 1;
    }
    table
};

/// Where the first line of `b` ends (after its line end), if it has one.
fn first_end(b: &[u8]) -> Option<usize> {
    let starts = |c: &u8| STARTS.get(usize::from(*c)).copied().unwrap_or(false);
    let mut at = 0;
    while let Some(i) = b.get(at..).and_then(|rest| rest.iter().position(starts)) {
        let p = at + i;
        let next = |k: usize| b.get(p + k).copied();
        let len = match next(0) {
            Some(b'\r') if next(1) == Some(b'\n') => 2,
            Some(0xc2) if next(1) == Some(0x85) => 2,
            Some(0xe2) if next(1) == Some(0x80) && matches!(next(2), Some(0xa8 | 0xa9)) => 3,
            Some(0xc2 | 0xe2) => {
                // Another character.
                at = p + 1;
                continue;
            }
            _ => 1,
        };
        return Some(p + len);
    }
    None
}

/// `text.splitlines(True)`: the lines with their ends.
pub(crate) fn split(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let end = first_end(rest.as_bytes()).unwrap_or(rest.len());
        let (line, after) = rest.split_at_checked(end)?;
        rest = after;
        Some(line)
    })
}

/// The ends of the lines of `text` (after their line ends), as
/// [`split`] splits it.
pub(crate) fn ends(text: &str) -> impl Iterator<Item = usize> {
    let mut at = 0;
    split(text).map(move |line| {
        at += line.len();
        at
    })
}

/// A line of [`split`] without its line end (as `text.splitlines()` gives
/// it).
pub(crate) fn without_end(line: &str) -> &str {
    if let Some(line) = line.strip_suffix("\r\n") {
        return line;
    }
    match line.char_indices().next_back() {
        Some((i, c)) if is_end(c) => line.get(..i).unwrap_or_default(),
        _ => line,
    }
}

/// Whether `c` ends a line.
pub(crate) fn is_end(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r'
            | '\x0b'
            | '\x0c'
            | '\x1c'
            | '\x1d'
            | '\x1e'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn as_splitlines() {
        // Python's `splitlines(True)`, by byte offsets; `é`, `\u2027` and a
        // no-break space share first bytes with line ends but are none.
        let text = "a\u{85}b\u{2028}c\r\nd\re\x0bf\x0cg\x1ch\u{2029}i\u{e9}\u{2027}j\u{a0}k\nl";
        assert_eq!(
            super::ends(text).collect::<Vec<_>>(),
            [3, 7, 10, 12, 14, 16, 18, 22, 33, 34]
        );
        assert_eq!(super::ends("").count(), 0);
        let lines: Vec<&str> = super::split("a\r\nb\x0cc\u{2028}d").collect();
        assert_eq!(lines, ["a\r\n", "b\x0c", "c\u{2028}", "d"]);
        let bare: Vec<&str> = super::split("a\r\nb\x0cc\u{2028}d\n\r")
            .map(super::without_end)
            .collect();
        assert_eq!(bare, ["a", "b", "c", "d", ""]);
    }
}
