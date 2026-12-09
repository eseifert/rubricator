# Changelog

All notable changes to rubricator are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crates follow [Semantic Versioning](https://semver.org/) (before 1.0, a minor version may break compatibility).

## [Unreleased]

### Added

- Token types of Pygments with their short and long class names, lookup of lexers by Pygments' names and aliases (`Lexer::by_name`, `is_pygments_name`), and lexers for Python and TeX/LaTeX, generated from the grammars of Pygments 2.21, which give Pygments' tokens (checked on sample files, snippets of corner cases and, outside CI, CPython's standard library and 394 TeX files) and take time linear in the length of the code.
- Bazel's Starlark through the Python lexer, as in Pygments (checked on 879 files of rules_python).
- Lexers for reStructuredText and Markdown (with code blocks in the languages rubricator has), gettext catalogs, C, C++, C#, Rust, Go, Java, Kotlin, Groovy, Swift, Lua, PHP, bash, CMake, JavaScript, JSX, TypeScript, SQL, HTML (with CSS and JavaScript in it), CSS, Zig, INI, TOML, XML and diff, checked on Go's standard library, the JDK's sources, Node.js' JavaScript, JSX, TypeScript, Kotlin and Groovy code, SQL, HTML, CSS, INI, TOML and XML files and patches.
- `Lexer::for_filename` and `Lexer::for_mimetype`: the lexer Pygments picks for a file name (`get_lexer_for_filename` without the code) or a MIME type, if rubricator has it.
- A Cargo feature per lexer, all on by default; `Lexer::all`, `Lexer::name` and `Lexer::aliases`.
