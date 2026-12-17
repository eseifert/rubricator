# rubricator

[![CI](https://github.com/eseifert/rubricator/actions/workflows/ci.yml/badge.svg)](https://github.com/eseifert/rubricator/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rubricator.svg)](https://crates.io/crates/rubricator)
[![docs.rs](https://img.shields.io/docsrs/rubricator)](https://docs.rs/rubricator)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

**Pygments' lexers, compiled to Rust: the same tokens, about 35 to 240 times as fast.**

rubricator splits source code into tokens of [Pygments](https://pygments.org)' token types, exactly as Pygments' lexers do, so that tools can highlight code as Pygments (and docutils and Sphinx with it) would and use Pygments' style sheets. Its lexers are generated from Pygments' own grammars. A rubricator, in medieval manuscripts, was the scribe who added the red headings and highlights.

- **Pygments' tokens.** Identical to Pygments 2.21 on the fixtures in CI and on more than 84,000 files of real code: CPython, Go, the JDK, Linux, Node.js, Boost, crates and more ([Compatibility](#compatibility-with-pygments)).
- **Fast.** 35 to 160 MiB/s on one core, about 35 to 240 times as fast as Pygments and 65 times or more as fast as syntect, Chroma and Skylighting, with less memory than any of them in most languages ([Performance](#performance)).
- **Safe for untrusted code.** Time linear in the length of the code on any input, no panics, no `unsafe` code, fuzzed and checked with hostile input for every lexer.
- **Small to embed.** No dependencies and no regular expression engine at run time; Cargo features to build only the lexers needed.
- **Pygments' names.** Lexers by Pygments' names and aliases, and by file name (with the code, by Pygments' analysers) and MIME type as Pygments picks them.

> **Status:** version 0.6. The interfaces may still change before 1.0; changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Quick start

```sh
cargo add rubricator
```

```rust
use rubricator::Lexer;

let lexer = Lexer::by_name("python").unwrap();
for (token, text) in lexer.highlight("print('Hello')").iter() {
    // Pygments' class names: `nb` (short, as its HTML formatter writes
    // them) and `name builtin` (long, as docutils writes them).
    println!("{:?} {} {text:?}", token, token.short_name());
}
assert_eq!(Lexer::for_filename("src/main.rs").map(Lexer::name), Some("Rust"));
// `*.m` is Objective-C, MATLAB, Mason, ...: Pygments' analysers tell them apart.
let matlab = "function y = f(x)\n  y = x;\nend\n";
assert_eq!(Lexer::for_filename_and_code("f.m", matlab).map(Lexer::name), Some("Matlab"));
// Without a file name, by the code alone; or the analysers' scores, to choose by one's own threshold.
assert_eq!(Lexer::guess("#!/usr/bin/env python\nprint(1)\n").map(Lexer::name), Some("Python"));
let scores = Lexer::scores("#!/usr/bin/env python\nprint(1)\n");
// The tokens as Pygments' `get_tokens` gives them: not joined, with the
// final line end, and the type's name (`Literal.String.Single`).
for (token, text) in lexer.tokens("print('Hello')").iter() {
    println!("{} {text:?}", token.name());
}
// The options all of Pygments' lexers take (`stripnl`, `stripall`,
// `ensurenl`, `tabsize`), as types or as text (`-O tabsize=4`), and some
// lexers' own.
let mut options = rubricator::Options::new().stripall(true).tabsize(4);
let highlighted = lexer.highlight_with("\n\tpass\n", &options);
options.set("startinline", "true").unwrap();
let php = Lexer::by_name("php").unwrap().highlight_with("echo 1;", &options);
// HTML as Pygments' `HtmlFormatter` writes it, with its options (`-O linenos=inline`),
// and the style sheets of Pygments' styles (`pygmentize -S monokai -f html -a .highlight`).
let mut html = rubricator::HtmlFormatter::new();
html.set("linenos", "inline").unwrap();
let page = html.format(lexer.tokens("print('Hello')").iter());
html.set("style", "monokai").unwrap();
let css = html.style_defs(Some(&[".highlight"]));
// The other formatters by name, as `pygmentize -f terminal256 -O style=monokai`.
let mut terminal = rubricator::Formatter::by_name("terminal256").unwrap();
terminal.set("style", "monokai").unwrap();
let colored = terminal.format(lexer.tokens("print('Hello')").iter());
```

On the command line, `rubricator` (`cargo install --locked rubricator-cli`, or a prebuilt binary of a [release](https://github.com/eseifert/rubricator/releases)) highlights files as `pygmentize` does, with its options and output ([its README](crates/rubricator-cli/README.md)): `rubricator -f html -O linenos=inline src/main.rs`.

The mainstream languages are on by default, each behind a Cargo feature named after its grammar; the other lexers are behind a feature per module of Pygments (`lexers-jvm`, `lexers-haskell`, ...), and `all` enables every lexer. Their data is in four data crates (`rubricator-data-1` to `-4`), which Cargo downloads only for the features that need them: the library itself is 1.3 MiB. To build only some:

```toml
[dependencies]
rubricator = { version = "0.6", default-features = false, features = ["python", "rust", "lexers-haskell"] }
```

Lexers left out can also be loaded at run time from their data (the files `NAME.bin` of the same version, in `crates/rubricator/src/generated` and `crates/rubricator-data-*/src`), which the library checks, so that it can come from anywhere; the data of a near-copy of another lexer (CUDA of C++) needs that lexer built in ([docs/format.md](docs/format.md#compression)):

```rust,ignore
let lexer = rubricator::LoadedLexer::from_bytes(&std::fs::read("python.bin")?)?;
let highlighted = lexer.highlight("print('Hello')");
```

### Languages

All of Pygments' 600 lexers that have a name ([two more](docs/compatibility.md#where-rubricator-differs) are left out by design). On by default, the 60 lexers most users need ([the list](docs/lexers.md#on-by-default), [why these](docs/design.md#lexers-on-by-default)): C, C++, C#, CSS, Dart, Dockerfile, GDScript, Go, Groovy, HTML, Java, JavaScript, JSX, JSON, Kotlin, Lua, Makefile, Markdown, MATLAB, Nix, Perl, PHP, PowerShell, Python (and Bazel's Starlark), Python console sessions and tracebacks, R, reStructuredText, Ruby, Rust, shell (bash) and shell sessions, SQL, Swift, TeX/LaTeX, TypeScript, VB.NET, XML, YAML, Zig, INI, TOML, CMake, Terraform, BibTeX, HTTP, diff, gettext catalogs, plain text and program output, and Django/Jinja and Handlebars templates, alone and within HTML, CSS, JavaScript, XML, YAML and SQL. With their features, 540 more: among them Haskell (also literate), Scala, Julia, Raku, F#, OCaml, Erlang, Elixir, Clojure, Common Lisp, Scheme, Fortran, Delphi, Objective-C, CUDA, Arduino, LilyPond, Inform, Modula-2, Vim script, XSLT, APL, J, BQN, Pony, Hare, Carbon, QML, Typst, assembly languages, GLSL and WGSL, SQL dialects (PostgreSQL and PL/pgSQL among them), the consoles of R, Julia, Node.js, Erlang, psql and others, GraphQL, Protocol Buffers, Turtle, Nginx and systemd configuration, Crystal, Haxe, REBOL, Red, Standard ML, wikitext, TiddlyWiki, Csound, MIME and e-mail, Snowball, LESS, SCSS and Sass, Haml, Pug and Slim, Vue, and Twig, Mako, Mason, Velocity, ERB, Evoque, Genshi, Cheetah, Smarty, JSP, Gosu and ColdFusion templates. [docs/lexers.md](docs/lexers.md) lists them all with their names, aliases and features.

## Performance

| Language | rubricator, Xeon | Pygments, Xeon | Ratio | rubricator, Ryzen | Pygments, Ryzen | Ratio |
|---|---:|---:|---:|---:|---:|---:|
| Python (CPython 3.14 standard library) | 107 MiB/s | 0.48 MiB/s | 222× | 133 MiB/s | 0.60 MiB/s | 222× |
| Go (Go 1.27 standard library) | 104 MiB/s | 0.56 MiB/s | 186× | 137 MiB/s | 0.67 MiB/s | 205× |
| Rust (Rust 1.100 standard library) | 132 MiB/s | 0.86 MiB/s | 153× | 169 MiB/s | 0.98 MiB/s | 173× |
| Java (JDK 25) | 145 MiB/s | 1.24 MiB/s | 117× | 181 MiB/s | 1.40 MiB/s | 129× |
| JavaScript (npm) | 75 MiB/s | 0.63 MiB/s | 119× | 93 MiB/s | 0.73 MiB/s | 128× |
| C (Linux 7.3) | 62 MiB/s | 0.41 MiB/s | 152× | 78 MiB/s | 0.47 MiB/s | 166× |
| TeX/LaTeX (PGF/TikZ) | 162 MiB/s | 2.15 MiB/s | 75× | 217 MiB/s | 2.36 MiB/s | 92× |

One core of an Intel Xeon E5-2640 v4 at 2.4 GHz (a server) and of an AMD Ryzen 7 4800H (a laptop), whole files in memory, on public corpora at pinned versions that `bench/corpora.sh` fetches. [docs/performance.md](docs/performance.md) has the figures for 23 languages, the comparison of speed and memory with tree-sitter, syntect, Chroma, Skylighting and Pygments, the corpora, and how to measure them again.

Memory and size: a lexer adds about 15 KiB of compressed data to a binary (1.8 MiB stripped with the 60 lexers on by default, 9.0 MiB with all 600), and decodes it when first used (90 KiB in the median, at most 6.1 MiB); lexing takes about 2 bytes of memory per byte of code for the token list. [docs/performance.md](docs/performance.md#memory-and-size) has the figures and how they are measured.

## Compatibility with Pygments

rubricator gives what docutils' `code_analyzer` makes of `pygments.lex`: the input prepared as Pygments prepares it, Pygments' tokens with adjacent tokens of the same type joined, and the final line end removed (`Lexer::highlight`); and Pygments' tokens as `get_tokens` gives them, as its formatters take them (`Lexer::tokens`). Each token has Pygments' type, its short class name and its long one. The lexers are generated from the pinned Pygments 2.21.0, and CI checks that the grammars, the generated lexers and the expected tokens are up to date with it.

Where rubricator differs:

| Difference | |
|---|---|
| Lexers built | code blocks in Markdown, reStructuredText and other markup are highlighted only in the languages built (Pygments has all) |
| Hostile input | where Pygments' regular expressions would take quadratic time, the rest of the code is plain text after a budget of steps |
| Options | lexers take all of Pygments' lexer options, their own included (PHP's `startinline`, C's `stdlibhighlighting`, Lua's `disabled_modules`, C#'s `unicodelevel`, ...), but `filters` (no filters yet) and `encoding` (rubricator takes text, not bytes) |

[docs/compatibility.md](docs/compatibility.md) lists the corpora it is checked on, file by file, and the differences in detail.

## Structure

rubricator compiles Pygments' lexers rather than porting them by hand:

1. **Snapshots** (`grammars/NAME.toml`): `scripts/snapshot.py` writes each lexer's rules as Pygments processes them, so that a Pygments update shows as a diff of rules.
2. **Overrides** (`grammars/NAME.override.toml`): where a lexer does more in Python than its rules, they name hand-written Rust for it (`crates/rubricator/src/custom`): filters of tokens, callbacks, whole lexers.
3. **Generator** (`crates/rubricator-gen`, not published): parses each pattern as Python's `re` does, builds one deterministic automaton per state that finds the rule Python's backtracking would match, and writes each lexer's automata and rules as compact data (`NAME.bin`, in the library for the lexers on by default and in data crates for the others).
4. **Library** (`crates/rubricator`): decodes a lexer's data when it is first used, runs its automata, follows Pygments' states, and gives the tokens as Pygments yields them or joined as docutils joins them.

Since 0.2, lexers are data rather than compiled Rust tables: against 0.1, the library builds in 2 seconds instead of 16, a binary with the same lexers is a quarter of the size, lexers can be loaded at run time, and most languages lex faster ([why](docs/architecture.md#from-compiled-tables-to-data)).

[docs/architecture.md](docs/architecture.md) explains the architecture, its concepts and trade-offs, [docs/design.md](docs/design.md) sums up the design, [CONTRIBUTING.md](CONTRIBUTING.md) describes the repository and its tools.

## Credibility

- Every lexer is checked token for token against Pygments: in CI on fixtures that Pygments generates (CI regenerates them and fails on any change), and outside CI on whole projects of real code ([docs/compatibility.md](docs/compatibility.md)); the tools for that are in the repository.
- Linear time on any input: a budget of steps bounds every lexer, and a test feeds every lexer hostile input; fuzzing in CI; no `unsafe` code (forbidden), no panics (clippy forbids indexing and `unwrap` in library code).
- Supply chain: no run-time dependencies; `cargo-deny` and REUSE in CI; GitHub Actions pinned by commit and checked with zizmor; releases are made by CI from signed tags only, with an SBOM, build provenance and crates.io's trusted publishing.

## Community

Contributions are welcome, and so are reports:

- **Differences from Pygments**: any input for which rubricator's tokens differ from Pygments' (other than the documented differences) is a bug. An issue with the code, the language and both outputs helps most; `scripts/pygments_tokens.py` and `examples/compare.rs` compare them.
- **Languages**: tell which of Pygments' lexers you need next.
- **Security issues**: please report them privately, as [SECURITY.md](SECURITY.md) describes.

[CONTRIBUTING.md](CONTRIBUTING.md) describes how to build, test and regenerate everything. Commits are signed off under the [Developer Certificate of Origin](https://developercertificate.org/); no CLA is needed.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The lexers are generated or ported from Pygments' and keep its license besides (BSD-2-Clause), and the character tables are generated from Unicode data (Unicode-3.0): [COPYRIGHT.md](COPYRIGHT.md) lists them, and the crates include it with the license texts.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
