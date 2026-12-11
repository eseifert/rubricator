// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' token types and the variants of rubricator's `Token`.

use crate::tables::TOKENS;

/// The variant of `rubricator::Token` of a token type of Pygments
/// (`Literal.String.Doc`); Pygments' root type `Token` is plain text.
pub(crate) fn variant(name: &str) -> Result<&'static str, String> {
    if name == "Token" {
        return Ok("Text");
    }
    TOKENS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
        .ok_or_else(|| format!("unknown token type {name}"))
}
