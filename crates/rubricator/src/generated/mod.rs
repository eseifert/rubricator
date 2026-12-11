// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lexers: the data generated from Pygments' grammars by
//! `rubricator-gen` (`NAME.bin`), hand-written ones and those that
//! delegate to others, each behind the Cargo feature of its name; do
//! not edit.

#![allow(clippy::too_many_lines)]

#[allow(unused_imports)]
use crate::data::Data;
use crate::engine::{Info, Kind};

/// Pygments' `TextLexer`.
pub(crate) static TEXT: Info = Info {
    name: "Text only",
    aliases: &["text"],
    kind: Kind::Text,
};

#[cfg(feature = "basemake")]
pub(crate) static BASEMAKE_DATA: Data = Data::new(include_bytes!("basemake.bin"));
/// Pygments' `BaseMakefileLexer`.
#[cfg(feature = "basemake")]
pub(crate) static BASEMAKE: Info = Info {
    name: "Base Makefile",
    aliases: &["basemake"],
    kind: Kind::Data(&BASEMAKE_DATA),
};

#[cfg(feature = "bash")]
pub(crate) static BASH_DATA: Data = Data::new(include_bytes!("bash.bin"));
/// Pygments' `BashLexer`.
#[cfg(feature = "bash")]
pub(crate) static BASH: Info = Info {
    name: "Bash",
    aliases: &["bash", "sh", "ksh", "zsh", "shell", "openrc"],
    kind: Kind::Data(&BASH_DATA),
};

#[cfg(feature = "c")]
pub(crate) static C_DATA: Data = Data::new(include_bytes!("c.bin"));
/// Pygments' `CLexer`.
#[cfg(feature = "c")]
pub(crate) static C: Info = Info {
    name: "C",
    aliases: &["c"],
    kind: Kind::Data(&C_DATA),
};

#[cfg(feature = "cmake")]
pub(crate) static CMAKE_DATA: Data = Data::new(include_bytes!("cmake.bin"));
/// Pygments' `CMakeLexer`.
#[cfg(feature = "cmake")]
pub(crate) static CMAKE: Info = Info {
    name: "CMake",
    aliases: &["cmake"],
    kind: Kind::Data(&CMAKE_DATA),
};

#[cfg(feature = "console")]
pub(crate) static CONSOLE_DATA: Data = Data::new(include_bytes!("console.bin"));
/// Pygments' `BashSessionLexer`.
#[cfg(feature = "console")]
pub(crate) static CONSOLE: Info = Info {
    name: "Bash Session",
    aliases: &["console", "shell-session"],
    kind: Kind::Native(crate::custom::sessions::console),
};

#[cfg(feature = "cpp")]
pub(crate) static CPP_DATA: Data = Data::new(include_bytes!("cpp.bin"));
/// Pygments' `CppLexer`.
#[cfg(feature = "cpp")]
pub(crate) static CPP: Info = Info {
    name: "C++",
    aliases: &["cpp", "c++"],
    kind: Kind::Data(&CPP_DATA),
};

#[cfg(feature = "csharp")]
pub(crate) static CSHARP_DATA: Data = Data::new(include_bytes!("csharp.bin"));
/// Pygments' `CSharpLexer`.
#[cfg(feature = "csharp")]
pub(crate) static CSHARP: Info = Info {
    name: "C#",
    aliases: &["csharp", "c#", "cs"],
    kind: Kind::Data(&CSHARP_DATA),
};

#[cfg(feature = "css")]
pub(crate) static CSS_DATA: Data = Data::new(include_bytes!("css.bin"));
/// Pygments' `CssLexer`.
#[cfg(feature = "css")]
pub(crate) static CSS: Info = Info {
    name: "CSS",
    aliases: &["css"],
    kind: Kind::Data(&CSS_DATA),
};

/// Pygments' `CssDjangoLexer`.
#[cfg(feature = "css+django")]
pub(crate) static CSS_DJANGO: Info = Info {
    name: "CSS+Django/Jinja",
    aliases: &["css+django", "css+jinja"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "diff")]
pub(crate) static DIFF_DATA: Data = Data::new(include_bytes!("diff.bin"));
/// Pygments' `DiffLexer`.
#[cfg(feature = "diff")]
pub(crate) static DIFF: Info = Info {
    name: "Diff",
    aliases: &["diff", "udiff"],
    kind: Kind::Data(&DIFF_DATA),
};

