# Changelog

All notable changes to rubricator are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crates follow [Semantic Versioning](https://semver.org/) (before 1.0, a minor version may break compatibility).

## [Unreleased]

## [0.8.0] - 2027-01-01

Pygments 2.21.1's lexers, less memory for lexers that delegate to others, and a prebuilt `rubricator.exe` that runs on a fresh Windows.

### Changed

- Pygments 2.21.1's lexers, analysers and names (before 2.21.0): bounded repeats and runs taken at once, so some tokens differ.
- Unclosed fences (Markdown), here-documents (PHP) and comments (HTML, XML) go to the end of the text, as in Pygments 2.21.1.
- Docker takes `Containerfile`, `Dockerfile.*` and `*.dockerfile`; Docker, Markdown and YAML have their standard MIME types.
- Data format 10: gates that check only long matches (data of 0.7 is not read).
- Lexers that delegate (templates in HTML, `pycon`) take less memory: at most 58 bytes per byte of code, not 108.
- Rules that need the backtracking matcher (reStructuredText's lists, C's functions) take runs of characters at once.
- Rules that need no check are found without going through those that do: Ruby, Rust, Lua, Perl and PHP need 7 to 13% fewer instructions.

### Fixed

- The prebuilt `rubricator.exe` no longer needs the Visual C++ runtime, which a fresh Windows does not have.

## [0.7.0] - 2026-12-17

Pygments' token stream, the options of all lexers, Pygments' styles and formatters (HTML byte for byte), `rubricator`, a command-line tool as pygmentize, and faster choosing of lexers.

### Added

- `Lexer::tokens` and `LoadedLexer::tokens`: the tokens as Pygments' `get_tokens` gives them, not joined, with the final line end.
- `Token::name`: Pygments' name of a token type (`Literal.String.Double`).
- `Options` with `Lexer::highlight_with` and `tokens_with`: the options all of Pygments' lexers take (`stripnl`, `stripall`, `ensurenl`, `tabsize`).
- All lexers' own options: where they start (PHP's `startinline`), names and builtins (C's `stdlibhighlighting`, Lua's `disabled_modules`), rules (C#'s `unicodelevel`).
- Own options of the hand-written lexers: `handlecodeblocks`, pycon's `python3`, `litstyle`, Delphi's, Modula-2's, MIME's, e-mail's, notmuch's, ...
- `Style` and `TokenStyle`: Pygments' 50 styles, resolved as Pygments resolves them.
- `HtmlFormatter`: HTML and style sheets as Pygments' `HtmlFormatter` writes them, byte for byte, with its options (line numbers, anchors, ...).
- `Formatter`: Pygments' formatters by name: `html`, `terminal`, `terminal256`, `terminal16m`, `latex`, `rtf`, `svg`, `raw`, `text`; and our own `json` and `typst`.
- `Formatter::format_highlighted`: formats what `Lexer::tokens` gives, the same as `format`, faster where it helps (the text formatter copies the code whole).
- `Lexer::filenames`, `Lexer::mimetypes`, `Style::description`, `Formatter::all` and `for_filename`: what `pygmentize -L` lists.
- `rubricator`, a command-line tool with pygmentize's options and output: crate `rubricator-cli`, released with the library.
- Prebuilt, attested binaries of `rubricator` for Linux, macOS and Windows with each GitHub release.
- `Lexer::scores`: the scores of Pygments' analysers for code, for applications that choose by their own thresholds.

### Changed

- Choosing a lexer by file name and code is 10 to 20 times as fast, guessing from code about 3 to 4 times (docs/performance.md).
- Makefiles lex 18 to 19% faster: code spliced between lines (also in sessions and reStructuredText) finds its place in the text without a search.
- Data format 9: the states lexers' own options start in, how they change lists of words and the rules they give (data of 0.6 is not read).

## [0.6.0] - 2026-12-16

All of Pygments' 600 lexers with a name, Pygments' guess of a lexer from the code alone, and faster lexing of Makefiles, PHP, C#, Java and reStructuredText.

### Added

- 78 more of Pygments' lexers: all 600 that have a name are here (two without one are left out, docs/compatibility.md).
- Templates: ASP.NET, Cheetah, ColdFusion, Genshi, Gosu, JSP, Slash, Smarty, SSP, Tea and Treetop (also within HTML, ...), Inform 7 and its templates.
- With callbacks by hand: Arturo, BibTeX, Crystal, Csound, DASM16, fixed-form Fortran, Haxe, HTTP, Maple, PostgreSQL, PL/pgSQL, REBOL, Red.
- Also with callbacks by hand: Snowball, Standard ML, Terraform, TiddlyWiki, UrbiScript, wikitext, XQuery; MIME, e-mail and notmuch.
- Ported from Pygments' Python: Delphi, Portugol, Robot Framework, TNT, literate Haskell, Agda, Cryptol and Idris; by indentation: Sass, Haml, Pug, Scaml, Slim.
- Sessions: DOS, tcsh, PowerShell, and the consoles of R, Ruby, Elixir, Erlang, Node.js, PsySH, Julia, MATLAB, Dylan, GAP, SQLite and psql.
- Also: program output (`output`, always built), JSON-LD and X++.
- `Lexer::guess`: Pygments' guess of a lexer from the code alone (`guess_lexer`), with Vim modelines and the analysers of all its lexers.
- Token type `Literal.String.Name` (PostgreSQL), which moves the variants of `Token` after it.

### Changed

- On by default also: Terraform, BibTeX and HTTP (docs/design.md says why).
- Data format 8: lexers start where Pygments starts them (data of 0.5 is not read).
- Faster: more rules find their groups from the bounds of the match. Makefiles lex 73% faster, PHP 26%, C# 23%, reStructuredText 22%, Java 17%, Ruby 10%.

## [0.5.0] - 2026-12-13

Smaller downloads and binaries: the data of the lexers not on by default in data crates, near-copies compressed after their base, Huffman codes; and Pygments' choice by file name and code.

### Added

- `Lexer::for_filename_and_code` and `Lexer::guess_for_filename`: Pygments' choice of lexer by file name and code, with its analysers (`analyse_text`) of all lexers.

### Changed

- On by default also: PowerShell, Dart, R, Nix, Perl, VB.NET, GDScript and MATLAB (docs/design.md says why); a module's feature also enables its lexers on by default.
- The data of the lexers not on by default is in four crates, `rubricator-data-1` to `-4`, which Cargo downloads only for their features: the library is 1.3 MiB instead of 8.1.
- Near-copies of other lexers (CUDA, Arduino, SWIG, ...) are compressed after their data: all lexers' data is a fifth smaller (the C-like lexers' 2.1 MB to 0.7).
- Data compressed with Huffman codes after LZ77: all lexers' data 9.7 → 7.1 MB; binaries 2.1 → 1.7 MiB by default, 12.8 → 7.7 MiB with all lexers.
- Data format 7: data of 0.4 is not read; data of a near-copy loads only with the lexer it is compressed after built in.
- Decoded data takes a fifth less memory; lexers compressed after another's data take longer to decode, once (HTML 0.3 → 1.3 ms).
- `lexers-templates` and `lexers-parsers` enable `perl` instead of `lexers-perl` (Perl is on by default), so no longer Raku.

