// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lexers generated from Pygments' grammars by `rubricator-gen`, one
//! module per language, each behind the Cargo feature of its name; do
//! not edit. Each has `lex`, which lexes a text from a stack of states
//! (the root state is 0).

use crate::engine::Info;

#[cfg(feature = "python")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod python;
#[cfg(feature = "tex")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod tex;

/// Pygments' `TextLexer`.
static TEXT: Info = Info {
    name: "Text only",
    aliases: &["text"],
    lex: crate::engine::text,
};

#[cfg(feature = "python")]
static PYTHON: Info = Info {
    name: "Python",
    aliases: &["python", "py", "sage", "python3", "py3", "bazel", "starlark", "pyi"],
    lex: python::lex,
};

#[cfg(feature = "tex")]
static TEX: Info = Info {
    name: "TeX",
    aliases: &["tex", "latex"],
    lex: tex::lex,
};

/// The lexers, by grammar.
pub(crate) static LEXERS: &[&Info] = &[
    &TEXT,
    #[cfg(feature = "python")]
    &PYTHON,
    #[cfg(feature = "tex")]
    &TEX,
];

/// The lexer of an alias (in lowercase).
pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {
    match alias {
        "text" => Some(&TEXT),
        #[cfg(feature = "python")]
        "python" | "py" | "sage" | "python3" | "py3" | "bazel" | "starlark" | "pyi" => Some(&PYTHON),
        #[cfg(feature = "tex")]
        "tex" | "latex" => Some(&TEX),
        _ => None,
    }
}
