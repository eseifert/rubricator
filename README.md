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

On one core of an AMD Ryzen 7 4800H (which runs at about 2.1 GHz under this load), with whole files in memory, rubricator lexes code 40 to 190 times as fast as Pygments, at 28 to 170 MiB/s (rubricator: fastest of five rounds over the whole corpus; Pygments: the first 4 MiB of it, through `pygments.lex`; measured with [`bench/by_language.sh`](bench/by_language.sh), which runs [`examples/speed.rs`](crates/rubricator/examples/speed.rs) and [`bench/pygments_speed.py`](bench/pygments_speed.py)):

| Language | Corpus | rubricator | Pygments 2.21 | Ratio |
|---|---|---:|---:|---:|
| Python | CPython 3.14 standard library | 82.2 MiB/s | 0.43 MiB/s | 191× |
| Go | Go 1.27 standard library | 92.8 MiB/s | 0.51 MiB/s | 182× |
| Rust | 4,000 files of crates from crates.io | 92.1 MiB/s | 0.52 MiB/s | 177× |
| Java | JDK 25 sources (java.base, java.sql, java.awt) | 79.4 MiB/s | 1.02 MiB/s | 78× |
| JavaScript | Node.js 26 (lib, tests, undici) | 78.1 MiB/s | 0.68 MiB/s | 115× |
| TypeScript | Vue 3 (core) | 74.9 MiB/s | 0.46 MiB/s | 163× |
| C | Linux 6.19 (kernel, lib, ext4, include) | 43.9 MiB/s | 0.45 MiB/s | 98× |
| C++ | Boost 1.91 (json, filesystem, regex, asio) | 42.7 MiB/s | 0.38 MiB/s | 112× |
| C# | ASP.NET Core | 43.1 MiB/s | 0.68 MiB/s | 63× |
| Kotlin | kotlinx.coroutines | 89.6 MiB/s | 0.77 MiB/s | 116× |
| Swift | SwiftNIO | 55.0 MiB/s | 0.79 MiB/s | 70× |
| Ruby | RuboCop | 28.0 MiB/s | 0.41 MiB/s | 68× |
| PHP | Laravel framework | 81.3 MiB/s | 1.29 MiB/s | 63× |
| Zig | Zig standard library | 95.1 MiB/s | 0.51 MiB/s | 186× |
| Groovy | Spock | 54.5 MiB/s | 0.81 MiB/s | 67× |
| Lua | Lua files of TeX Live | 81.8 MiB/s | 1.07 MiB/s | 76× |
| TeX/LaTeX | TeX Live and docutils .tex files | 167.7 MiB/s | 1.88 MiB/s | 89× |
| reStructuredText | CPython and docutils documentation | 54.7 MiB/s | 1.36 MiB/s | 40× |

Compared with other highlighters on CPython 3.14's standard library (1,870 files, 35 MiB) and 417 TeX files of TeX Live and docutils (8.0 MiB), fastest of three rounds, measured with [`bench`](bench/src/main.rs):

| | Python | TeX/LaTeX |
|---|---:|---:|
| rubricator (tokens) | 83 MiB/s | 168 MiB/s |
| tree-sitter 0.25, parsing only | 4.3 MiB/s | 0.7 MiB/s |
| tree-sitter-highlight 0.25 | 2.5 MiB/s | no query |
| syntect 5.3 (Oniguruma), scopes only | 0.6 MiB/s | 1.8 MiB/s |
| syntect 5.3 (Oniguruma), styles | 0.4 MiB/s | 1.1 MiB/s |
| Pygments 2.21 | 0.43 MiB/s | 1.9 MiB/s |

rubricator is 19 to 250 times as fast as tree-sitter's parser alone and 90 to 220 times as fast as syntect. tree-sitter builds a whole syntax tree and can parse again after an edit, which rubricator does not: the comparison is for highlighting whole files. The LaTeX grammar of tree-sitter (`codebook-tree-sitter-latex`) comes without a highlight query, so only its parsing is measured.

## License

rubricator is licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option. Its lexers are generated from Pygments' grammars, which are under the 2-Clause BSD license ([COPYRIGHT.md](COPYRIGHT.md)).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in rubricator by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