#[cfg(feature = "django")]
pub(crate) static DJANGO_DATA: Data = Data::new(include_bytes!("django.bin"));
/// Pygments' `DjangoLexer`.
#[cfg(feature = "django")]
pub(crate) static DJANGO: Info = Info {
    name: "Django/Jinja",
    aliases: &["django", "jinja"],
    kind: Kind::Data(&DJANGO_DATA),
};

#[cfg(feature = "docker")]
pub(crate) static DOCKER_DATA: Data = Data::new(include_bytes!("docker.bin"));
/// Pygments' `DockerLexer`.
#[cfg(feature = "docker")]
pub(crate) static DOCKER: Info = Info {
    name: "Docker",
    aliases: &["docker", "dockerfile"],
    kind: Kind::Data(&DOCKER_DATA),
};

#[cfg(feature = "go")]
pub(crate) static GO_DATA: Data = Data::new(include_bytes!("go.bin"));
/// Pygments' `GoLexer`.
#[cfg(feature = "go")]
pub(crate) static GO: Info = Info {
    name: "Go",
    aliases: &["go", "golang"],
    kind: Kind::Data(&GO_DATA),
};

#[cfg(feature = "groovy")]
pub(crate) static GROOVY_DATA: Data = Data::new(include_bytes!("groovy.bin"));
/// Pygments' `GroovyLexer`.
#[cfg(feature = "groovy")]
pub(crate) static GROOVY: Info = Info {
    name: "Groovy",
    aliases: &["groovy"],
    kind: Kind::Data(&GROOVY_DATA),
};

#[cfg(feature = "handlebars")]
pub(crate) static HANDLEBARS_DATA: Data = Data::new(include_bytes!("handlebars.bin"));
/// Pygments' `HandlebarsLexer`.
#[cfg(feature = "handlebars")]
pub(crate) static HANDLEBARS: Info = Info {
    name: "Handlebars",
    aliases: &["handlebars"],
    kind: Kind::Data(&HANDLEBARS_DATA),
};

#[cfg(feature = "html")]
pub(crate) static HTML_DATA: Data = Data::new(include_bytes!("html.bin"));
/// Pygments' `HtmlLexer`.
#[cfg(feature = "html")]
pub(crate) static HTML: Info = Info {
    name: "HTML",
    aliases: &["html"],
    kind: Kind::Data(&HTML_DATA),
};

