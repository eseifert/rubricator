# rubricator design

## Goal

A syntax highlighter that splits code into tokens exactly as Pygments' lexers do, at least a hundred times as fast, with time linear in the length of the code on any input, no `unsafe` code and no run-time dependencies. Tools can then highlight code as Pygments does (and as docutils and Sphinx do with it), use Pygments' style sheets, and highlight untrusted code safely. The first user is [rstx](https://github.com/eseifert/rstx), a reStructuredText toolkit, whose `code` directive and role highlight code as docutils does with Pygments.

## Architecture

Pygments' lexers are, mostly, tables of states with ordered rules: a regular expression, the token types of the match or of its groups, and changes of the state stack. rubricator compiles these tables to Rust:

1. **Snapshots.** A script imports Pygments (the version the project pins) and writes each lexer's processed rules (includes expanded, `words()` turned into expressions, combined states made) into a committed grammar file (`grammars/NAME.toml`), with the patterns as Pygments has them. A Pygments update then shows up as a diff of rules.
2. **Overrides.** A lexer whose Python code does more than its rules gets an override file next to its snapshot (`grammars/NAME.override.toml`, written by hand) that names hand-written Rust (`src/custom`) for it: a filter of the tokens (C's types, PHP's builtins), callbacks (reStructuredText's code blocks, YAML's indentation, Ruby's heredocs) with the context an `ExtendedRegexLexer` shares between them, or a whole lexer where Pygments' is Python code (JSON, Makefile, shell sessions); and asks the snapshot for the lists of words and the regular expressions that this Python code uses, which the generator compiles too. `DelegatingLexer`s (templates in HTML, Python console sessions) are spliced as Pygments' `do_insertions` does.
3. **Generator.** `rubricator-gen` (Rust, not published) parses each pattern as Python's `re` does (its syntax, flags and character classes; ignoring case with the classes of characters `re` matches with each other), builds one automaton per state over all its rules, in which the first rule that matches wins and each rule matches what Python's backtracking matches (alternatives and repeats in the order `re` tries them), and makes it deterministic. Assertions and lookarounds, anywhere in a pattern, become tests of the text at the position, made where the automaton needs them; lookarounds longer than a character get automata of their own. Rules with backreferences (Rust's raw strings, heredocs), and the largest rules of a state whose automaton would grow too large (C's function definitions), are gates in the automaton (their start), which a backtracking matcher checks as Python's `re` would match them, within the budget of steps. Characters are grouped into classes that no pattern of the state tells apart, and equivalent states are merged. The automata are written out as tables that a small loop in the library runs: each state has the row of a shared table plus at most one exception, which keeps keyword lists small (code with a `match` arm per state took minutes to compile, the tables take seconds). Groups (`bygroups`) are found after the automaton has found the rule and the end of its match: from the bounds of the match where the rule is a sequence of pieces of fixed width and runs of characters, else by backtracking over the rule alone that never tries a step at a position twice (for short matches), or by a Pike VM that stops as soon as the remaining groups can only end where the match ends. Neither the generator nor the generated code needs a regular expression crate.
4. **Library.** The `rubricator` crate holds the token types (with Pygments' long and short class names), the generated lexers (each behind a Cargo feature), lookup by Pygments' names and aliases, and the preparation of the input as Pygments does it (line ends, blank lines at the ends).

## Verification

Every lexer is checked against Pygments: tokens identical for sample files and real source code of its language, and for snippets made of the language's corner cases. The expected tokens are generated with the pinned Pygments and committed; CI checks that regenerating them changes nothing.

## Performance and safety

- Target: at least 75 MiB/s for mainstream languages on one core in the first release (at least 40 times as fast as Pygments), 100 to 200 MiB/s later. The lexers' tables are run by one loop (`engine::run`) that skips runs of characters that keep a state where it is (identifiers, text, comments, string contents) in a tight pass, records a match one character late instead of testing what follows, and stops on the states that lead nowhere; rules with groups mostly get them from where their match starts and ends.
- Linear time: the generated code counts the steps of its automata; past a budget proportional to the input, the rest of the code is one plain token.
- No allocation per token beyond the token list; no panics on any input; no recursion without a bound (nested lexing of an embedded language has a depth limit).

## Decisions

- Name: rubricator. Crates: `rubricator` (the library) and `rubricator-gen` (the generator, not published).
- Lexers are generated Rust code; Pygments' grammars are their source, through committed snapshots and override files, both in TOML (regular expressions as literal strings).
- Scope: the first releases provide tokens only. 1.0.0 is to be a full replacement for Pygments: formatters (HTML with Pygments' classes, terminal colours, others), a command-line tool like `pygmentize`, a C API and bindings.
- Grammars are compiled into the library; loading grammars at run time (an interpreting engine as an optional feature) follows when a host needs it.
- The first release covers the languages rstx needs and those a forge sees constantly: C, C++, C#, Go, Java, Kotlin, Groovy, JavaScript, TypeScript, JSX, Lua, PHP, Python (with console sessions and tracebacks), Ruby, Rust, Swift, Zig, shell (with console sessions), SQL, reStructuredText, Markdown, TeX/LaTeX, HTML, CSS, XML, INI, TOML, YAML, JSON, Dockerfile, Makefile, CMake, diff, gettext, and Django/Jinja and Handlebars templates; and the lookup of a lexer by file name and MIME type.
- License: `MIT OR Apache-2.0`, and `BSD-2-Clause` for what is generated from Pygments. Edition 2024, MSRV 1.94, `unsafe` forbidden, as in rstx.
