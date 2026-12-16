# rubricator design

The design in short. [architecture.md](architecture.md) explains it at length; [format.md](format.md) describes the data of a lexer.

## Goal

A syntax highlighter that splits code into tokens exactly as Pygments' lexers do:

| Goal | Meaning |
|---|---|
| Pygments' tokens | identical, for every input |
| Speed | at least a hundred times as fast as Pygments, on one core |
| Safety | time linear in the length of the code on any input; no panics; no `unsafe` code |
| No run-time dependencies | no regular expression engine, nothing to install |

Tools can then highlight code as Pygments (and docutils and Sphinx with it) does, use Pygments' style sheets, and highlight untrusted code. The first user is [rstx](https://github.com/eseifert/rstx), a reStructuredText toolkit.

## Architecture

Pygments' lexers are, mostly, tables of states with ordered rules: a regular expression, the token types of its match or of its groups, and changes of the stack of states. rubricator compiles these tables into data that its library runs.

```mermaid
flowchart LR
    PY["Pygments<br/>(pinned version)"] -->|"snapshot.py"| SN["Snapshots<br/>grammars/NAME.toml"]
    OV["Overrides<br/>grammars/NAME.override.toml"] --> GEN
    SN --> GEN["Generator<br/>rubricator-gen"]
    GEN --> BIN["Data<br/>generated/NAME.bin"]
    BIN --> LIB["Library<br/>rubricator"]
    CU["Hand-written parts<br/>src/custom"] --> LIB
    FILE["Data from a file"] -.->|"LoadedLexer::from_bytes"| LIB
```

| Part | What it does |
|---|---|
| **Snapshots** | a script writes each lexer's processed rules (includes expanded, `words()` as expressions, combined states made) to `grammars/NAME.toml`; a Pygments update shows as a diff of rules |
| **Overrides** | written by hand where a lexer's Python code does more than its rules: changes of token types by lists of words (as data), or Rust code (`src/custom`) for filters of tokens, callbacks with their context, or whole lexers, and ask the snapshot for the words and patterns that code uses |
| **Generator** | parses each pattern as Python's `re` does, builds one automaton per state that finds the rule and match Python's backtracking finds, and writes each lexer as compact data |
| **Library** | decodes a lexer's data when it is first used, runs it with one interpreter of Pygments' `RegexLexer`, gives the tokens as Pygments does or joined as docutils does, and finds lexers by Pygments' names, file names and MIME types |

### The generator

```mermaid
flowchart TD
    P["Patterns of a state"] --> PA["Parse as Python's re<br/>(syntax, flags, classes, case)"]
    PA --> NFA["Automaton with threads<br/>in the order re tries them"]
    NFA --> DFA["Deterministic automaton<br/>(first rule that matches wins)"]
    DFA --> MIN["Classes of characters,<br/>equivalent states merged"]
    MIN --> TAB["Tables"]
    DFA -.->|"rule too large or<br/>with backreferences"| GATE["Gate: a backtracking<br/>matcher checks the rule"]
    TAB --> DATA["Data of the lexer"]
    GATE --> DATA
```

The automaton of a state tries alternatives, repeats and rules in the order Python's `re` tries them, and knows a match one character late, so that it finds Python's match while reading the text once, without backtracking. Lookarounds become tests made where the automaton needs them: a character before or after is part of the automaton, a few short sequences are tested directly, and longer lookarounds get automata of their own. Rules with backreferences (Rust's raw strings, here-documents) and rules whose automaton would grow too large (C's function definitions) are *gates*, which a backtracking matcher checks within the budget of steps.

Groups (`bygroups`) are found after the match: from its bounds where the rule allows it, else by backtracking over the rule alone (never a step at a position twice), or by a Pike VM for long matches. The tables give each state a row, shared with an exception where rows differ in one character (which keeps keyword lists small), and dense rows to the states that run most. Where Pygments' rules make the automaton do needless work, the generator rewrites them without changing the result: states that `default` would leave at once are not entered, and lookbehinds followed by a short pattern are tested only where that pattern matches.

### The library

```mermaid
flowchart LR
    H["highlight(code)"] --> PR["Prepare the text<br/>as Pygments does"]
    PR --> DEC{"Lexer decoded?"}
    DEC -->|"no, first use"| D["Decompress, decode, check"]
    DEC -->|"yes"| I
    D --> I["Interpreter: per token,<br/>the state's automaton, then the rule's action"]
    I --> J["Join adjacent tokens<br/>as docutils does"]
```

| Kind of lexer | How it runs |
|---|---|
| Data (most) | the interpreter over its states |
| Hand-written (JSON, Makefile, sessions) | Rust code, with patterns from data |
| Delegating (templates in HTML, ...) | two lexers, tokens spliced as Pygments' `do_insertions` does |
| Text | the whole text as one token |

