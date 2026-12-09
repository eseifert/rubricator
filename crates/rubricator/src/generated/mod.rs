// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lexers generated from Pygments' grammars by `rubricator-gen`, one
//! module per language, each behind the Cargo feature of its name; do
//! not edit. Each has `lex`, which lexes a text from a stack of states
//! (the root state is 0).

use crate::engine::Info;

#[cfg(feature = "basemake")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod basemake;
#[cfg(feature = "bash")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod bash;
#[cfg(feature = "c")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod c;
#[cfg(feature = "cmake")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod cmake;
#[cfg(feature = "console")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod console;
#[cfg(feature = "cpp")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod cpp;
#[cfg(feature = "csharp")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod csharp;
#[cfg(feature = "css")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod css;
#[cfg(feature = "css+django")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod css_django;
#[cfg(feature = "diff")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod diff;
#[cfg(feature = "django")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod django;
#[cfg(feature = "docker")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod docker;
#[cfg(feature = "go")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod go;
#[cfg(feature = "groovy")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod groovy;
#[cfg(feature = "handlebars")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod handlebars;
#[cfg(feature = "html")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod html;
#[cfg(feature = "html+django")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod html_django;
#[cfg(feature = "html+handlebars")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod html_handlebars;
#[cfg(feature = "ini")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod ini;
#[cfg(feature = "java")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod java;
#[cfg(feature = "javascript")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod javascript;
#[cfg(feature = "javascript+django")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod javascript_django;
#[cfg(feature = "jsx")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod jsx;
#[cfg(feature = "kotlin")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod kotlin;
#[cfg(feature = "lua")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod lua;
#[cfg(feature = "make")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod make;
#[cfg(feature = "markdown")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod markdown;
#[cfg(feature = "php")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod php;
#[cfg(feature = "pot")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod pot;
#[cfg(feature = "pycon")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod pycon_base;
#[cfg(feature = "pytb")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod pytb;
#[cfg(feature = "python")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod python;
#[cfg(feature = "restructuredtext")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod restructuredtext;
#[cfg(feature = "ruby")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod ruby;
#[cfg(feature = "rust")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod rust;
#[cfg(feature = "sql")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod sql;
#[cfg(feature = "sql+jinja")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod sql_jinja;
#[cfg(feature = "swift")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod swift;
#[cfg(feature = "tex")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod tex;
#[cfg(feature = "toml")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod toml;
#[cfg(feature = "typescript")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod typescript;
#[cfg(feature = "xml")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod xml;
#[cfg(feature = "xml+django")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod xml_django;
#[cfg(feature = "yaml")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod yaml;
#[cfg(feature = "yaml+jinja")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod yaml_jinja;
#[cfg(feature = "zig")]
#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub(crate) mod zig;

/// Pygments' `TextLexer`.
static TEXT: Info = Info {
    name: "Text only",
    aliases: &["text"],
    lex: crate::engine::text,
};

#[cfg(feature = "basemake")]
static BASEMAKE: Info = Info {
    name: "Base Makefile",
    aliases: &["basemake"],
    lex: basemake::lex,
};

#[cfg(feature = "bash")]
static BASH: Info = Info {
    name: "Bash",
    aliases: &["bash", "sh", "ksh", "zsh", "shell", "openrc"],
    lex: bash::lex,
};

#[cfg(feature = "c")]
static C: Info = Info {
    name: "C",
    aliases: &["c"],
    lex: c::lex,
};

#[cfg(feature = "cmake")]
static CMAKE: Info = Info {
    name: "CMake",
    aliases: &["cmake"],
    lex: cmake::lex,
};

#[cfg(feature = "console")]
static CONSOLE: Info = Info {
    name: "Bash Session",
    aliases: &["console", "shell-session"],
    lex: crate::custom::sessions::console,
};

#[cfg(feature = "cpp")]
static CPP: Info = Info {
    name: "C++",
    aliases: &["cpp", "c++"],
    lex: cpp::lex,
};

#[cfg(feature = "csharp")]
static CSHARP: Info = Info {
    name: "C#",
    aliases: &["csharp", "c#", "cs"],
    lex: csharp::lex,
};

#[cfg(feature = "css")]
static CSS: Info = Info {
    name: "CSS",
    aliases: &["css"],
    lex: css::lex,
};

