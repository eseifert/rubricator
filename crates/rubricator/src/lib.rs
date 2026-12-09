// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Syntax highlighting with the lexers of Pygments, compiled to Rust.
//!
//! rubricator splits source code into tokens of Pygments' token types, as
//! Pygments' lexers do, so that tools can highlight code exactly as
//! Pygments would and use its style sheets. Its lexers are generated from
//! Pygments' grammars as Rust code: they take time linear in the length of
//! the code and need no regular expression engine at run time.
//!
//! The crate is in early development and has no lexers yet.
