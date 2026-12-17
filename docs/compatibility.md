# Compatibility with Pygments

rubricator's lexers give the tokens that Pygments' lexers give: the same token types and the same text, for every input. They are generated from the rules of Pygments 2.21.0 (the version the project pins), with hand-written Rust for what Pygments' lexers do in Python code, and checked against Pygments itself.

## What is the same

- **The tokens.** Each token has Pygments' type (`Token.Name.Builtin`, also types that lexers make up, such as YAML's `Literal.Scalar.Plain`), with the short class name of Pygments' HTML formatter (`nb`, `l-Scalar-Plain`) and the long one that docutils writes (`name builtin`).
- **The stream, as Pygments gives it.** `Lexer::tokens` returns what Pygments' `get_tokens` (and `pygments.lex`) yields: the input prepared as below, each token as the lexer yields it (adjacent tokens of the same type apart, empty tokens where a rule matches nothing), and the line end that Pygments adds at the end. Pygments' formatters take this stream.
- **The stream, as docutils gives it.** `Lexer::highlight` returns what docutils' `code_analyzer` makes of `pygments.lex`: the input prepared as Pygments prepares it (byte order mark removed, `\r\n` and `\r` as `\n`, line ends at the start and the end removed and one added), adjacent tokens of the same type joined, and the line end that Pygments added removed from the last token. Empty tokens, which Pygments yields for rules that match nothing, are kept, as docutils keeps them.
- **The options all lexers take.** `Lexer::highlight_with` and `Lexer::tokens_with` prepare the input as Pygments' options `stripnl`, `stripall`, `ensurenl` and `tabsize` say (`Options`), with Python's whitespace for `stripall` and Python's `expandtabs` for `tabsize`; `Options::set` takes them as text as `pygmentize -O` does, with Pygments' checks of the values.
- **The names.** `Lexer::by_name` knows Pygments' names and aliases of each lexer; `Lexer::for_filename` and `Lexer::for_mimetype` pick the lexer that Pygments' `get_lexer_for_filename` (without the code) and `get_lexer_for_mimetype` pick, and give none where that is a lexer rubricator does not have.
- **The choice by file name and code.** `Lexer::for_filename_and_code`, `Lexer::guess_for_filename` and `Lexer::guess` pick the lexer that `get_lexer_for_filename(name, code)`, `guess_lexer_for_filename` and `guess_lexer` (by the code alone, after a Vim modeline) pick, with Pygments' analysers (`analyse_text`) ported: the same scores, as the same floats, for all of Pygments' lexers, whatever rubricator is built with, including Pygments' slips (ANTLR's analysers and those declared with `self` always score 0).
- **The quirks.** Where Pygments' lexers behave oddly, rubricator does the same, so that the tokens stay Pygments' (for example, a shell here-document ends at the first occurrence of its name, even within a line).

## How it is checked

- **Fixtures in CI**: for the languages on by default, a sample file and 200 snippets made of each language's corner cases; for the other lexers, 40 snippets made from their grammars (strings that their patterns match, and the literal strings in them); each with the tokens that the pinned Pygments gives for them. CI generates them again with Pygments and fails if anything changes, and so for the snapshots of Pygments' grammars and the generated lexers.
- **Analysers in CI**: every analyser's score for 7,167 texts (the sample files and some snippets of the fixtures, strings that the analysers' patterns match, the strings of their source, alone and among other text) is Pygments', and so is the choice for 533 pairs of a file name that several lexers have a pattern for and a text (`tests/analysers.json`, from `scripts/gen_cases.py`); every analyser stays linear on hostile input.
- **Options in CI**: a snippet of each lexer with blank lines, spaces and tabs around it and a `\r\n` in it, with the options all lexers take set otherwise in five ways (2,959 cases), and the sample files, 40 snippets and a text with what they change of the lexers with own options that rubricator takes, with these set otherwise (1,622 cases; `tests/options.json`); the fuzz target `highlight` checks the text of the tokens with random options.
- **Styles in CI**: every style of Pygments as it resolves it (the style of each token type it has, `style_for_token`), and its style sheet as `HtmlFormatter.get_style_defs('.highlight')` and `LatexFormatter.get_style_defs()` write it, byte for byte; for two styles also with other selectors and the options `cssclass`, `classprefix` and `nobackground` (134 style sheets; `tests/styles.json`).
- **HTML in CI**: Python, C and HTML code (the first lines of the sample files, and texts with what HTML escapes, blank lines and no final line end), with 23 sets of the HTML formatter's options, as Pygments' `highlight(code, lexer, HtmlFormatter(...))` writes them, byte for byte (184 cases; `tests/html.json`), and so for the LaTeX, RTF, SVG and terminal formatters, `raw` and `text` (331 cases with their options, among them texts with every kind of line end, control characters and errors; `tests/formatters.json`); the fuzz target `html` checks that the HTML of any code, with hostile values of the options that Pygments escapes, has only well-formed tags with escaped attribute values and escaped text that is the code, and runs the other formatters on the same code.
- **Corpora outside CI**: whole projects of real code, each file compared token for token with Pygments' output.