## [0.4.0] - 2026-12-12

522 lexers: 51 more of Pygments' lexers, among them those whose Python code changes their tokens or matches by hand, and a third of the memory while lexing.

### Added

- 51 more of Pygments' lexers (Objective-C, CUDA, Elixir, Common Lisp, Scheme, Lasso, Vim script, XSLT, Luau, Modula-2, ERB, MATLAB, LilyPond, Evoque, Raku, ...): 522 in all.

### Changed

- Lexers that only change token types by lists of words (C, C++, PHP, Swift) do so as data, not Rust; data format 5, so data of 0.3 is not read.
- A token takes 8 bytes instead of 24: lexing takes about a third of the memory it took (2 bytes per byte of code in the median, 6 before).
- Speed is within a few percent of 0.3's; YAML lexes about 10% faster, Ruby about 5% slower.

## [0.3.0] - 2026-12-12

471 lexers: 223 more of Pygments' lexers, and lexing that stays linear where lookaheads are tested at each character.

### Added

- 223 more of Pygments' lexers (APL, J, BQN, Pony, Hare, QML, Typst, Turtle, Mason, Myghty, ...), behind their modules' features: 471 in all.

### Changed

- Short code gets a larger budget of steps (16,384 plus 64 per byte), so that short snippets with slow rules give Pygments' tokens.

