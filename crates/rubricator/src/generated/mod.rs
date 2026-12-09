// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lexers generated from Pygments' grammars by `rubricator-gen`, one
//! module per language. Each has `lex`, which lexes a text from a stack of
//! states (the root state is 0).

#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod python;
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod tex;