/// Pygments' `HtmlDjangoLexer`.
#[cfg(feature = "html+django")]
pub(crate) static HTML_DJANGO: Info = Info {
    name: "HTML+Django/Jinja",
    aliases: &["html+django", "html+jinja", "htmldjango"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `HandlebarsHtmlLexer`.
#[cfg(feature = "html+handlebars")]
pub(crate) static HTML_HANDLEBARS: Info = Info {
    name: "HTML+Handlebars",
    aliases: &["html+handlebars"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &HANDLEBARS,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "ini")]
pub(crate) static INI_DATA: Data = Data::new(include_bytes!("ini.bin"));
/// Pygments' `IniLexer`.
#[cfg(feature = "ini")]
pub(crate) static INI: Info = Info {
    name: "INI",
    aliases: &["ini", "cfg", "dosini"],
    kind: Kind::Data(&INI_DATA),
};

#[cfg(feature = "java")]
pub(crate) static JAVA_DATA: Data = Data::new(include_bytes!("java.bin"));
/// Pygments' `JavaLexer`.
#[cfg(feature = "java")]
pub(crate) static JAVA: Info = Info {
    name: "Java",
    aliases: &["java"],
    kind: Kind::Data(&JAVA_DATA),
};

#[cfg(feature = "javascript")]
pub(crate) static JAVASCRIPT_DATA: Data = Data::new(include_bytes!("javascript.bin"));
/// Pygments' `JavascriptLexer`.
#[cfg(feature = "javascript")]
pub(crate) static JAVASCRIPT: Info = Info {
    name: "JavaScript",
    aliases: &["javascript", "js"],
    kind: Kind::Data(&JAVASCRIPT_DATA),
};

/// Pygments' `JavascriptDjangoLexer`.
#[cfg(feature = "javascript+django")]
pub(crate) static JAVASCRIPT_DJANGO: Info = Info {
    name: "JavaScript+Django/Jinja",
    aliases: &["javascript+django", "js+django", "javascript+jinja", "js+jinja"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `JsonLexer`.
#[cfg(feature = "json")]
pub(crate) static JSON: Info = Info {
    name: "JSON",
    aliases: &["json", "json-object"],
    kind: Kind::Native(crate::custom::json::lex),
};

#[cfg(feature = "jsx")]
pub(crate) static JSX_DATA: Data = Data::new(include_bytes!("jsx.bin"));
/// Pygments' `JsxLexer`.
#[cfg(feature = "jsx")]
pub(crate) static JSX: Info = Info {
    name: "JSX",
    aliases: &["jsx", "react"],
    kind: Kind::Data(&JSX_DATA),
};

#[cfg(feature = "kotlin")]
pub(crate) static KOTLIN_DATA: Data = Data::new(include_bytes!("kotlin.bin"));
/// Pygments' `KotlinLexer`.
#[cfg(feature = "kotlin")]
pub(crate) static KOTLIN: Info = Info {
    name: "Kotlin",
    aliases: &["kotlin"],
    kind: Kind::Data(&KOTLIN_DATA),
};

#[cfg(feature = "lua")]
pub(crate) static LUA_DATA: Data = Data::new(include_bytes!("lua.bin"));
/// Pygments' `LuaLexer`.
#[cfg(feature = "lua")]
pub(crate) static LUA: Info = Info {
    name: "Lua",
    aliases: &["lua"],
    kind: Kind::Data(&LUA_DATA),
};

#[cfg(feature = "make")]
pub(crate) static MAKE_DATA: Data = Data::new(include_bytes!("make.bin"));
/// Pygments' `MakefileLexer`.
#[cfg(feature = "make")]
pub(crate) static MAKE: Info = Info {
    name: "Makefile",
    aliases: &["make", "makefile", "mf", "bsdmake"],
    kind: Kind::Native(crate::custom::make::lex),
};

#[cfg(feature = "markdown")]
pub(crate) static MARKDOWN_DATA: Data = Data::new(include_bytes!("markdown.bin"));
/// Pygments' `MarkdownLexer`.
#[cfg(feature = "markdown")]
pub(crate) static MARKDOWN: Info = Info {
    name: "Markdown",
    aliases: &["markdown", "md"],
    kind: Kind::Data(&MARKDOWN_DATA),
};

#[cfg(feature = "php")]
pub(crate) static PHP_DATA: Data = Data::new(include_bytes!("php.bin"));
/// Pygments' `PhpLexer`.
#[cfg(feature = "php")]
pub(crate) static PHP: Info = Info {
    name: "PHP",
    aliases: &["php", "php3", "php4", "php5"],
    kind: Kind::Data(&PHP_DATA),
};

#[cfg(feature = "pot")]
pub(crate) static POT_DATA: Data = Data::new(include_bytes!("pot.bin"));
/// Pygments' `GettextLexer`.
#[cfg(feature = "pot")]
pub(crate) static POT: Info = Info {
    name: "Gettext Catalog",
    aliases: &["pot", "po"],
    kind: Kind::Data(&POT_DATA),
};

/// Pygments' `PythonConsoleLexer`.
#[cfg(feature = "pycon")]
pub(crate) static PYCON: Info = Info {
    name: "Python console session",
    aliases: &["pycon", "python-console"],
    kind: Kind::Native(crate::custom::sessions::pycon),
};

#[cfg(feature = "pycon")]
pub(crate) static PYCON_BASE_DATA: Data = Data::new(include_bytes!("pycon_base.bin"));
/// Pygments' `_PythonConsoleLexerBase`.
#[cfg(feature = "pycon")]
pub(crate) static PYCON_BASE: Info = Info {
    name: "Python console session",
    aliases: &["pycon", "python-console"],
    kind: Kind::Data(&PYCON_BASE_DATA),
};

#[cfg(feature = "pytb")]
pub(crate) static PYTB_DATA: Data = Data::new(include_bytes!("pytb.bin"));
/// Pygments' `PythonTracebackLexer`.
#[cfg(feature = "pytb")]
pub(crate) static PYTB: Info = Info {
    name: "Python Traceback",
    aliases: &["pytb", "py3tb"],
    kind: Kind::Data(&PYTB_DATA),
};

#[cfg(feature = "python")]
pub(crate) static PYTHON_DATA: Data = Data::new(include_bytes!("python.bin"));
/// Pygments' `PythonLexer`.
#[cfg(feature = "python")]
pub(crate) static PYTHON: Info = Info {
    name: "Python",
    aliases: &["python", "py", "sage", "python3", "py3", "bazel", "starlark", "pyi"],
    kind: Kind::Data(&PYTHON_DATA),
};

#[cfg(feature = "restructuredtext")]
pub(crate) static RESTRUCTUREDTEXT_DATA: Data = Data::new(include_bytes!("restructuredtext.bin"));
/// Pygments' `RstLexer`.
#[cfg(feature = "restructuredtext")]
pub(crate) static RESTRUCTUREDTEXT: Info = Info {
    name: "reStructuredText",
    aliases: &["restructuredtext", "rst", "rest"],
    kind: Kind::Data(&RESTRUCTUREDTEXT_DATA),
};

#[cfg(feature = "ruby")]
pub(crate) static RUBY_DATA: Data = Data::new(include_bytes!("ruby.bin"));
/// Pygments' `RubyLexer`.
#[cfg(feature = "ruby")]
pub(crate) static RUBY: Info = Info {
    name: "Ruby",
    aliases: &["ruby", "rb", "duby"],
    kind: Kind::Data(&RUBY_DATA),
};

#[cfg(feature = "rust")]
pub(crate) static RUST_DATA: Data = Data::new(include_bytes!("rust.bin"));
/// Pygments' `RustLexer`.
#[cfg(feature = "rust")]
pub(crate) static RUST: Info = Info {
    name: "Rust",
    aliases: &["rust", "rs"],
    kind: Kind::Data(&RUST_DATA),
};

#[cfg(feature = "sql")]
pub(crate) static SQL_DATA: Data = Data::new(include_bytes!("sql.bin"));
/// Pygments' `SqlLexer`.
#[cfg(feature = "sql")]
pub(crate) static SQL: Info = Info {
    name: "SQL",
    aliases: &["sql"],
    kind: Kind::Data(&SQL_DATA),
};

/// Pygments' `SqlJinjaLexer`.
#[cfg(feature = "sql+jinja")]
pub(crate) static SQL_JINJA: Info = Info {
    name: "SQL+Jinja",
    aliases: &["sql+jinja"],
    kind: Kind::Delegate {
        root: &SQL,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "swift")]
pub(crate) static SWIFT_DATA: Data = Data::new(include_bytes!("swift.bin"));
/// Pygments' `SwiftLexer`.
#[cfg(feature = "swift")]
pub(crate) static SWIFT: Info = Info {
    name: "Swift",
    aliases: &["swift"],
    kind: Kind::Data(&SWIFT_DATA),
};

#[cfg(feature = "tex")]
pub(crate) static TEX_DATA: Data = Data::new(include_bytes!("tex.bin"));
/// Pygments' `TexLexer`.
#[cfg(feature = "tex")]
pub(crate) static TEX: Info = Info {
    name: "TeX",
    aliases: &["tex", "latex"],
    kind: Kind::Data(&TEX_DATA),
};

#[cfg(feature = "toml")]
pub(crate) static TOML_DATA: Data = Data::new(include_bytes!("toml.bin"));
/// Pygments' `TOMLLexer`.
#[cfg(feature = "toml")]
pub(crate) static TOML: Info = Info {
    name: "TOML",
    aliases: &["toml"],
    kind: Kind::Data(&TOML_DATA),
};

#[cfg(feature = "typescript")]
pub(crate) static TYPESCRIPT_DATA: Data = Data::new(include_bytes!("typescript.bin"));
/// Pygments' `TypeScriptLexer`.
#[cfg(feature = "typescript")]
pub(crate) static TYPESCRIPT: Info = Info {
    name: "TypeScript",
    aliases: &["typescript", "ts"],
    kind: Kind::Data(&TYPESCRIPT_DATA),
};

#[cfg(feature = "xml")]
pub(crate) static XML_DATA: Data = Data::new(include_bytes!("xml.bin"));
/// Pygments' `XmlLexer`.
#[cfg(feature = "xml")]
pub(crate) static XML: Info = Info {
    name: "XML",
    aliases: &["xml"],
    kind: Kind::Data(&XML_DATA),
};

/// Pygments' `XmlDjangoLexer`.
#[cfg(feature = "xml+django")]
pub(crate) static XML_DJANGO: Info = Info {
    name: "XML+Django/Jinja",
    aliases: &["xml+django", "xml+jinja"],
    kind: Kind::Delegate {
        root: &XML,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "yaml")]
pub(crate) static YAML_DATA: Data = Data::new(include_bytes!("yaml.bin"));
/// Pygments' `YamlLexer`.
#[cfg(feature = "yaml")]
pub(crate) static YAML: Info = Info {
    name: "YAML",
    aliases: &["yaml", "yml"],
    kind: Kind::Data(&YAML_DATA),
};

/// Pygments' `YamlJinjaLexer`.
#[cfg(feature = "yaml+jinja")]
pub(crate) static YAML_JINJA: Info = Info {
    name: "YAML+Jinja",
    aliases: &["yaml+jinja", "salt", "sls"],
    kind: Kind::Delegate {
        root: &YAML,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "zig")]
pub(crate) static ZIG_DATA: Data = Data::new(include_bytes!("zig.bin"));
/// Pygments' `ZigLexer`.
#[cfg(feature = "zig")]
pub(crate) static ZIG: Info = Info {
    name: "Zig",
    aliases: &["zig"],
    kind: Kind::Data(&ZIG_DATA),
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

/// The data of the lexers, by grammar.
#[allow(dead_code)]
pub(crate) static DATA: &[(&str, &Data)] = &[
    #[cfg(feature = "basemake")]
    ("basemake", &BASEMAKE_DATA),
    #[cfg(feature = "bash")]
    ("bash", &BASH_DATA),
    #[cfg(feature = "c")]
    ("c", &C_DATA),
    #[cfg(feature = "cmake")]
    ("cmake", &CMAKE_DATA),
    #[cfg(feature = "console")]
    ("console", &CONSOLE_DATA),
    #[cfg(feature = "cpp")]
    ("cpp", &CPP_DATA),
    #[cfg(feature = "csharp")]
    ("csharp", &CSHARP_DATA),
    #[cfg(feature = "css")]
    ("css", &CSS_DATA),
    #[cfg(feature = "diff")]
    ("diff", &DIFF_DATA),
    #[cfg(feature = "django")]
    ("django", &DJANGO_DATA),
    #[cfg(feature = "docker")]
    ("docker", &DOCKER_DATA),
    #[cfg(feature = "go")]
    ("go", &GO_DATA),
    #[cfg(feature = "groovy")]
    ("groovy", &GROOVY_DATA),
    #[cfg(feature = "handlebars")]
    ("handlebars", &HANDLEBARS_DATA),
    #[cfg(feature = "html")]
    ("html", &HTML_DATA),
    #[cfg(feature = "ini")]
    ("ini", &INI_DATA),
    #[cfg(feature = "java")]
    ("java", &JAVA_DATA),
    #[cfg(feature = "javascript")]
    ("javascript", &JAVASCRIPT_DATA),
    #[cfg(feature = "jsx")]
    ("jsx", &JSX_DATA),
    #[cfg(feature = "kotlin")]
    ("kotlin", &KOTLIN_DATA),
    #[cfg(feature = "lua")]
    ("lua", &LUA_DATA),
    #[cfg(feature = "make")]
    ("make", &MAKE_DATA),
    #[cfg(feature = "markdown")]
    ("markdown", &MARKDOWN_DATA),
    #[cfg(feature = "php")]
    ("php", &PHP_DATA),
    #[cfg(feature = "pot")]
    ("pot", &POT_DATA),
    #[cfg(feature = "pycon")]
    ("pycon-base", &PYCON_BASE_DATA),
    #[cfg(feature = "pytb")]
    ("pytb", &PYTB_DATA),
    #[cfg(feature = "python")]
    ("python", &PYTHON_DATA),
    #[cfg(feature = "restructuredtext")]
    ("restructuredtext", &RESTRUCTUREDTEXT_DATA),
    #[cfg(feature = "ruby")]
    ("ruby", &RUBY_DATA),
    #[cfg(feature = "rust")]
    ("rust", &RUST_DATA),
    #[cfg(feature = "sql")]
    ("sql", &SQL_DATA),
    #[cfg(feature = "swift")]
    ("swift", &SWIFT_DATA),
    #[cfg(feature = "tex")]
    ("tex", &TEX_DATA),
    #[cfg(feature = "toml")]
    ("toml", &TOML_DATA),
    #[cfg(feature = "typescript")]
    ("typescript", &TYPESCRIPT_DATA),
    #[cfg(feature = "xml")]
    ("xml", &XML_DATA),
    #[cfg(feature = "yaml")]
    ("yaml", &YAML_DATA),
    #[cfg(feature = "zig")]
    ("zig", &ZIG_DATA),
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

/// The lexer of a grammar (`grammars/NAME.toml`), also those that
/// other lexers use only.
pub(crate) fn by_grammar(name: &str) -> Option<&'static Info> {
    match name {
        #[cfg(feature = "basemake")]
        "basemake" => Some(&BASEMAKE),
        #[cfg(feature = "bash")]
        "bash" => Some(&BASH),
        #[cfg(feature = "c")]
        "c" => Some(&C),
        #[cfg(feature = "cmake")]
        "cmake" => Some(&CMAKE),
        #[cfg(feature = "console")]
        "console" => Some(&CONSOLE),
        #[cfg(feature = "cpp")]
        "cpp" => Some(&CPP),
        #[cfg(feature = "csharp")]
        "csharp" => Some(&CSHARP),
        #[cfg(feature = "css")]
        "css" => Some(&CSS),
        #[cfg(feature = "css+django")]
        "css+django" => Some(&CSS_DJANGO),
        #[cfg(feature = "diff")]
        "diff" => Some(&DIFF),
        #[cfg(feature = "django")]
        "django" => Some(&DJANGO),
        #[cfg(feature = "docker")]
        "docker" => Some(&DOCKER),
        #[cfg(feature = "go")]
        "go" => Some(&GO),
        #[cfg(feature = "groovy")]
        "groovy" => Some(&GROOVY),
        #[cfg(feature = "handlebars")]
        "handlebars" => Some(&HANDLEBARS),
        #[cfg(feature = "html")]
        "html" => Some(&HTML),
        #[cfg(feature = "html+django")]
        "html+django" => Some(&HTML_DJANGO),
        #[cfg(feature = "html+handlebars")]
        "html+handlebars" => Some(&HTML_HANDLEBARS),
        #[cfg(feature = "ini")]
        "ini" => Some(&INI),
        #[cfg(feature = "java")]
        "java" => Some(&JAVA),
        #[cfg(feature = "javascript")]
        "javascript" => Some(&JAVASCRIPT),
        #[cfg(feature = "javascript+django")]
        "javascript+django" => Some(&JAVASCRIPT_DJANGO),
        #[cfg(feature = "json")]
        "json" => Some(&JSON),
        #[cfg(feature = "jsx")]
        "jsx" => Some(&JSX),
        #[cfg(feature = "kotlin")]
        "kotlin" => Some(&KOTLIN),
        #[cfg(feature = "lua")]
        "lua" => Some(&LUA),
        #[cfg(feature = "make")]
        "make" => Some(&MAKE),
        #[cfg(feature = "markdown")]
        "markdown" => Some(&MARKDOWN),
        #[cfg(feature = "php")]
        "php" => Some(&PHP),
        #[cfg(feature = "pot")]
        "pot" => Some(&POT),
        #[cfg(feature = "pycon")]
        "pycon" => Some(&PYCON),
        #[cfg(feature = "pycon")]
        "pycon-base" => Some(&PYCON_BASE),
        #[cfg(feature = "pytb")]
        "pytb" => Some(&PYTB),
        #[cfg(feature = "python")]
        "python" => Some(&PYTHON),
        #[cfg(feature = "restructuredtext")]
        "restructuredtext" => Some(&RESTRUCTUREDTEXT),
        #[cfg(feature = "ruby")]
        "ruby" => Some(&RUBY),
        #[cfg(feature = "rust")]
        "rust" => Some(&RUST),
        #[cfg(feature = "sql")]
        "sql" => Some(&SQL),
        #[cfg(feature = "sql+jinja")]
        "sql+jinja" => Some(&SQL_JINJA),
        #[cfg(feature = "swift")]
        "swift" => Some(&SWIFT),
        #[cfg(feature = "tex")]
        "tex" => Some(&TEX),
        #[cfg(feature = "toml")]
        "toml" => Some(&TOML),
        #[cfg(feature = "typescript")]
        "typescript" => Some(&TYPESCRIPT),
        #[cfg(feature = "xml")]
        "xml" => Some(&XML),
        #[cfg(feature = "xml+django")]
        "xml+django" => Some(&XML_DJANGO),
        #[cfg(feature = "yaml")]
        "yaml" => Some(&YAML),
        #[cfg(feature = "yaml+jinja")]
        "yaml+jinja" => Some(&YAML_JINJA),
        #[cfg(feature = "zig")]
        "zig" => Some(&ZIG),
        _ => None,
    }
}