### Fixed

- Lookaheads tested at each character of a token no longer take quadratic time: they stop once the budget of steps is used up.
- Where the budget of steps runs out while a match's groups are found, the match is plain text, as is the rest; its text was missing from the tokens.

## [0.2.0] - 2026-12-11

248 lexers: 200 more of Pygments' lexers, behind features per module of Pygments, and lexers as compact data that can also be loaded at run time.

### Added

- 200 more of Pygments' lexers (Haskell, Scala, Perl, PowerShell, assembly, SQL dialects, ...), behind a feature per module of Pygments; `all` enables every lexer.
- `LoadedLexer::from_bytes` loads a lexer at run time from its data (`generated/NAME.bin`), checked, so that builds can leave lexers out.

### Changed

- Faster lexing: tighter automaton loop, start states and rule tokens from tables (Python, Go, TeX, Rust about 15 to 25% faster).
- C, C++, Lua, PHP and Swift look up their lists of names in hash tables built when compiling (C about 20% faster).
- Groups of short matches are found by bounded backtracking, and optional groups from the match's bounds (Markdown, C, Makefiles faster).
- Ruby tests its lookbehinds for regular expression literals only where a `/` follows: about 3.5 times as fast.
- Lexers are compressed data, decoded when first used: builds take 2 s instead of 16, binaries a quarter of the size; JavaScript, Lua and YAML 6 to 15% slower.
- `Token` has the token types that the new lexers make up; long class names leave out `token`, as docutils does.

## [0.1.0] - 2026-12-09

The first release: 48 of Pygments' lexers (languages, sessions and templates), generated from Pygments 2.21's grammars, which give Pygments' tokens.

### Added

- Token types of Pygments with their short and long class names; `Lexer::by_name` and `is_pygments_name` know Pygments' names of lexers.
- Lexers generated from Pygments 2.21's grammars, which give Pygments' tokens in time linear in the length of the code: Python and TeX/LaTeX.
- Lexers for C, C++, C#, Go, Java, Kotlin, Groovy, Rust, Swift, Zig, Lua, PHP, Ruby, SQL, bash, CMake, Makefiles and Dockerfiles.
- Lexers for JavaScript, TypeScript, JSX, HTML, CSS, XML, JSON, YAML, Markdown, reStructuredText, INI, TOML, gettext catalogs and diff.
- Bazel's Starlark, through the Python lexer, as in Pygments.
- Lexers for Django/Jinja and Handlebars templates, alone and in HTML, CSS, JavaScript, XML, YAML and SQL (`html+django`, ...).
- Lexers for shell sessions (`console`), Python console sessions (`pycon`) and Python tracebacks (`pytb`).
- `Lexer::for_filename` and `Lexer::for_mimetype` pick the lexer Pygments picks for a file name (without looking at the code) or a MIME type.
- A Cargo feature per lexer, all on by default; `Lexer::all`, `Lexer::name` and `Lexer::aliases`.

[Unreleased]: https://github.com/eseifert/rubricator/compare/v0.8.0...HEAD
[0.8.0]: https://github.com/eseifert/rubricator/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/eseifert/rubricator/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/eseifert/rubricator/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/eseifert/rubricator/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/eseifert/rubricator/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/eseifert/rubricator/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/eseifert/rubricator/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/eseifert/rubricator/releases/tag/v0.1.0
