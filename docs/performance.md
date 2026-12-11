# Performance

rubricator's lexers run as automata over tables: per state of a lexer, one pass over the characters finds the rule that Pygments' regular expressions would match, with no backtracking (but for the few rules Pygments needs it for, which a budget bounds). Time is linear in the length of the code on any input. [architecture.md](architecture.md) explains where the time goes.

## By language, compared with Pygments

On one core of an AMD Ryzen 7 4800H (Linux; it runs at about 2.1 GHz under this load), with whole files in memory. rubricator: the fastest of five rounds over the whole corpus, going through all tokens; Pygments 2.21 (Python 3.14): the first 4 MiB of the corpus, once, through `pygments.lex`. Measured in December 2026 for version 0.2.

| Language | Corpus | rubricator | Pygments 2.21 | Ratio |
|---|---|---:|---:|---:|
| Python | CPython 3.14 standard library | 96.7 MiB/s | 0.39 MiB/s | 248× |
| Go | Go 1.27 standard library | 107.2 MiB/s | 0.58 MiB/s | 185× |
| Rust | 4,000 files of crates from crates.io | 104.8 MiB/s | 0.58 MiB/s | 181× |
| C | Linux 7.3 sources | 55.5 MiB/s | 0.37 MiB/s | 150× |
| C++ | Boost 1.91 (json, filesystem, regex, asio) | 63.1 MiB/s | 0.41 MiB/s | 154× |
| JavaScript | npm and its dependencies | 70.8 MiB/s | 0.50 MiB/s | 142× |
| Ruby | Ruby 3.3 standard library and gems | 66.9 MiB/s | 0.31 MiB/s | 216× |
| Lua | Lua files of nmap, WirePlumber and TeX Live | 82.9 MiB/s | 1.08 MiB/s | 77× |
| TeX/LaTeX | TeX Live and other .tex files | 159.7 MiB/s | 1.84 MiB/s | 87× |
| reStructuredText | CMake and Linux documentation | 67.6 MiB/s | 1.28 MiB/s | 53× |
| YAML | YAML files of MLT and libcamera | 44.4 MiB/s | 0.81 MiB/s | 55× |
| Makefile | Linux Makefiles | 23.5 MiB/s | 0.77 MiB/s | 31× |
| Perl | Perl 5 modules | 108.8 MiB/s | 0.54 MiB/s | 201× |
| Fortran | Fortran 90 files of GCC and others | 107.4 MiB/s | 0.71 MiB/s | 151× |
| R | R files of R's own packages | 97.6 MiB/s | 0.82 MiB/s | 119× |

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
| rubricator (tokens) | 103 MiB/s | 177 MiB/s |
| tree-sitter 0.25, parsing only | 4.2 MiB/s | 0.7 MiB/s |
| tree-sitter-highlight 0.25 | 2.5 MiB/s | no query |
| syntect 5.3 (Oniguruma), scopes only | 0.6 MiB/s | 1.9 MiB/s |
| syntect 5.3 (Oniguruma), styles | 0.4 MiB/s | 1.1 MiB/s |
| Pygments 2.21 | 0.39 MiB/s | 1.8 MiB/s |

- rubricator is 25 to 250 times as fast as tree-sitter's parser alone and 90 to 270 times as fast as syntect.
- tree-sitter builds a whole syntax tree and can parse again after an edit, which rubricator does not: the comparison is for highlighting whole files.
- tree-sitter's LaTeX grammar (`codebook-tree-sitter-latex`) has no highlight query, so only its parsing is measured.

## Reproducing

```sh
# rubricator on a list of files (one path per line)
cargo run --release --example speed -- python 5 < files.txt
# Pygments on the same files
python3 -I bench/pygments_speed.py python 4 < files.txt
# the table above, for a list of corpora (see the script)
bench/by_language.sh corpora.tsv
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
| Memory while lexing | at most 25 bytes per byte of code, 120 for lexers that delegate (templates within other languages, ANTLR, Ragel), which keep the language lexer's tokens and a copy of the code for the other | `css+django`, `antlr-cpp` on unclosed openers |
| Decoded data | 64 KiB per lexer in the median, at most 3.2 MiB (Batch); 64 MiB with all 471 decoded; decoding takes at most 13 ms, once | |

Most lexers lex real code at 40 to 200 MiB/s (median 114 MiB/s). Mason and Myghty templates run at about 1.5 MiB/s: rules of Pygments' Mason and Myghty lexers take cubic time on `<%name>` blocks, and rubricator spends its whole budget on them.
