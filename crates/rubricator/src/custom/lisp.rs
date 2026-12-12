// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `SchemeLexer.decimal_cb`.

use crate::Token;
use crate::engine::span;

use super::Call;

/// A decimal number: a float if it has a dot (`[+-]inf.0` and `nan.0`
/// too), an integer if not.
pub(crate) fn decimal(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let text = c.t.as_bytes().get(start..end).unwrap_or_default();
    let token = if text.contains(&b'.') {
        Token::NumberFloat
    } else {
        Token::NumberInteger
    };
    c.cx.push(token, c.base + start, c.base + end);
}
