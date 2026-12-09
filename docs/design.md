# rubricator design

## Goal

A syntax highlighter that splits code into tokens exactly as Pygments' lexers do, at least a hundred times as fast, with time linear in the length of the code on any input, no `unsafe` code and no run-time dependencies. Tools can then highlight code as Pygments does (and as docutils and Sphinx do with it), use Pygments' style sheets, and highlight untrusted code safely. The first user is [rstx](https://github.com/eseifert/rstx), a reStructuredText toolkit, whose `code` directive and role highlight code as docutils does with Pygments.

## Architecture

Pygments' lexers are, mostly, tables of states with ordered rules: a regular expression, the token types of the match or of its groups, and changes of the state stack. rubricator compiles these tables to Rust:

1. **Snapshots.** A script imports Pygments (the version the project pins) and writes each lexer's processed rules (includes expanded, `words()` turned into expressions, combined states made) into a committed grammar file. A Pygments update then shows up as a diff of rules.
2. **Overrides.** A language whose Pygments lexer cannot be converted as it is gets an override file next to its snapshot that replaces the rules in question, or names a hand-written Rust function for what Pygments does in Python code (Ruby's heredocs, the console session lexers that mix two languages).
3. **Generator.** `rubricator-gen` (Rust, not published) builds an automaton per state over all its rules, in which the first rule that matches wins, as in Pygments, and writes it out as Rust code: loops over bytes with `match` arms. Groups are recorded during the match where a rule can be matched in one pass, and found by a small bounded matcher where not. Keyword lists become `match` statements. Lookarounds become checks of the text around the match. The generator uses `regex-automata` to build the automata; the generated code needs nothing.
4. **Library.** The `rubricator` crate holds the token types (with Pygments' long and short class names), the generated lexers (each behind a Cargo feature), lookup by Pygments' names and aliases, and the preparation of the input as Pygments does it (line ends, blank lines at the ends).

## Verification

Every lexer is checked against Pygments: tokens identical for sample files and real source code of its language, and for snippets made of the language's corner cases. The expected tokens are generated with the pinned Pygments and committed; CI checks that regenerating them changes nothing.

## Performance and safety

- Target: 100 to 200 MiB/s for typical languages on one core.
- Linear time: the generated code counts the steps of its automata; past a budget proportional to the input, the rest of the code is one plain token.
- No allocation per token beyond the token list; no panics on any input; no recursion without a bound (nested lexing of an embedded language has a depth limit).

## Decisions

- Name: rubricator. Crates: `rubricator` (the library) and `rubricator-gen` (the generator, not published).
- Lexers are generated Rust code; Pygments' grammars are their source, through committed snapshots and override files.
- License: `MIT OR Apache-2.0`, and `BSD-2-Clause` for what is generated from Pygments. Edition 2024, MSRV 1.94, `unsafe` forbidden, as in rstx.

## Open decisions

- The scope of the first release: tokens only, or also formatters (HTML with Pygments' classes, terminal colours), a command-line tool, a C API and bindings.
- Whether grammars can also be loaded at run time (an interpreting engine as an optional feature), for hosts that add languages without compiling Rust.
- The languages of the first release, and the format of the snapshots (TOML or JSON).
