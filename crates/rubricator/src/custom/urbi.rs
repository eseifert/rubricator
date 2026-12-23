// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `UrbiscriptLexer`: binary blobs in strings
//! (`\B(SIZE)(DATA)`), whose data is as many bytes as their size says.

use super::Call;
use crate::Token;
use crate::engine::span;

/// `blob_callback`: the string before the blob (group 1), and the blob
/// (from group 2 on) as an escape if a `)` follows its data, else its start
/// as part of the string, also where the data would go past the end of the
/// text.
pub(crate) fn blob(c: &mut Call<'_, '_>) {
    let (Some((before, blob)), Some((_, end)), Some((a, e))) =
        (span(c.s, 1), span(c.s, 0), span(c.s, 3))
    else {
        return;
    };
    c.cx.push(Token::String, c.base + before, c.base + blob);
    *c.pos = blob;
    // Python indexes the text by characters.
    let size: Option<usize> =
        c.t.get(a..e)
            .filter(|digits| !too_many_digits(c, digits))
            .and_then(|digits| digits.parse().ok());
    // The walk to the end of the data takes from the budget of steps, so
    // that many blobs stay linear.
    let rest = c.t.get(end..).unwrap_or_default();
    let data_end = size.and_then(|size| {
        let mut chars = rest.char_indices();
        let found = chars.nth(size);
        c.cx.fuel = c.cx.fuel.saturating_sub(size.min(rest.len()));
        match found {
            Some((i, ')')) => Some(end + i),
            _ => None,
        }
    });
    if let Some(close) = data_end {
        c.cx.push(Token::StringEscape, c.base + blob, c.base + close + 1);
        *c.pos = close + 1;
    } else {
        c.cx.push(Token::String, c.base + blob, c.base + end);
        *c.pos = end;
    }
}

/// Whether a size has more digits than the number of characters of the text,
/// so that Pygments does not read it (it could not fit). That matters only
/// for sizes with zeros at the start: others with as many digits do go past
/// the end.
fn too_many_digits(c: &mut Call<'_, '_>, digits: &str) -> bool {
    if digits.len() < 2 || !digits.starts_with('0') {
        return false;
    }
    // The least number with as many digits: the text must be as long.
    let least = u32::try_from(digits.len() - 1)
        .ok()
        .and_then(|zeros| 10_usize.checked_pow(zeros))
        .filter(|&least| least <= c.t.len());
    let Some(least) = least else {
        return true;
    };
    // Counting takes from the budget too.
    c.cx.fuel = c.cx.fuel.saturating_sub(least);
    c.t.chars().nth(least - 1).is_none()
}

/// The callback of this function's name (after `urbi::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "blob" => Some(f(blob)),
        _ => None,
    }
}
