// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lexers generated from Pygments' grammars by `rubricator-gen`, one
//! module per language, each behind the Cargo feature of its name; do
//! not edit. Each has `lex`, which lexes a text from a stack of states
//! (the root state is 0).

use crate::engine::Info;

#[cfg(feature = "go")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod go;
#[cfg(feature = "java")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod java;
#[cfg(feature = "javascript")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod javascript;
#[cfg(feature = "python")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod python;
#[cfg(feature = "tex")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod tex;
#[cfg(feature = "typescript")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod typescript;

/// Pygments' `TextLexer`.
static TEXT: Info = Info {
    name: "Text only",
    aliases: &["text"],
    lex: crate::engine::text,
};

#[cfg(feature = "go")]
static GO: Info = Info {
    name: "Go",
    aliases: &["go", "golang"],
    lex: go::lex,
};

#[cfg(feature = "java")]
static JAVA: Info = Info {
    name: "Java",
    aliases: &["java"],
    lex: java::lex,
};

#[cfg(feature = "javascript")]
static JAVASCRIPT: Info = Info {
    name: "JavaScript",
    aliases: &["javascript", "js"],
    lex: javascript::lex,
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

#[cfg(feature = "typescript")]
static TYPESCRIPT: Info = Info {
    name: "TypeScript",
    aliases: &["typescript", "ts"],
    lex: typescript::lex,
};

/// The lexers, by grammar.
pub(crate) static LEXERS: &[&Info] = &[
    &TEXT,
    #[cfg(feature = "go")]
    &GO,
    #[cfg(feature = "java")]
    &JAVA,
    #[cfg(feature = "javascript")]
    &JAVASCRIPT,
    #[cfg(feature = "python")]
    &PYTHON,
    #[cfg(feature = "tex")]
    &TEX,
    #[cfg(feature = "typescript")]
    &TYPESCRIPT,
];

/// The lexer of an alias (in lowercase).
pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {
    match alias {
        "text" => Some(&TEXT),
        #[cfg(feature = "go")]
        "go" | "golang" => Some(&GO),
        #[cfg(feature = "java")]
        "java" => Some(&JAVA),
        #[cfg(feature = "javascript")]
        "javascript" | "js" => Some(&JAVASCRIPT),
        #[cfg(feature = "python")]
        "python" | "py" | "sage" | "python3" | "py3" | "bazel" | "starlark" | "pyi" => Some(&PYTHON),
        #[cfg(feature = "tex")]
        "tex" | "latex" => Some(&TEX),
        #[cfg(feature = "typescript")]
        "typescript" | "ts" => Some(&TYPESCRIPT),
        _ => None,
    }
}
