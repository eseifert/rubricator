# rubricator

Fast syntax highlighting with the lexers of [Pygments](https://pygments.org), compiled to Rust.

rubricator splits source code into tokens of Pygments' token types, exactly as Pygments' lexers do, so that tools can highlight code as Pygments would and use its style sheets. Its lexers are generated from Pygments' grammars as Rust tables (with hand-written Rust where Pygments' lexers are Python code): they take time linear in the length of the code on any input, need no regular expression engine at run time and contain no `unsafe` code. A rubricator, in medieval manuscripts, was the scribe who added the red headings and highlights.

> **Status:** early development. The lexers below are checked against Pygments 2.21 on sample files, snippets of corner cases and, outside CI, large corpora of real code (CPython's standard library, Go's, the JDK's sources, Linux, Boost, Node.js, crates, ...): their tokens are Pygments'. More of Pygments' lexers are to follow. [docs/design.md](docs/design.md) describes the design.

## Languages

C, C++, C#, CSS, Dockerfile, Go, Groovy, HTML, Java, JavaScript, JSX, JSON, Kotlin, Lua, Makefile, Markdown, PHP, Python (and Bazel's Starlark), Python console sessions and tracebacks, reStructuredText, Ruby, Rust, shell (bash) and shell sessions, SQL, Swift, TeX/LaTeX, TypeScript, XML, YAML, Zig, INI, TOML, CMake, diff, gettext catalogs, plain text, and Django/Jinja and Handlebars templates, alone and within HTML, CSS, JavaScript, XML, YAML and SQL. `Lexer::all` lists them with Pygments' names and aliases.

Where rubricator differs from Pygments:

- Code blocks in Markdown and reStructuredText are highlighted only in the languages rubricator has; Pygments may have a lexer where rubricator does not.
- On input that would make Pygments' regular expressions look far ahead again and again (where Pygments slows down to quadratic time or worse), rubricator stops after a budget of steps proportional to the length of the code and gives the rest as plain text.

```rust
use rubricator::{Lexer, Token};

let lexer = Lexer::by_name("python").unwrap();
let highlighted = lexer.highlight("print(1)");
let mut tokens = highlighted.iter();
assert_eq!(tokens.next(), Some((Token::NameBuiltin, "print")));
```

`Lexer::for_filename` picks the lexer as Pygments' `get_lexer_for_filename` does (without looking at the code), and `Lexer::for_mimetype` as `get_lexer_for_mimetype`; both give none where Pygments would pick a lexer rubricator does not have.

Every token has Pygments' type, with its short class name (`nb`, as Pygments' HTML formatter writes it) and its long one (`name builtin`, as docutils writes it).

Each lexer is behind a Cargo feature named after its grammar (`python`, `tex`, ...), all of them on by default; `Lexer::all` lists the lexers a build has. To build only some:

```toml
[dependencies]
rubricator = { version = "0.1", default-features = false, features = ["python"] }
```

## Speed

Highlighting CPython 3.14's standard library (1,870 files, 35 MiB) and 394 TeX files (6.9 MiB), whole files in memory, on one core of an AMD Ryzen 7 4800H (fastest of three rounds, measured with [`bench`](bench/src/main.rs)):

| | Python | TeX/LaTeX |
|---|---:|---:|
| rubricator (tokens) | 78 MiB/s | 148 MiB/s |
| tree-sitter 0.25, parsing only | 4.3 MiB/s | 0.9 MiB/s |
| tree-sitter-highlight 0.25 | 2.5 MiB/s | no query |
| syntect 5.3 (Oniguruma), scopes only | 0.6 MiB/s | 1.8 MiB/s |
| syntect 5.3 (Oniguruma), styles | 0.4 MiB/s | 1.1 MiB/s |
| Pygments 2.21 (through docutils) | 0.25 MiB/s | 0.9 MiB/s |

rubricator is 18 to 170 times as fast as tree-sitter's parser alone and 80 to 200 times as fast as syntect; the same holds for the Python files under 64 KiB alone. tree-sitter builds a whole syntax tree and can parse again after an edit, which rubricator does not: the comparison is for highlighting whole files. The LaTeX grammar of tree-sitter (`codebook-tree-sitter-latex`) comes without a highlight query, so only its parsing is measured.

## License

rubricator is licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option. Its lexers are generated from Pygments' grammars, which are under the 2-Clause BSD license ([COPYRIGHT.md](COPYRIGHT.md)).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in rubricator by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
