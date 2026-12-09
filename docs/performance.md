# Performance

rubricator's lexers run as automata over tables: per state of a lexer, one pass over the characters finds the rule that Pygments' regular expressions would match, with no backtracking (but for the few rules Pygments needs it for, which a budget bounds). Time is linear in the length of the code on any input.

## By language, compared with Pygments

On one core of an AMD Ryzen 7 4800H (Linux; it runs at about 2.1 GHz under this load), with whole files in memory. rubricator: the fastest of five rounds over the whole corpus, going through all tokens; Pygments 2.21 (Python 3.14): the first 4 MiB of the corpus, once, through `pygments.lex`. Measured in December 2026.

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

The figures vary by language with how the grammar is built: lookaheads tested at many positions, rules that need the backtracking matcher (C's function definitions, Ruby's here-documents and percent strings), lexers that lex parts of the code again (Makefiles, sessions, templates in other languages) and the size of the tokens (about 5 bytes in Python, 10 in TeX).

## Compared with other highlighters

CPython 3.14's standard library (1,870 files, 35 MiB) and 417 TeX files of TeX Live and docutils (8.0 MiB), fastest of three rounds:

| | Python | TeX/LaTeX |
|---|---:|---:|
| rubricator (tokens) | 83 MiB/s | 168 MiB/s |
| tree-sitter 0.25, parsing only | 4.3 MiB/s | 0.7 MiB/s |
| tree-sitter-highlight 0.25 | 2.5 MiB/s | no query |
| syntect 5.3 (Oniguruma), scopes only | 0.6 MiB/s | 1.8 MiB/s |
| syntect 5.3 (Oniguruma), styles | 0.4 MiB/s | 1.1 MiB/s |
| Pygments 2.21 | 0.43 MiB/s | 1.9 MiB/s |

rubricator is 19 to 250 times as fast as tree-sitter's parser alone and 90 to 220 times as fast as syntect. tree-sitter builds a whole syntax tree and can parse again after an edit, which rubricator does not: the comparison is for highlighting whole files. The LaTeX grammar of tree-sitter (`codebook-tree-sitter-latex`) comes without a highlight query, so only its parsing is measured.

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

On input made to make regular expressions look far ahead again and again (unclosed strings, comments and here-documents, repeated thousands of times), Pygments may slow down to quadratic time; rubricator counts the steps of its automata and, past a budget of 64 steps per byte of code, gives the rest of the code as plain text. A test checks every lexer for linear time on such input.
