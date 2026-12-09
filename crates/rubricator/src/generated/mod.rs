// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lexers generated from Pygments' grammars by `rubricator-gen`, one
//! module per language, each behind the Cargo feature of its name; do
//! not edit. Each has `lex`, which lexes a text from a stack of states
//! (the root state is 0).

use crate::engine::Info;

#[cfg(feature = "bash")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod bash;
#[cfg(feature = "cmake")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod cmake;
#[cfg(feature = "css")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod css;
#[cfg(feature = "diff")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod diff;
#[cfg(feature = "go")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod go;
#[cfg(feature = "groovy")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod groovy;
#[cfg(feature = "html")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod html;
#[cfg(feature = "ini")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod ini;
#[cfg(feature = "java")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod java;
#[cfg(feature = "javascript")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod javascript;
#[cfg(feature = "jsx")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod jsx;
#[cfg(feature = "kotlin")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod kotlin;
#[cfg(feature = "python")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod python;
#[cfg(feature = "rust")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod rust;
#[cfg(feature = "sql")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod sql;
#[cfg(feature = "tex")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod tex;
#[cfg(feature = "toml")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod toml;
#[cfg(feature = "typescript")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod typescript;
#[cfg(feature = "xml")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod xml;
#[cfg(feature = "zig")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
mod zig;

/// Pygments' `TextLexer`.
static TEXT: Info = Info {
    name: "Text only",
    aliases: &["text"],
    lex: crate::engine::text,
};

#[cfg(feature = "bash")]
static BASH: Info = Info {
    name: "Bash",
    aliases: &["bash", "sh", "ksh", "zsh", "shell", "openrc"],
    lex: bash::lex,
};

#[cfg(feature = "cmake")]
static CMAKE: Info = Info {
    name: "CMake",
    aliases: &["cmake"],
    lex: cmake::lex,
};

#[cfg(feature = "css")]
static CSS: Info = Info {
    name: "CSS",
    aliases: &["css"],
    lex: css::lex,
};

#[cfg(feature = "diff")]
static DIFF: Info = Info {
    name: "Diff",
    aliases: &["diff", "udiff"],
    lex: diff::lex,
};

#[cfg(feature = "go")]
static GO: Info = Info {
    name: "Go",
    aliases: &["go", "golang"],
    lex: go::lex,
};

#[cfg(feature = "groovy")]
static GROOVY: Info = Info {
    name: "Groovy",
    aliases: &["groovy"],
    lex: groovy::lex,
};

#[cfg(feature = "html")]
static HTML: Info = Info {
    name: "HTML",
    aliases: &["html"],
    lex: html::lex,
};

