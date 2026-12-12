# Performance

rubricator's lexers run as automata over tables: per state of a lexer, one pass over the characters finds the rule that Pygments' regular expressions would match, with no backtracking (but for the few rules Pygments needs it for, which a budget bounds). Time is linear in the length of the code on any input. [architecture.md](architecture.md) explains where the time goes.

## By language, compared with Pygments

On one core of an AMD Ryzen 7 4800H (Linux; it runs at about 2.1 GHz under this load), with whole files in memory. rubricator: the fastest of five rounds over the whole corpus, going through all tokens; Pygments 2.21 (Python 3.14): the first 4 MiB of the corpus, once, through `pygments.lex`. Measured in December 2026 for version 0.3.

| Language | Corpus | rubricator | Pygments 2.21 | Ratio |
|---|---|---:|---:|---:|
| Python | CPython 3.14 standard library | 98.1 MiB/s | 0.39 MiB/s | 252× |
| Go | Go 1.27 standard library | 108.0 MiB/s | 0.58 MiB/s | 186× |
| Rust | 4,000 files of crates from crates.io | 106.8 MiB/s | 0.58 MiB/s | 184× |
| C | Linux 7.3 sources | 56.5 MiB/s | 0.37 MiB/s | 153× |
| C++ | Boost 1.91 (json, filesystem, regex, asio) | 65.6 MiB/s | 0.41 MiB/s | 160× |
| JavaScript | npm and its dependencies | 71.0 MiB/s | 0.50 MiB/s | 142× |
| Ruby | Ruby 3.3 standard library and gems | 70.8 MiB/s | 0.31 MiB/s | 228× |
| Lua | Lua files of nmap, WirePlumber and TeX Live | 83.9 MiB/s | 1.08 MiB/s | 78× |
| TeX/LaTeX | TeX Live and other .tex files | 170.0 MiB/s | 1.84 MiB/s | 92× |
| reStructuredText | CMake and Linux documentation | 70.2 MiB/s | 1.28 MiB/s | 55× |
| YAML | YAML files of MLT and libcamera | 46.0 MiB/s | 0.81 MiB/s | 57× |
| Makefile | Linux Makefiles | 24.0 MiB/s | 0.77 MiB/s | 31× |
| Perl | Perl 5 modules | 111.3 MiB/s | 0.54 MiB/s | 206× |
| Fortran | Fortran 90 files of GCC and others | 107.6 MiB/s | 0.71 MiB/s | 152× |
| R | R files of R's own packages | 95.0 MiB/s | 0.82 MiB/s | 116× |

Perl, Fortran and R are among the lexers that 0.2 added; they give Pygments' tokens on every file of their corpora. Java, TypeScript, C#, Kotlin, Swift, PHP, Zig and Groovy were measured for 0.1 on corpora that were not at hand for 0.2; the 0.1.0 version of this document has their figures (43 to 93 MiB/s then). Against 0.1, most languages got faster, though lexers are now data rather than compiled tables; [architecture.md](architecture.md#from-compiled-tables-to-data) compares the two versions.

The figures vary by language with how the grammar is built:

- lookaheads tested at many positions;
- rules that need the backtracking matcher (C's function definitions, Ruby's here-documents and percent strings);
- lexers that lex parts of the code again (Makefiles, sessions, templates in other languages);
- the size of the tokens (about 5 bytes in Python, 10 in TeX).

## Compared with other highlighters

CPython 3.14's standard library (1,870 files, 35 MiB) and 394 TeX files of TeX Live and others (6.8 MiB), fastest of three rounds (Pygments: from the table above):

| | Python | TeX/LaTeX |
|---|---:|---:|
| rubricator (tokens) | 100 MiB/s | 168 MiB/s |
| tree-sitter 0.25, parsing only | 4.3 MiB/s | 0.7 MiB/s |
| tree-sitter-highlight 0.25 | 2.5 MiB/s | no query |
| syntect 5.3 (Oniguruma), scopes only | 0.6 MiB/s | 1.9 MiB/s |
| syntect 5.3 (Oniguruma), styles | 0.4 MiB/s | 1.1 MiB/s |
| Pygments 2.21 | 0.39 MiB/s | 1.8 MiB/s |

- rubricator is 23 to 240 times as fast as tree-sitter's parser alone and 90 to 260 times as fast as syntect.
- tree-sitter builds a whole syntax tree and can parse again after an edit, which rubricator does not: the comparison is for highlighting whole files.
- tree-sitter's LaTeX grammar (`codebook-tree-sitter-latex`) has no highlight query, so only its parsing is measured.