## Verification

```mermaid
flowchart LR
    PY["Pinned Pygments"] --> FX["Fixtures: samples, real files,<br/>snippets of corner cases"]
    PY --> CO["Corpora of real code<br/>(outside CI)"]
    FX --> CI["CI: tokens identical"]
    CO --> DIFF["Differential check"]
```

Every lexer is checked against Pygments. The expected tokens of its fixtures (sample files, real code and snippets of its corner cases) are generated with the pinned Pygments and committed, as Pygments' `get_tokens` gives them, and CI checks that regenerating them changes nothing and that rubricator's tokens are identical, both as Pygments gives them and joined as docutils joins them. Large corpora of real code (CPython, Go, Linux, ...) are compared token for token before changes that could affect the tokens. Hostile input checks linear time for every lexer, and fuzzing covers highlighting, lookups, hand-written parts and the loading of data.

## Performance and safety

One tight loop runs the automata. It skips runs of characters that keep a state where it is (identifiers, strings, comments) in one pass, records matches one character late instead of testing what follows, and stops on states that lead nowhere; while a state stays, its automaton runs again and again. The targets are at least 75 MiB/s for mainstream languages in the first release (at least 40 times as fast as Pygments) and 100 to 200 MiB/s later ([performance.md](performance.md)).

Safety comes from a few rules that hold everywhere:

