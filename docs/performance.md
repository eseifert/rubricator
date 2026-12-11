# Performance

- rubricator's lexers run as automata over tables: per state, one pass over the characters finds the rule that Pygments' regular expressions would match.
- No backtracking, but for the few rules Pygments needs it for, which a budget bounds.
- Time is linear in the length of the code on any input.
- [architecture.md](architecture.md) explains where the time goes.

## By language, compared with Pygments

| Setting | |
|---|---|
| Machine | one core of an AMD Ryzen 7 4800H (Linux; about 2.1 GHz under this load), whole files in memory |
| rubricator | the fastest of five rounds over the whole corpus, going through all tokens |
| Pygments 2.21 (Python 3.14) | the first 4 MiB of the corpus, once, through `pygments.lex` |
| When | December 2026, for version 0.1 (lexers as Rust tables; the data of later versions is 0 to 30% slower for some languages) |

| Language | Corpus | rubricator | Pygments 2.21 | Ratio |
|---|---|---:|---:|---:|
| Python | CPython 3.14 standard library | 80.3 MiB/s | 0.42 MiB/s | 191× |
| Go | Go 1.27 standard library | 91.0 MiB/s | 0.51 MiB/s | 178× |
| Rust | 4,000 files of crates from crates.io | 93.6 MiB/s | 0.53 MiB/s | 177× |
| Java | JDK 25 sources (java.base, java.sql, java.awt) | 79.4 MiB/s | 1.02 MiB/s | 78× |
| JavaScript | Node.js 26 (lib, tests, undici) | 79.0 MiB/s | 0.69 MiB/s | 114× |
| TypeScript | Vue 3 (core) | 74.9 MiB/s | 0.45 MiB/s | 166× |
| C | Linux 6.19 (kernel, lib, ext4, include) | 42.7 MiB/s | 0.45 MiB/s | 95× |
| C++ | Boost 1.91 (json, filesystem, regex, asio) | 43.0 MiB/s | 0.38 MiB/s | 113× |
| C# | ASP.NET Core | 43.1 MiB/s | 0.68 MiB/s | 63× |
| Kotlin | kotlinx.coroutines | 90.7 MiB/s | 0.78 MiB/s | 116× |
| Swift | SwiftNIO | 54.8 MiB/s | 0.77 MiB/s | 71× |
| Ruby | RuboCop | 28.1 MiB/s | 0.41 MiB/s | 69× |
| PHP | Laravel framework | 79.5 MiB/s | 1.27 MiB/s | 63× |
| Zig | Zig standard library | 93.3 MiB/s | 0.50 MiB/s | 187× |
| Groovy | Spock | 54.4 MiB/s | 0.81 MiB/s | 67× |
| Lua | Lua files of TeX Live | 90.4 MiB/s | 1.07 MiB/s | 84× |
| TeX/LaTeX | TeX Live and docutils .tex files | 167.4 MiB/s | 1.89 MiB/s | 89× |
| reStructuredText | CPython and docutils documentation | 54.7 MiB/s | 1.40 MiB/s | 39× |

The figures vary by language with how the grammar is built:

- lookaheads tested at many positions;
- rules that need the backtracking matcher (C's function definitions, Ruby's here-documents and percent strings);
- lexers that lex parts of the code again (Makefiles, sessions, templates in other languages);
- the size of the tokens (about 5 bytes in Python, 10 in TeX).

## Compared with other highlighters

CPython 3.14's standard library (1,870 files, 35 MiB) and 417 TeX files of TeX Live and docutils (8.0 MiB), fastest of three rounds:

| | Python | TeX/LaTeX |
|---|---:|---:|
| rubricator (tokens) | 84 MiB/s | 168 MiB/s |
| tree-sitter 0.25, parsing only | 4.2 MiB/s | 0.7 MiB/s |
| tree-sitter-highlight 0.25 | 2.5 MiB/s | no query |
| syntect 5.3 (Oniguruma), scopes only | 0.5 MiB/s | 1.8 MiB/s |
| syntect 5.3 (Oniguruma), styles | 0.4 MiB/s | 1.1 MiB/s |
| Pygments 2.21 | 0.42 MiB/s | 1.9 MiB/s |

- rubricator is 20 to 260 times as fast as tree-sitter's parser alone and 90 to 230 times as fast as syntect.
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

| | Input that makes regular expressions look far ahead again and again (unclosed strings, comments, here-documents, repeated thousands of times) |
|---|---|
| Pygments | may slow down to quadratic time |
| rubricator | counts the steps of its automata; past a budget of 64 steps per byte of code, the rest of the code is plain text |
| Checked by | a test of every lexer for linear time on such input |