For 0.3, on the corpora that [performance.md](performance.md#corpora) measures speed on: public projects at pinned versions, which `bench/corpora.sh` fetches (the directories and patterns of their files are listed there), each file that is valid UTF-8:

| Language | Corpus | Files identical to Pygments |
|---|---|---:|
| Python | CPython 3.14.11 standard library | 1,872 of 1,872 |
| Go | Go 1.27.5 standard library (net, crypto, go) | 1,297 of 1,297 |
| Rust | Rust 1.100.1 standard library (core, alloc, std) | 1,082 of 1,082 |
| C | Linux 7.3 (kernel, mm, lib, fs/ext4) | 1,654 of 1,654 |
| C++ | Boost 1.93 (JSON, Filesystem, Regex; headers and sources) | 210 of 210 |
| JavaScript | npm 11.21.3 and its dependencies | 1,136 of 1,136 |
| TypeScript | Vue 3.5.47 (core packages) | 455 of 455 |
| Java | JDK 25.0.5 (java.base, java.sql, java.awt) | 3,540 of 3,540 |
| C# | ASP.NET Core 10.0.16 (Mvc, Http, Servers) | 4,611 of 4,611 |
| Kotlin | kotlinx.coroutines 1.11.0 | 1,039 of 1,039 |
| Swift | SwiftNIO 2.106.0 | 483 of 483 |
| PHP | Laravel framework 12.77.0 | 1,562 of 1,562 |
| Ruby | Ruby 3.4.13 standard library | 869 of 869 |
| Perl | Perl 5.44.0 modules (cpan, dist, lib) | 886 of 886 |
| Lua | Neovim 0.13.0 Lua runtime | 167 of 167 |
| Zig | Zig 0.15.2 standard library | 540 of 540 |
| Groovy | Spock 2.5 | 609 of 609 |
| Fortran | GCC 16.2.0 Fortran tests (`gfortran.dg`) | 7,202 of 7,202 |
| R | R 4.6.2 base packages | 844 of 844 |
| TeX/LaTeX | PGF/TikZ 3.1.12 | 221 of 221 |
| reStructuredText | CMake 4.5.1 documentation | 2,493 of 2,493 |
| YAML | MLT 7.42.0 module descriptions | 200 of 200 |
| Makefile | Linux 7.3 Makefiles | 3,214 of 3,214 |
| All lexers that Pygments has example files for (395, among them 356 of those not on by default) | Pygments 2.21.0's own example files (`tests/examplefiles` of its source) | 595 of 596 |

For 0.1 and 0.2, on files at hand, which were not pinned: projects (rules_python, Jinja and Django templates, the documentation of CPython and docutils) and files of the developer's Linux system (Gentoo, under `/usr`: configuration, data and markup files, scripts, ebuilds, patches); the shell sessions are Pygments' examples and those in CPython's and docutils' documentation:

| Language | Corpus | Files identical to Pygments |
|---|---|---:|
| Bazel's Starlark (Python lexer) | rules_python | 879 of 879 |
| JSX | JSX files | 362 of 362 |
| bash | shell scripts and ebuilds | 1,432 of 1,432 |
| SQL | SQL files | 1,305 of 1,305 |
| HTML | HTML files | 2,989 of 2,989 |
| CSS | CSS files | 2,995 of 2,995 |
| XML | XML files | 3,000 of 3,000 |
| JSON | JSON files | 2,992 of 2,992 |
| TOML | Cargo manifests and pyproject files | 1,162 of 1,162 |
| INI | INI files | 2,500 of 2,500 |
| CMake | CMake files | 3,000 of 3,000 |
| Dockerfile | Dockerfiles | 138 of 138 |
| gettext | `.po` and `.pot` catalogs | 1,977 of 1,977 |
| diff | patches | 3,015 of 3,015 |
| Django/Jinja, and in HTML, CSS, JavaScript, XML, YAML and SQL | Jinja and Django templates | 964 of 964, with each lexer |
| Handlebars, and in HTML | Handlebars templates | 18 of 18 |
| reStructuredText | CPython and docutils documentation | 720 of 726 |
| Markdown | Markdown files | 2,939 of 2,994 |
| Shell and Python console sessions, Python tracebacks | Pygments' examples, and the sessions in CPython's and docutils' documentation | all |

The reStructuredText and Markdown files that differ have code blocks in languages that rubricator had no lexer for then, and the example file that differs is Myghty's, which exhausts the budget of steps (see below). The tools to compare a corpus with Pygments are described in [CONTRIBUTING.md](../CONTRIBUTING.md).

## Where rubricator differs

- **Languages.** rubricator has the lexers listed in [lexers.md](lexers.md): all of Pygments' lexers that have a name (600). Two more of Pygments' lexers are left out by design: `RawTokenLexer`, which reads back the token dumps of Pygments' `RawTokenFormatter`, with token types made up by any name and Python's escapes of strings (a formatter of such dumps may come with the formatters), and `JsonBareObjectLexer`, which Pygments deprecates: it is the JSON lexer, has no name, file name or MIME type, and so is found by no lookup. Code blocks in Markdown and reStructuredText (and the like in other lexers: Arturo's strings annotated with a language, the bodies of e-mails and HTTP messages) are highlighted only in the languages built; Pygments highlights them in all of its own, so such blocks differ.
- **Hostile input.** On input that would make Pygments' regular expressions look far ahead again and again (where Pygments slows down to quadratic time or worse), rubricator stops after a budget of steps proportional to the length of the code and gives the rest as plain text. Real code stays far within the budget, except Myghty templates: a rule of Pygments' Myghty lexer takes cubic time on every `<%name>` block (its backreference refers to the wrong group, so it never matches), and a template of a few kilobytes exhausts the budget.
- **Text that Pygments loses, repeats or reorders.** Some of Pygments' lexers lose, repeat or reorder text in rare cases; rubricator keeps the text as it is there. Inform 6 drops the tokens it holds back after `in` when another `in` follows a variable (`[ f x in in;` loses ` in`), and Shen yields the last token again when the code ends in a declaration (`(define` ends in three line ends). TiddlyWiki loses the closing backticks of a code block in a language it has no lexer for. Crystal and Terraform lex the lines of a here-document without an end again, after giving them as errors (Ruby's lexer had this fixed). The consoles of R and MATLAB yield a prompt that adds no code (`>` alone on a line, a `???` error) after the output that follows it, and Julia's yields a help or shell prompt before code that is still waiting. Without the option `ensurenl`, the lexers that go through the code line by line (sessions, consoles, literate Haskell and the like) leave out a last line without a line end; rubricator lexes it as a line.
- **Errors and state of Pygments.** Where a Pygments lexer raises an exception, rubricator gives tokens: UrbiScript's blob syntax with a size beyond the end of the text (`\B(9)(ab`) is part of the string, and a MIME boundary that is empty makes no parts. Where a Pygments lexer does not end (wikitext on a `<syntaxhighlight>` whose only `>` ends a comment), the tag has no end. Where a Pygments lexer keeps state from one text to the next (Haxe's open `#if`, Csound's defined opcodes, XQuery's states to go back to, which all their lexers share), rubricator lexes each text as a new process of Pygments would.
- **Tabs.** Robot Framework's lexer sets its option `tabsize` to 2 (whatever the option says), so Pygments gives the text with its tabs as spaces; rubricator gives the tokens the text as it is (the tabs in the tokens of the spaces).
- **Nesting.** TNT's formulas nest up to 996 levels, as Python's limit of recursion allows them through `pygments.lex` (a few more or less elsewhere); Maple's delayed expressions (`'...'`) are lexed within each other up to 32 levels, as `using` is; beyond, their content is plain text (Pygments goes on until Python's limit of recursion).
- **Options.** The lexers take the options all of Pygments' lexers take (`stripnl`, `stripall`, `ensurenl`, `tabsize`; `Options`), checked on a snippet of each lexer with each set otherwise (`tests/options.json`). Of the lexers' own options, those that set where a lexer starts (PHP's `startinline`, Typst's `start`, Lasso's `requiredelimiters`), those that switch names of types and builtins (C's and its kin's `stdlibhighlighting`, `c99highlighting`, `c11highlighting` and `platformhighlighting`, PHP's `funcnamehighlighting`, Lasso's `builtinshighlighting`, SourcePawn's `sourcemod`), those that change lists of builtins (PHP's `disabledmodules`, Lua's `func_name_highlighting` and `disabled_modules`, Luau's `include_luau_builtins`, `include_roblox_builtins`, `additional_builtins` and `disabled_builtins`, Delphi's `turbopascal`, `delphi`, `freepascal` and `units`) and Delphi's `portugol` and those of the hand-written lexers (`handlecodeblocks` of reStructuredText, Markdown and TiddlyWiki, Arturo's `handle_annotateds`, e-mail's `highlight-X-header`, the Python console's `python3`, the literate lexers' `litstyle`, MIME's and e-mail's `Content_Type`, `Multipart-Boundary`, `Content_Transfer_Encoding` and `MIME-max-level`, notmuch's `body_lexer`, C#'s and Nemerle's `unicodelevel`) are taken, checked on the sample files, snippets and a text with what they change of these lexers; they apply where Pygments passes them on (to both lexers of one that delegates, to the lexer of the code in a session, to `using(this)`), not to the lexers of code blocks or of `using` with another lexer. The others are not taken yet: those lexers run with Pygments' defaults (Modula-2's `dialect`, `style` and `treat_stdlib_adts_as_builtins`). Lists given as text are split at spaces, as Pygments splits them, so PHP's modules with a space in their names (`BC Math`) cannot be left out that way. Inform 7's `i6t` needs none: it changes only rules that Inform 7 reaches with a value of its own, so no tokens. With `handlecodeblocks` off, TiddlyWiki's code and style blocks keep their closing markers, which Pygments loses. With `python3` off, the Python console takes Python 2's lexers only if they are built (feature `lexers-python`), else Python 3's; so C# and Nemerle take the rules of `unicodelevel` `none` and `full` only with the feature `lexers-dotnet`, else those of `basic`. Literate Agda ignores `litstyle` (always LaTeX style), where Pygments raises an error. `Options::set` checks the value of a lexer's own option whatever the lexer; Pygments checks it only when it makes a lexer that takes it. `encoding` and `inencoding` apply only to bytes, and rubricator takes text; `filters` names filters, which rubricator does not have yet.
- **HTML.** The HTML formatter writes what Pygments' writes, byte for byte. As Pygments, it escapes the code and the options `cssclass`, `cssstyles`, `filename`, `lineanchors`, `linespans` and `lineseparator`, but writes `title`, `prestyles`, `classprefix` and `cssfile` as they are: they must not come from untrusted input. With `full` and `cssfile`, Pygments writes the style sheet to that file; the library does not write files. A `linenostep` of 0 fails when it is set (Pygments fails when it writes line numbers). `tagsfile` and `tagurlformat` (links to definitions found by ctags) are not taken; the output is text whatever the `encoding` (which only the document's header names).
- **Other formatters.** The LaTeX, RTF, SVG and terminal formatters, `raw` and `text` write what Pygments' write, byte for byte (LaTeX's style definitions too, in the order of Pygments' table of each style). As Pygments', the terminal formatters send the code's own control characters (escapes, carriage returns) to the terminal as they are, so code from an untrusted source can change what a terminal shows; `raw` escapes them, `html` keeps them as text. `json` and `typst` are rubricator's own (a JSON list of each token's type and text; Typst code, which Pygments has no formatter for). `raw`'s `compress` (gzip, bzip2) is not taken; Pygments' `testcase`, BBCode, IRC, groff, Pango and image formatters are not there (yet). A `linenostep` of 0, on which Pygments' HTML, RTF and SVG formatters fail when they number lines, fails when it is set.
- **Command line.** `rubricator` (crate `rubricator-cli`) writes what `pygmentize` writes for the same command line, its output, status and error messages, checked on 36 command lines (`tests/cli.json`, from `python -m pygments`), among them LaTeX with `escapeinside`, for which it lexes as pygmentize's `LatexEmbeddedLexer` does. It has no filters (`-F`) and no custom lexers or formatters (`-x`, Python files); it reads and writes UTF-8 and Latin-1 only; `-L`, `-H` and `-V` use its own words; clap parses its arguments, which differs from Python's `argparse` in rare corner cases.
- **Guessing.** Where several lexers score 1 for a file name and code, `guess_lexer_for_filename` takes the first of a set, which depends on the hashes of Pygments' classes (Ragel's C and C++ lexers for `@LANG: c++`); rubricator takes the best of them by Pygments' order of the others. An analyser's search for a pattern stops at the budget of steps, as lexing does; Pygments' analysers have no patterns that need it.