- **Linear time:** the automata and matchers count their steps; past a budget of 64 steps per byte of code plus 16,384, the rest of the code is one plain token; lookarounds stop too once it is used up.
- **No panics:** every access to the tables is checked, and clippy forbids indexing and `unwrap` in library code.
- **Bounded recursion:** nested lexing (`using`) has a depth limit.
- **Untrusted data:** decoding checks the format, the names and the absence of loops, and limits memory.
- **Memory:** no allocation per token beyond the token list (and the token lists of lexers that delegate): linear in the length of the code ([performance.md](performance.md#under-hostile-input) has the bounds).

## Lexers on by default

The lexers on by default are those most users need, so that they need no feature: the languages developers use most, and the formats that documentation shows most. Each costs its data in every build that keeps the defaults (most 10 to 40 KiB; C and C++ about 240 KiB each), so the set stays within about 2.5 MiB of data. Four criteria, reviewed for 0.5 (the 48 of 0.1 were picked by what rstx and a forge need):

1. Use: the languages that developers used for extensive work in the past year ([Stack Overflow developer survey 2026](https://survey.stackoverflow.co/2026/technology/data/languages), 14,099 respondents), down to about 3.5%; GitHub's Octoverse 2026 ranks TypeScript, Python and JavaScript first.
2. Documentation: the languages of code blocks in a sample of 16 documentation sets (CPython, Django, NumPy, scikit-learn, Sphinx, Linux, Ansible, CMake, Kubernetes, MDN, the Rust book, Docker, VS Code, FastAPI, Material for MkDocs, HashiCorp) and the READMEs of the 300 most-starred repositories on GitHub (`bench/code_blocks.sh`).
3. What rstx and a forge highlight.
4. A lexer stays a default once it is one: removing it would break builds that rely on it.

| Lexers | Why |
|---|---|
| JavaScript, SQL, HTML, CSS, Python, Bash, TypeScript, Java, C#, PowerShell, C++, C, Rust, PHP, Go, Kotlin, Lua | the most used languages: 62% (JavaScript) to 9% (Lua) of developers |
| Swift, Ruby, Dart, S (R), Nix, GDScript, VB.net, Groovy, Perl, Matlab | used by 6% (Swift) to 3.6% (MATLAB) of developers |
| Bash Session, Python console session, Python Traceback, Text only | sessions and output: shell sessions in 12 of the 16 documentation sets, plain text in 10 |
| YAML, JSON, TOML, INI, XML, Docker, Diff | configuration and data formats: YAML in 10 of the 16 documentation sets, JSON in 8, TOML and INI in 6 |
| reStructuredText, Markdown, TeX | the formats documentation is written in (Markdown in 7 of the 16 sets), and the math in it |
| CMake, Makefile, Base Makefile | build files: CMake's documentation, and Makefiles in a forge's repositories |
| Django/Jinja and with HTML, CSS, JavaScript, XML, YAML and SQL; Handlebars and with HTML; JSX | templates and components in web projects and configuration (Jinja in Ansible's and Django's documentation) |
| Zig, Gettext Catalog | what rstx and its forge highlight (Zig is used by 2.8% of developers) |
| Terraform (HCL), BibTeX, HTTP | in the documentation sample, and on by default since they came in 0.6 (BibTeX for citations in 16 of the 300 READMEs, HTTP in APIs' documentation) |

Assembly (7.2% of developers) is several languages (NASM, GAS, ...), none of them a clear default.

## Choosing by file name and code

Pygments chooses among the lexers whose file name patterns match a name (C, C++, Objective-C, ... for `*.h`) by their analysers (`analyse_text`): small Python functions that score how much a text looks like their language, mostly by regular expressions and substrings. rubricator has them by hand (`src/analyse`), on a text as Python sees it (code points, Python's whitespace and `isalnum`), with Python's arithmetic in Python's order, so that the scores are the same floats and ties go the same way. Their regular expressions are data like the lexers' (`grammars/analysers.toml`, taken from the source of the analysers by `scripts/snapshot_analysers.py`), compiled to searches that take one pass over the text, run only on texts that contain the text every match has (the generator finds it in the pattern). The analysers of all of Pygments' lexers are always built (61 KB of data): a choice must not change with the features, and it gives none where Pygments' choice is a lexer the build lacks.

## Data crates

Cargo downloads and unpacks a whole crate, whatever its features build, and crates.io takes crates of at most 10 MB. With all lexers in one crate, every user downloaded 8.1 MiB (0.4.0) for the 1.5 MiB of data that the lexers on by default use, and the crate neared the limit. So the library keeps the data of the lexers on by default, and the data of the others is in data crates, `rubricator-data-1` to `rubricator-data-4`; the features of the modules (`lexers-*`) enable them as optional dependencies.

```mermaid
flowchart LR
    APP["A build"] --> CORE["rubricator<br/>engine, hand-written parts,<br/>data of the lexers on by default"]
    CORE -.->|"lexers-ada, ..."| D1["rubricator-data-1<br/>modules a to c"]
    CORE -.->|"lexers-d, ..."| D2["rubricator-data-2<br/>modules d to j"]
    CORE -.->|"lexers-lisp, ..."| D3["rubricator-data-3<br/>modules k to o"]
    CORE -.->|"lexers-perl, ..."| D4["rubricator-data-4<br/>modules p to z"]
```

- A data crate holds the modules of Pygments by the first letter of their name, so that a module is never split; each is about 1.2 to 1.8 MiB compressed, which leaves room for the lexers still to come. Its items are statics of the bytes (`pub static ABAP: &[u8]`), which the library's `generated/mod.rs` names; the linker drops those a build does not use, so binaries are as large as with one crate.
- Cargo leaves an optional dependency that no feature enables out of `Cargo.lock` and does not download it, as long as only `dep:` names it: a feature of the dependency (`rubricator-data-1?/...`) would put it into every user's `Cargo.lock` and download it. The library has no such features.
- The data's format changes with the library, so the library requires exactly its own version of the data crates (`=X.Y.Z`), and they are released together (`release.yml` publishes the data crates first). The command-line tool (`rubricator-cli`) is released with them, last, and requires exactly the library's version, so that one version number names one build of everything. They have no API to speak of: their items change with every version.
- The data that lexers in different modules have in common (the near-copies of C++: CUDA, Arduino, ...) comes from lexers on by default, so splitting by module keeps it within one crate or the library.

## Decisions

| Decision | Choice |
|---|---|
| Name | rubricator |
| Crates | `rubricator` (the library), `rubricator-data-1` to `-4` (the data of the lexers not on by default, [why](#data-crates)), `rubricator-gen` (the generator, not published) |
| Form of the lexers | generated data (0.1 had them as Rust tables, before that as Rust code); the library compiles in seconds and is a quarter of the size ([why](architecture.md#from-compiled-tables-to-data)) |
| Source of the lexers | Pygments' grammars, through committed snapshots and override files (TOML, patterns as literal strings) |
| Lexers in a build | embedded, decoded when first used; mainstream languages on by default, each behind a feature of its own, the others behind a feature per module of Pygments (crates.io allows 300 features); others can be loaded at run time from data of the same version, which may name only hand-written parts and lexers built in; near-copies of a lexer are compressed after its data ([format](format.md#compression)) |
| Scope | tokens first; 1.0 is to replace Pygments: formatters, a `pygmentize`-like tool, a C API and bindings |
| First languages | those rstx needs and a forge sees constantly: C, C++, C#, Go, Java, Kotlin, Groovy, JavaScript, TypeScript, JSX, Lua, PHP, Python (with sessions and tracebacks), Ruby, Rust, Swift, Zig, shell (with sessions), SQL, reStructuredText, Markdown, TeX, HTML, CSS, XML, INI, TOML, YAML, JSON, Dockerfile, Makefile, CMake, diff, gettext, Django/Jinja and Handlebars templates; since 0.5 the lexers on by default follow [criteria](#lexers-on-by-default) |
| License | `MIT OR Apache-2.0`; `BSD-2-Clause` for what is generated from Pygments |
| Toolchain | edition 2024, MSRV 1.94, `unsafe` forbidden |