## Memory and size

Measured for 0.3 on Linux (x86-64, release builds) with `bench/memory_and_size.sh`, which prints the tables below; it is run again before each release.

### Size

| Size | |
|---|---:|
| Data of the lexers (421 files: one per grammar; lexers that only delegate to others have none) | 7.4 MiB (median 11 KiB, largest 440 KiB) |
| Crate, packaged | 8.0 MiB (4.9 MiB compressed) |
| Stripped binary, lexers on by default | 1.8 MiB |
| Stripped binary, all lexers | 8.2 MiB |

The data of each lexer is embedded compressed, so a lexer adds its compressed size to a binary (about 15 KiB on average) and a lexer left out by its feature adds nothing. The binaries are the `speed` example, which reads files and highlights them; most of their size is rubricator. Lexers left out of a build can be loaded at run time from the same data files (`LoadedLexer::from_bytes`).

### Memory at run time

A lexer built in decodes its data when it is first used and keeps it for the rest of the process; a `LoadedLexer` decodes when it is loaded and frees it when dropped. A lexer that delegates decodes both of its lexers (`html+django`: HTML and Django), and the figures below include them; lexers that a rule uses (CSS and JavaScript within HTML) are decoded when such a rule first matches. Lexing allocates the token list (24 bytes per token, reserved for one token per four bytes of code at first), a copy of the code where Pygments' preparation changes it (line ends, a byte order mark), and nothing per token beyond that, except in lexers that delegate: they keep the language lexer's tokens and a copy of the code for the other lexer until they are done.

| Memory | Median | Largest |
|---|---:|---:|
| Decoded data of a lexer | 99 KiB | 3.2 MiB (batch) |
| Time to decode it, once | 0.75 ms | 19.2 ms (batch) |
| While lexing its fixtures, per byte of code | 6 bytes | 81 bytes (javascript+mozpreproc) |
| Tokens per byte of its fixtures | 0.11 | 0.64 (befunge) |
| While lexing hostile input, per byte of code | 26 bytes | 131 bytes (xml+myghty) |

All 471 lexers decoded take 65.8 MiB; the 48 on by default, 11.6 MiB. The figures come from dhat's heap statistics, each lexer in a fresh process: the bytes still allocated after its first use, and the peak of the bytes allocated while it highlights its fixtures (`tests/corpus`, repeated to 1 MiB) or hostile input (39 units such as unclosed openers, each repeated to 64 KiB), per byte of code. Decoding times include loading the embedded data from the binary.

## Reproducing

```sh
# rubricator on a list of files (one path per line)
cargo run --release --example speed -- python 5 < files.txt
# Pygments on the same files
python3 -I bench/pygments_speed.py python 4 < files.txt
# the table above, for a list of corpora (see the script)
bench/by_language.sh corpora.tsv
# sizes and memory, per lexer into a table if given (see the script)
bench/memory_and_size.sh memory.tsv
# the comparison with syntect and tree-sitter (a crate of its own)
cd bench && cargo run --release -- python path/to/Lib py
```

The figures in this document are measured again before each release.

## Under hostile input

On input made to make regular expressions look far ahead again and again (unclosed strings, comments and here-documents, repeated thousands of times), Pygments may slow down to quadratic time. rubricator counts the steps of its automata and, past a budget of 64 steps per byte of code plus 16,384, gives the rest of the code as plain text; a test checks every lexer for linear time on such input.

The bounds below were measured for 0.3 over all 471 lexers: each lexer on 39 units of hostile input (openers that are never closed, lone backslashes, non-ASCII letters and the like), each repeated to 64 KiB, and on Pygments' example files and its fixtures, repeated to 1 MiB.

| Resource | Bound | Where it is reached |
|---|---|---|
| Time | about 1.5 µs per byte of code (0.7 MiB/s), once the budget is used up | rules that scan ahead and fail at every position, on non-ASCII letters (Makefiles, Nix) or unclosed comments |
| Tokens | at most one per byte, two with empty tokens (Racket) | |
| Memory while lexing | at most about 130 bytes per byte of code, in lexers that delegate; 26 in the median ([Memory and size](#memory-and-size)) | `xml+myghty`, `css+django`, `antlr-cpp` on unclosed openers |

Most lexers lex real code at 40 to 200 MiB/s (median 114 MiB/s). Mason and Myghty templates run at about 1.5 MiB/s: rules of Pygments' Mason and Myghty lexers take cubic time on `<%name>` blocks, and rubricator spends its whole budget on them.