#[cfg(feature = "css+django")]
static CSS_DJANGO: Info = Info {
    name: "CSS+Django/Jinja",
    aliases: &["css+django", "css+jinja"],
    lex: css_django::lex,
};

#[cfg(feature = "diff")]
static DIFF: Info = Info {
    name: "Diff",
    aliases: &["diff", "udiff"],
    lex: diff::lex,
};

#[cfg(feature = "django")]
static DJANGO: Info = Info {
    name: "Django/Jinja",
    aliases: &["django", "jinja"],
    lex: django::lex,
};

#[cfg(feature = "docker")]
static DOCKER: Info = Info {
    name: "Docker",
    aliases: &["docker", "dockerfile"],
    lex: docker::lex,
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

#[cfg(feature = "handlebars")]
static HANDLEBARS: Info = Info {
    name: "Handlebars",
    aliases: &["handlebars"],
    lex: handlebars::lex,
};

#[cfg(feature = "html")]
static HTML: Info = Info {
    name: "HTML",
    aliases: &["html"],
    lex: html::lex,
};

#[cfg(feature = "html+django")]
static HTML_DJANGO: Info = Info {
    name: "HTML+Django/Jinja",
    aliases: &["html+django", "html+jinja", "htmldjango"],
    lex: html_django::lex,
};

#[cfg(feature = "html+handlebars")]
static HTML_HANDLEBARS: Info = Info {
    name: "HTML+Handlebars",
    aliases: &["html+handlebars"],
    lex: html_handlebars::lex,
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

#[cfg(feature = "javascript+django")]
static JAVASCRIPT_DJANGO: Info = Info {
    name: "JavaScript+Django/Jinja",
    aliases: &["javascript+django", "js+django", "javascript+jinja", "js+jinja"],
    lex: javascript_django::lex,
};

#[cfg(feature = "json")]
static JSON: Info = Info {
    name: "JSON",
    aliases: &["json", "json-object"],
    lex: crate::custom::json::lex,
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

#[cfg(feature = "lua")]
static LUA: Info = Info {
    name: "Lua",
    aliases: &["lua"],
    lex: lua::lex,
};

#[cfg(feature = "make")]
static MAKE: Info = Info {
    name: "Makefile",
    aliases: &["make", "makefile", "mf", "bsdmake"],
    lex: crate::custom::make::lex,
};

#[cfg(feature = "markdown")]
static MARKDOWN: Info = Info {
    name: "Markdown",
    aliases: &["markdown", "md"],
    lex: markdown::lex,
};

#[cfg(feature = "php")]
static PHP: Info = Info {
    name: "PHP",
    aliases: &["php", "php3", "php4", "php5"],
    lex: php::lex,
};

#[cfg(feature = "pot")]
static POT: Info = Info {
    name: "Gettext Catalog",
    aliases: &["pot", "po"],
    lex: pot::lex,
};

#[cfg(feature = "pycon")]
static PYCON: Info = Info {
    name: "Python console session",
    aliases: &["pycon", "python-console"],
    lex: crate::custom::sessions::pycon,
};

#[cfg(feature = "pytb")]
static PYTB: Info = Info {
    name: "Python Traceback",
    aliases: &["pytb", "py3tb"],
    lex: pytb::lex,
};

#[cfg(feature = "python")]
static PYTHON: Info = Info {
    name: "Python",
    aliases: &["python", "py", "sage", "python3", "py3", "bazel", "starlark", "pyi"],
    lex: python::lex,
};

#[cfg(feature = "restructuredtext")]
static RESTRUCTUREDTEXT: Info = Info {
    name: "reStructuredText",
    aliases: &["restructuredtext", "rst", "rest"],
    lex: restructuredtext::lex,
};

#[cfg(feature = "ruby")]
static RUBY: Info = Info {
    name: "Ruby",
    aliases: &["ruby", "rb", "duby"],
    lex: ruby::lex,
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

#[cfg(feature = "sql+jinja")]
static SQL_JINJA: Info = Info {
    name: "SQL+Jinja",
    aliases: &["sql+jinja"],
    lex: sql_jinja::lex,
};

#[cfg(feature = "swift")]
static SWIFT: Info = Info {
    name: "Swift",
    aliases: &["swift"],
    lex: swift::lex,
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

#[cfg(feature = "xml+django")]
static XML_DJANGO: Info = Info {
    name: "XML+Django/Jinja",
    aliases: &["xml+django", "xml+jinja"],
    lex: xml_django::lex,
};

#[cfg(feature = "yaml")]
static YAML: Info = Info {
    name: "YAML",
    aliases: &["yaml", "yml"],
    lex: yaml::lex,
};

#[cfg(feature = "yaml+jinja")]
static YAML_JINJA: Info = Info {
    name: "YAML+Jinja",
    aliases: &["yaml+jinja", "salt", "sls"],
    lex: yaml_jinja::lex,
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
    #[cfg(feature = "basemake")]
    &BASEMAKE,
    #[cfg(feature = "bash")]
    &BASH,
    #[cfg(feature = "c")]
    &C,
    #[cfg(feature = "cmake")]
    &CMAKE,
    #[cfg(feature = "console")]
    &CONSOLE,
    #[cfg(feature = "cpp")]
    &CPP,
    #[cfg(feature = "csharp")]
    &CSHARP,
    #[cfg(feature = "css")]
    &CSS,
    #[cfg(feature = "css+django")]
    &CSS_DJANGO,
    #[cfg(feature = "diff")]
    &DIFF,
    #[cfg(feature = "django")]
    &DJANGO,
    #[cfg(feature = "docker")]
    &DOCKER,
    #[cfg(feature = "go")]
    &GO,
    #[cfg(feature = "groovy")]
    &GROOVY,
    #[cfg(feature = "handlebars")]
    &HANDLEBARS,
    #[cfg(feature = "html")]
    &HTML,
    #[cfg(feature = "html+django")]
    &HTML_DJANGO,
    #[cfg(feature = "html+handlebars")]
    &HTML_HANDLEBARS,
    #[cfg(feature = "ini")]
    &INI,
    #[cfg(feature = "java")]
    &JAVA,
    #[cfg(feature = "javascript")]
    &JAVASCRIPT,
    #[cfg(feature = "javascript+django")]
    &JAVASCRIPT_DJANGO,
    #[cfg(feature = "json")]
    &JSON,
    #[cfg(feature = "jsx")]
    &JSX,
    #[cfg(feature = "kotlin")]
    &KOTLIN,
    #[cfg(feature = "lua")]
    &LUA,
    #[cfg(feature = "make")]
    &MAKE,
    #[cfg(feature = "markdown")]
    &MARKDOWN,
    #[cfg(feature = "php")]
    &PHP,
    #[cfg(feature = "pot")]
    &POT,
    #[cfg(feature = "pycon")]
    &PYCON,
    #[cfg(feature = "pytb")]
    &PYTB,
    #[cfg(feature = "python")]
    &PYTHON,
    #[cfg(feature = "restructuredtext")]
    &RESTRUCTUREDTEXT,
    #[cfg(feature = "ruby")]
    &RUBY,
    #[cfg(feature = "rust")]
    &RUST,
    #[cfg(feature = "sql")]
    &SQL,
    #[cfg(feature = "sql+jinja")]
    &SQL_JINJA,
    #[cfg(feature = "swift")]
    &SWIFT,
    #[cfg(feature = "tex")]
    &TEX,
    #[cfg(feature = "toml")]
    &TOML,
    #[cfg(feature = "typescript")]
    &TYPESCRIPT,
    #[cfg(feature = "xml")]
    &XML,
    #[cfg(feature = "xml+django")]
    &XML_DJANGO,
    #[cfg(feature = "yaml")]
    &YAML,
    #[cfg(feature = "yaml+jinja")]
    &YAML_JINJA,
    #[cfg(feature = "zig")]
    &ZIG,
];

/// The lexer of an alias (in lowercase).
pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {
    match alias {
        "text" => Some(&TEXT),
        #[cfg(feature = "basemake")]
        "basemake" => Some(&BASEMAKE),
        #[cfg(feature = "bash")]
        "bash" | "sh" | "ksh" | "zsh" | "shell" | "openrc" => Some(&BASH),
        #[cfg(feature = "c")]
        "c" => Some(&C),
        #[cfg(feature = "cmake")]
        "cmake" => Some(&CMAKE),
        #[cfg(feature = "console")]
        "console" | "shell-session" => Some(&CONSOLE),
        #[cfg(feature = "cpp")]
        "cpp" | "c++" => Some(&CPP),
        #[cfg(feature = "csharp")]
        "csharp" | "c#" | "cs" => Some(&CSHARP),
        #[cfg(feature = "css")]
        "css" => Some(&CSS),
        #[cfg(feature = "css+django")]
        "css+django" | "css+jinja" => Some(&CSS_DJANGO),
        #[cfg(feature = "diff")]
        "diff" | "udiff" => Some(&DIFF),
        #[cfg(feature = "django")]
        "django" | "jinja" => Some(&DJANGO),
        #[cfg(feature = "docker")]
        "docker" | "dockerfile" => Some(&DOCKER),
        #[cfg(feature = "go")]
        "go" | "golang" => Some(&GO),
        #[cfg(feature = "groovy")]
        "groovy" => Some(&GROOVY),
        #[cfg(feature = "handlebars")]
        "handlebars" => Some(&HANDLEBARS),
        #[cfg(feature = "html")]
        "html" => Some(&HTML),
        #[cfg(feature = "html+django")]
        "html+django" | "html+jinja" | "htmldjango" => Some(&HTML_DJANGO),
        #[cfg(feature = "html+handlebars")]
        "html+handlebars" => Some(&HTML_HANDLEBARS),
        #[cfg(feature = "ini")]
        "ini" | "cfg" | "dosini" => Some(&INI),
        #[cfg(feature = "java")]
        "java" => Some(&JAVA),
        #[cfg(feature = "javascript")]
        "javascript" | "js" => Some(&JAVASCRIPT),
        #[cfg(feature = "javascript+django")]
        "javascript+django" | "js+django" | "javascript+jinja" | "js+jinja" => Some(&JAVASCRIPT_DJANGO),
        #[cfg(feature = "json")]
        "json" | "json-object" => Some(&JSON),
        #[cfg(feature = "jsx")]
        "jsx" | "react" => Some(&JSX),
        #[cfg(feature = "kotlin")]
        "kotlin" => Some(&KOTLIN),
        #[cfg(feature = "lua")]
        "lua" => Some(&LUA),
        #[cfg(feature = "make")]
        "make" | "makefile" | "mf" | "bsdmake" => Some(&MAKE),
        #[cfg(feature = "markdown")]
        "markdown" | "md" => Some(&MARKDOWN),
        #[cfg(feature = "php")]
        "php" | "php3" | "php4" | "php5" => Some(&PHP),
        #[cfg(feature = "pot")]
        "pot" | "po" => Some(&POT),
        #[cfg(feature = "pycon")]
        "pycon" | "python-console" => Some(&PYCON),
        #[cfg(feature = "pytb")]
        "pytb" | "py3tb" => Some(&PYTB),
        #[cfg(feature = "python")]
        "python" | "py" | "sage" | "python3" | "py3" | "bazel" | "starlark" | "pyi" => Some(&PYTHON),
        #[cfg(feature = "restructuredtext")]
        "restructuredtext" | "rst" | "rest" => Some(&RESTRUCTUREDTEXT),
        #[cfg(feature = "ruby")]
        "ruby" | "rb" | "duby" => Some(&RUBY),
        #[cfg(feature = "rust")]
        "rust" | "rs" => Some(&RUST),
        #[cfg(feature = "sql")]
        "sql" => Some(&SQL),
        #[cfg(feature = "sql+jinja")]
        "sql+jinja" => Some(&SQL_JINJA),
        #[cfg(feature = "swift")]
        "swift" => Some(&SWIFT),
        #[cfg(feature = "tex")]
        "tex" | "latex" => Some(&TEX),
        #[cfg(feature = "toml")]
        "toml" => Some(&TOML),
        #[cfg(feature = "typescript")]
        "typescript" | "ts" => Some(&TYPESCRIPT),
        #[cfg(feature = "xml")]
        "xml" => Some(&XML),
        #[cfg(feature = "xml+django")]
        "xml+django" | "xml+jinja" => Some(&XML_DJANGO),
        #[cfg(feature = "yaml")]
        "yaml" | "yml" => Some(&YAML),
        #[cfg(feature = "yaml+jinja")]
        "yaml+jinja" | "salt" | "sls" => Some(&YAML_JINJA),
        #[cfg(feature = "zig")]
        "zig" => Some(&ZIG),
        _ => None,
    }
}