#[cfg(feature = "ini")]
static INI: Info = Info {
    name: "INI",
    aliases: &["ini", "cfg", "dosini"],
    lex: ini::lex,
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

#[cfg(feature = "jsx")]
static JSX: Info = Info {
    name: "JSX",
    aliases: &["jsx", "react"],
    lex: jsx::lex,
};

#[cfg(feature = "kotlin")]
static KOTLIN: Info = Info {
    name: "Kotlin",
    aliases: &["kotlin"],
    lex: kotlin::lex,
};

#[cfg(feature = "python")]
static PYTHON: Info = Info {
    name: "Python",
    aliases: &["python", "py", "sage", "python3", "py3", "bazel", "starlark", "pyi"],
    lex: python::lex,
};

#[cfg(feature = "rust")]
static RUST: Info = Info {
    name: "Rust",
    aliases: &["rust", "rs"],
    lex: rust::lex,
};

#[cfg(feature = "sql")]
static SQL: Info = Info {
    name: "SQL",
    aliases: &["sql"],
    lex: sql::lex,
};

#[cfg(feature = "tex")]
static TEX: Info = Info {
    name: "TeX",
    aliases: &["tex", "latex"],
    lex: tex::lex,
};

#[cfg(feature = "toml")]
static TOML: Info = Info {
    name: "TOML",
    aliases: &["toml"],
    lex: toml::lex,
};

#[cfg(feature = "typescript")]
static TYPESCRIPT: Info = Info {
    name: "TypeScript",
    aliases: &["typescript", "ts"],
    lex: typescript::lex,
};

#[cfg(feature = "xml")]
static XML: Info = Info {
    name: "XML",
    aliases: &["xml"],
    lex: xml::lex,
};

#[cfg(feature = "zig")]
static ZIG: Info = Info {
    name: "Zig",
    aliases: &["zig"],
    lex: zig::lex,
};

/// The lexers, by grammar.
pub(crate) static LEXERS: &[&Info] = &[
    &TEXT,
    #[cfg(feature = "bash")]
    &BASH,
    #[cfg(feature = "cmake")]
    &CMAKE,
    #[cfg(feature = "css")]
    &CSS,
    #[cfg(feature = "diff")]
    &DIFF,
    #[cfg(feature = "go")]
    &GO,
    #[cfg(feature = "groovy")]
    &GROOVY,
    #[cfg(feature = "html")]
    &HTML,
    #[cfg(feature = "ini")]
    &INI,
    #[cfg(feature = "java")]
    &JAVA,
    #[cfg(feature = "javascript")]
    &JAVASCRIPT,
    #[cfg(feature = "jsx")]
    &JSX,
    #[cfg(feature = "kotlin")]
    &KOTLIN,
    #[cfg(feature = "python")]
    &PYTHON,
    #[cfg(feature = "rust")]
    &RUST,
    #[cfg(feature = "sql")]
    &SQL,
    #[cfg(feature = "tex")]
    &TEX,
    #[cfg(feature = "toml")]
    &TOML,
    #[cfg(feature = "typescript")]
    &TYPESCRIPT,
    #[cfg(feature = "xml")]
    &XML,
    #[cfg(feature = "zig")]
    &ZIG,
];

/// The lexer of an alias (in lowercase).
pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {
    match alias {
        "text" => Some(&TEXT),
        #[cfg(feature = "bash")]
        "bash" | "sh" | "ksh" | "zsh" | "shell" | "openrc" => Some(&BASH),
        #[cfg(feature = "cmake")]
        "cmake" => Some(&CMAKE),
        #[cfg(feature = "css")]
        "css" => Some(&CSS),
        #[cfg(feature = "diff")]
        "diff" | "udiff" => Some(&DIFF),
        #[cfg(feature = "go")]
        "go" | "golang" => Some(&GO),
        #[cfg(feature = "groovy")]
        "groovy" => Some(&GROOVY),
        #[cfg(feature = "html")]
        "html" => Some(&HTML),
        #[cfg(feature = "ini")]
        "ini" | "cfg" | "dosini" => Some(&INI),
        #[cfg(feature = "java")]
        "java" => Some(&JAVA),
        #[cfg(feature = "javascript")]
        "javascript" | "js" => Some(&JAVASCRIPT),
        #[cfg(feature = "jsx")]
        "jsx" | "react" => Some(&JSX),
        #[cfg(feature = "kotlin")]
        "kotlin" => Some(&KOTLIN),
        #[cfg(feature = "python")]
        "python" | "py" | "sage" | "python3" | "py3" | "bazel" | "starlark" | "pyi" => Some(&PYTHON),
        #[cfg(feature = "rust")]
        "rust" | "rs" => Some(&RUST),
        #[cfg(feature = "sql")]
        "sql" => Some(&SQL),
        #[cfg(feature = "tex")]
        "tex" | "latex" => Some(&TEX),
        #[cfg(feature = "toml")]
        "toml" => Some(&TOML),
        #[cfg(feature = "typescript")]
        "typescript" | "ts" => Some(&TYPESCRIPT),
        #[cfg(feature = "xml")]
        "xml" => Some(&XML),
        #[cfg(feature = "zig")]
        "zig" => Some(&ZIG),
        _ => None,
    }
}
