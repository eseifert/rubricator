# Performance

rubricator's lexers run as automata over tables: per state of a lexer, one pass over the characters finds the rule that Pygments' regular expressions would match, with no backtracking (but for the few rules Pygments needs it for, which a budget bounds). Time is linear in the length of the code on any input. [architecture.md](architecture.md) explains where the time goes.

## By language, compared with Pygments

On one core of two machines, with whole files in memory: a server with an Intel Xeon E5-2640 v4 (Broadwell, 2.4 GHz, Linux, Rust 1.99) and a laptop with an AMD Ryzen 7 4800H (Zen 2, Linux, Rust 1.100), as the same code runs differently on different processors. rubricator: the fastest of five rounds over the whole corpus, going through all tokens; Pygments 2.21 (Python 3.14): the first 4 MiB of the corpus, once, through `pygments.lex`. Measured in December 2026 for version 0.7, on the corpora listed [below](#corpora), which `bench/corpora.sh` fetches at these versions.

| Language | Corpus | rubricator, Xeon | Pygments, Xeon | Ratio | rubricator, Ryzen | Pygments, Ryzen | Ratio |
|---|---|---:|---:|---:|---:|---:|---:|
| Python | CPython 3.14.11 standard library | 106.6 MiB/s | 0.48 MiB/s | 222× | 133.2 MiB/s | 0.60 MiB/s | 222× |
| Go | Go 1.27.5 standard library (net, crypto, go) | 103.9 MiB/s | 0.56 MiB/s | 186× | 137.3 MiB/s | 0.67 MiB/s | 205× |
| Rust | Rust 1.100.1 standard library (core, alloc, std) | 131.6 MiB/s | 0.86 MiB/s | 153× | 169.3 MiB/s | 0.98 MiB/s | 173× |
| C | Linux 7.3 (kernel, mm, lib, fs/ext4) | 62.2 MiB/s | 0.41 MiB/s | 152× | 78.0 MiB/s | 0.47 MiB/s | 166× |
| C++ | Boost 1.93 (JSON, Filesystem, Regex) | 64.9 MiB/s | 0.46 MiB/s | 141× | 83.0 MiB/s | 0.52 MiB/s | 160× |
| JavaScript | npm 11.21.3 and its dependencies | 75.0 MiB/s | 0.63 MiB/s | 119× | 93.1 MiB/s | 0.73 MiB/s | 128× |
| TypeScript | Vue 3.5.47 (core packages) | 76.4 MiB/s | 0.53 MiB/s | 144× | 94.1 MiB/s | 0.63 MiB/s | 149× |
| Java | JDK 25.0.5 (java.base, java.sql, java.awt) | 144.8 MiB/s | 1.24 MiB/s | 117× | 180.8 MiB/s | 1.40 MiB/s | 129× |
| C# | ASP.NET Core 10.0.16 (Mvc, Http, Servers) | 121.3 MiB/s | 0.77 MiB/s | 158× | 154.4 MiB/s | 0.92 MiB/s | 168× |
| Kotlin | kotlinx.coroutines 1.11.0 | 112.3 MiB/s | 0.86 MiB/s | 131× | 139.6 MiB/s | 1.06 MiB/s | 132× |
| Swift | SwiftNIO 2.106.0 | 106.8 MiB/s | 1.06 MiB/s | 101× | 134.4 MiB/s | 1.26 MiB/s | 107× |
| PHP | Laravel framework 12.77.0 | 134.9 MiB/s | 1.48 MiB/s | 91× | 176.1 MiB/s | 1.74 MiB/s | 101× |
| Ruby | Ruby 3.4.13 standard library | 79.0 MiB/s | 0.33 MiB/s | 239× | 98.1 MiB/s | 0.39 MiB/s | 252× |
| Perl | Perl 5.44.0 modules (cpan, dist, lib) | 115.2 MiB/s | 0.63 MiB/s | 183× | 143.7 MiB/s | 0.72 MiB/s | 200× |
| Lua | Neovim 0.13.0 Lua runtime | 116.0 MiB/s | 1.78 MiB/s | 65× | 139.5 MiB/s | 2.04 MiB/s | 68× |
| Zig | Zig 0.15.2 standard library | 113.8 MiB/s | 0.65 MiB/s | 175× | 152.4 MiB/s | 0.74 MiB/s | 206× |
| Groovy | Spock 2.5 | 81.6 MiB/s | 0.95 MiB/s | 86× | 109.1 MiB/s | 1.11 MiB/s | 98× |
| Fortran | GCC 16.2.0 Fortran tests | 93.5 MiB/s | 0.74 MiB/s | 126× | 118.5 MiB/s | 0.84 MiB/s | 141× |
| R | R 4.6.2 base packages | 105.2 MiB/s | 1.08 MiB/s | 97× | 135.3 MiB/s | 1.22 MiB/s | 111× |
| TeX/LaTeX | PGF/TikZ 3.1.12 | 162.0 MiB/s | 2.15 MiB/s | 75× | 216.9 MiB/s | 2.36 MiB/s | 92× |
| reStructuredText | CMake 4.5.1 documentation | 69.7 MiB/s | 1.42 MiB/s | 49× | 90.8 MiB/s | 1.59 MiB/s | 57× |
| YAML | MLT 7.42.0 module descriptions | 36.1 MiB/s | 1.01 MiB/s | 36× | 45.8 MiB/s | 1.09 MiB/s | 42× |
| Makefile | Linux 7.3 Makefiles | 51.7 MiB/s | 0.99 MiB/s | 52× | 65.7 MiB/s | 1.10 MiB/s | 60× |

The table has 0.7's figures. With Pygments 2.21.1's rules, measured on the Ryzen only, reStructuredText takes 11% more cycles than in 0.7: list items now take their following lines, which are lexed again as nested text (almost twice as much text as before). The other languages take as many cycles as in 0.7 within 5%, most of them slightly fewer; JavaScript and TypeScript run 5 to 6% more instructions.

Against 0.6, measured on both machines, Makefiles lex 19% faster on the Xeon and 18% on the Ryzen (a sixth fewer instructions): the lines between their directives, which go to the base lexer as one text, find their place in the file again without a search. The other languages run the same instructions (within 0.5%) and take as many cycles within 1%, but Groovy on the Xeon, which takes 3% more cycles, though not on the Ryzen (the layout of the code on each processor). In 0.6, against 0.5 on the Xeon, Makefiles lexed 73% faster, PHP 26%, C# 23%, reStructuredText 22%, Java 17% and Ruby 10%: more rules find their groups from the bounds of the match instead of running the Pike VM. Figures before 0.6 were measured on the laptop alone, with older compilers; earlier versions were measured on files at hand. Against 0.1, most languages got faster, though lexers are now data rather than compiled tables; [architecture.md](architecture.md#from-compiled-tables-to-data) compares the two versions.

The figures vary by language with how the grammar is built:

- lookaheads tested at many positions;
- rules that need the backtracking matcher (C's function definitions, Ruby's here-documents and percent strings);
- lexers that lex parts of the code again (Makefiles, sessions, templates in other languages);
- the size of the tokens (about 5 bytes in Python, 10 in TeX; YAML's tokens are short).

## Compared with other highlighters

The same corpora for five languages, the same files for every highlighter (each file whole, valid UTF-8 only), the fastest of three rounds, measured in December 2026 for 0.7 with `bench/compare.sh` on the server above (Intel Xeon E5-2640 v4). In MiB/s:

| | Python | Go | C | JavaScript | TeX/LaTeX |
|---|---:|---:|---:|---:|---:|
| rubricator (tokens) | 100.3 | 96.9 | 60.9 | 74.6 | 158.0 |
| tree-sitter 0.25, parsing only | 4.5 | 4.1 | 2.1 | 4.4 | 0.7 |
| tree-sitter-highlight 0.25 | 2.5 | 2.5 | 1.7 | 2.5 | no query |
| syntect 5.3 (Oniguruma), scopes only | 0.56 | 1.10 | 0.88 | 0.24 | 2.24 |
| syntect 5.3 (Oniguruma), styles | 0.37 | 0.49 | 0.53 | 0.19 | 1.10 |
| Chroma 2.27, tokens | 0.34 | 0.49 | 0.56 | 0.66 | 2.34 |
| Chroma 2.27, styles | 0.33 | 0.48 | 0.53 | 0.63 | 2.18 |
| Skylighting 0.16, tokens | 0.43 | 0.68 | 0.73 | 0.23 | 0.32 |
| Pygments 2.21, tokens | 0.35 | 0.61 | 0.43 | 0.63 | 2.18 |

The memory each takes beyond the files it reads, at its peak, in MiB: each highlighter alone in a process for one round, its peak (Linux's `VmHWM`) less what the process takes after reading the files and a garbage collection where the runtime has one (`VmRSS`). It includes the highlighter's grammars or data and what it needs for the largest file.

| | Python | Go | C | JavaScript | TeX/LaTeX |
|---|---:|---:|---:|---:|---:|
| rubricator (tokens) | 2.1 | 2.3 | 3.5 | 1.2 | 0.7 |
| tree-sitter 0.25, parsing only | 14.4 | 35.5 | 19.1 | 7.6 | 7.6 |
| tree-sitter-highlight 0.25 | 15.7 | 36.6 | 19.8 | 8.7 | no query |
| syntect 5.3 (Oniguruma), scopes only | 3.1 | 18.1 | 2.6 | 7.1 | 2.1 |
| syntect 5.3 (Oniguruma), styles | 3.5 | 29.3 | 2.8 | 8.2 | 2.3 |
| Chroma 2.27, tokens | 47.9 | 19.7 | 41.6 | 22.0 | 7.8 |
| Chroma 2.27, styles | 48.3 | 19.9 | 42.2 | 21.3 | 7.9 |
| Skylighting 0.16, tokens | 28.3 | 112.7 | 48.2 | 6.5 | 24.0 |
| Pygments 2.21, tokens | 5.0 | 3.1 | 5.3 | 13.0 | 6.2 |

- rubricator is 17 to 240 times as fast as tree-sitter's parser alone, and 68 to 490 times as fast as syntect, Chroma, Skylighting and Pygments (70 to 290 times as fast as Pygments).
- It takes the least memory but for syntect on C (2.6 MiB to rubricator's 3.5, whose largest file there has about a million tokens); the garbage-collected highlighters (Chroma, Skylighting, Pygments) depend on when their runtimes collect.
- tree-sitter builds a whole syntax tree and can parse again after an edit, which rubricator does not: the comparison is for highlighting whole files. Its LaTeX grammar (`codebook-tree-sitter-latex`) has no highlight query, so only its parsing is measured.
- syntect (Rust) runs Sublime Text's grammars line by line with Oniguruma, its fastest regular expression engine; "styles" also gives each piece its style (theme `InspiredGitHub`).
- Chroma (Go) is a port of Pygments' lexers to Go's `regexp2`, a backtracking engine; its tokens are close to Pygments' and rubricator's. "styles" also looks up each token's style (`github`).
- Skylighting (Haskell) is the highlighter of pandoc, with KDE's syntax definitions; built with GHC 9.10.3 in the official Haskell image, the versions of its dependencies pinned (`bench/skylighting/cabal.project.freeze`).
- Pygments (Python 3.14) is measured as docutils uses it: `pygments.lex`, going through all of its tokens (`bench/pygments_bench.py`).

## Choosing a lexer

Choosing a lexer by file name and code (`Lexer::for_filename_and_code`, `Lexer::guess_for_filename`) runs only the analysers of the lexers whose patterns match the name, and costs little; guessing from the code alone (`Lexer::guess`) runs all of Pygments' analysers, about 180 with code, and costs more than highlighting the code, so choose by file name where there is one. Mean time per file, 464 files (the sample files of the fixtures and files under the laptop's `/usr`, copied to the server), with `examples/guess.rs`, on the server (Intel Xeon E5-2640 v4) and the laptop (AMD Ryzen 7 4800H):

| Files | Count | Mean size | `guess`, Xeon | `guess_for_filename`, Xeon | `for_filename_and_code`, Xeon | Highlighting, Xeon | `guess`, Ryzen | `guess_for_filename`, Ryzen | `for_filename_and_code`, Ryzen | Highlighting, Ryzen |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| up to 1 KiB | 77 | 0.5 KiB | 116 µs | 17 µs | 11 µs | 31 µs | 91 µs | 14 µs | 9 µs | 26 µs |
| 1 to 16 KiB | 268 | 5.3 KiB | 611 µs | 32 µs | 23 µs | 91 µs | 464 µs | 24 µs | 18 µs | 72 µs |
| 16 to 256 KiB | 93 | 61 KiB | 6.3 ms | 194 µs | 127 µs | 885 µs | 4.8 ms | 152 µs | 99 µs | 696 µs |
| over 256 KiB | 22 | 1043 KiB | 63.4 ms | 1.7 ms | 1.7 ms | 12.5 ms | 48.4 ms | 1.3 ms | 1.3 ms | 9.8 ms |

The analysers' patterns are automata, each searched for in one pass, but only in texts that have the text every match of the pattern has (`#include ` for C's): most texts lack most analysers' marks, and a search for a short text is much faster than an automaton. Analysers of related lexers search for the same patterns (the five of Lasso's lexers each for Lasso's), so what a search of the whole text found is kept while choosing. In 0.6, the table of Pygments' lexer classes was read anew for each choice, which made choosing take 240 µs even for small files, and `guess` took 131 ms for files of a MiB (on the laptop).

## Formatting

Each formatter writes what Pygments' formatter of the same name writes, byte for byte (but `json` and `typst`, which are rubricator's own), and takes the same options. Formatting the tokens of 100 Python files from the laptop's `/usr` (3.3 MiB, the largest 227 KiB) on the server (Intel Xeon E5-2640 v4) and the laptop (AMD Ryzen 7 4800H), with `bench/formatters.sh`: both lex all files first, then format the tokens of each, rubricator from what `Lexer::tokens` gives (`Formatter::format_highlighted`), Pygments from the lists of `get_tokens` (`pygments.format`). Speed is MiB of code per second, the best of five rounds; memory is the most heap formatting one file took, its output included (dhat for rubricator, `tracemalloc` for Pygments, both counting a block that grows at its new size; the same on both machines).

| Formatter | rubricator, Xeon | Pygments, Xeon | × | rubricator, Ryzen | Pygments, Ryzen | × | Memory, rubricator | Memory, Pygments |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `html` | 86 MiB/s | 6.1 MiB/s | 14 | 100 MiB/s | 7.1 MiB/s | 14 | 843 KiB | 1726 KiB |
| `html`, `noclasses`, `linenos=inline` | 59 MiB/s | 5.4 MiB/s | 11 | 68 MiB/s | 6.0 MiB/s | 11 | 2431 KiB | 3260 KiB |
| `terminal` | 138 MiB/s | 5.0 MiB/s | 28 | 158 MiB/s | 5.5 MiB/s | 29 | 482 KiB | 1028 KiB |
| `terminal256` | 124 MiB/s | 3.7 MiB/s | 33 | 149 MiB/s | 3.5 MiB/s | 43 | 522 KiB | 1052 KiB |
| `terminal16m` | 139 MiB/s | 3.7 MiB/s | 37 | 163 MiB/s | 3.6 MiB/s | 45 | 606 KiB | 1250 KiB |
| `latex` | 66 MiB/s | 1.0 MiB/s | 66 | 71 MiB/s | 0.9 MiB/s | 79 | 620 KiB | 1222 KiB |
| `rtf` | 55 MiB/s | 1.3 MiB/s | 43 | 63 MiB/s | 1.4 MiB/s | 45 | 403 KiB | 888 KiB |
| `svg` | 48 MiB/s | 2.9 MiB/s | 16 | 53 MiB/s | 3.2 MiB/s | 17 | 1820 KiB | 3807 KiB |
| `raw` | 111 MiB/s | 5.0 MiB/s | 22 | 122 MiB/s | 4.7 MiB/s | 26 | 975 KiB | 1000 KiB |
| `text` | 7150 MiB/s | 51 MiB/s | 141 | 6759 MiB/s | 76 MiB/s | 89 | 228 KiB | 512 KiB |

A formatter's memory is mostly its output: rubricator's grows by an eighth once it is large, as Pygments' buffers do, and is not copied once more at the end (Pygments' `StringIO` is, by `getvalue`). The raw formatter writes bytes in Pygments, into a `BytesIO` that is not copied, hence the near tie. Lexing is not included; it is [faster still](#by-language-compared-with-pygments) than Pygments' by more than formatting is.

## Memory and size

Measured with Pygments 2.21.1's rules, after 0.7, on Linux (x86-64, release builds) with `bench/memory_and_size.sh`, which prints the tables below; it is run again before each release. The fixtures it lexes are those of the repository (`tests/corpus`).

### Size

| Size | |
|---|---:|
| Data of the lexers (521 files: one per grammar, and the analysers' patterns; lexers that only delegate to others have none) | 8.2 MiB (median 7 KiB, largest 465 KiB) |
| Crate `rubricator`, packaged | 2.4 MiB (1.4 MiB compressed) |
| Crate `rubricator-cli` (the command-line tool), packaged | 68 KiB (18 KiB compressed) |
| Crate `rubricator-data-1`, packaged | 1.4 MiB (1.3 MiB compressed) |
| Crate `rubricator-data-2`, packaged | 2.0 MiB (1.9 MiB compressed) |
| Crate `rubricator-data-3`, packaged | 1.6 MiB (1.5 MiB compressed) |
| Crate `rubricator-data-4`, packaged | 2.2 MiB (2.1 MiB compressed) |
| Stripped binary, lexers on by default | 1.9 MiB |
| Stripped binary, all lexers | 9.7 MiB |

Pygments 2.21.1 bounds many repeats, and automata that count up to the bounds are larger: the data grew from 7.6 MiB (0.7) to 8.2, most of all Batch's (329 to 465 KiB) and Fantom's, and the binaries from 1.8 to 1.9 MiB with the lexers on by default and from 9.1 to 9.7 MiB with all. 0.7 adds styles and formatters, which a program that does not use them leaves out, and the rules that lexers' own options give (C#'s and Nemerle's `unicodelevel`): the data stayed as large as in 0.6, the binary with all lexers grew by 0.1 MiB and the packaged library from 1.3 to 1.4 MiB. 0.6 adds 78 lexers and turns on Terraform, BibTeX and HTTP by default: the data grew from 6.8 MiB (0.5) to 7.6, the binaries from 1.7 to 1.8 MiB with the lexers on by default and from 7.7 to 9.0 MiB with all. In 0.4 the data took 11.8 MiB, in one crate of 8.1 MiB compressed, and binaries were 2.1 MiB with the lexers on by default and 12.8 MiB with all. Since 0.5 a build downloads the library and the data crates its features need ([why](design.md#data-crates)), near-copies of other lexers are compressed after their data, and the compressed data is coded with Huffman codes ([format](format.md#compression)). The data of each lexer is embedded compressed, so a lexer adds its compressed size to a binary (about 15 KiB on average; the lexers with thousands of names, as Logos', MATLAB's and LilyPond's, take more) and a lexer left out by its feature adds nothing; a lexer compressed after another's data brings that along (C++'s for CUDA's). Choosing a lexer by file name and code adds 88 KiB (the analysers, their patterns and the table of Pygments' lexers), to binaries that use it; Pygments' styles with their style sheets add 95 KiB (43 KiB of it their rules). The binaries are the `speed` example, which reads files and highlights them; most of their size is rubricator. Lexers left out of a build can be loaded at run time from the same data files (`LoadedLexer::from_bytes`).

### Memory at run time

A lexer built in decodes its data when it is first used and keeps it for the rest of the process; a `LoadedLexer` decodes when it is loaded and frees it when dropped. A lexer that delegates decodes both of its lexers (`html+django`: HTML and Django), and the figures below include them; lexers that a rule uses (CSS and JavaScript within HTML) are decoded when such a rule first matches. Lexing allocates the token list (8 bytes per token: its type and length; reserved for one token per sixteen bytes of code at first, growing as it needs to), a copy of the code where Pygments' preparation changes it (line ends, a byte order mark), and nothing per token beyond that, except in lexers that delegate: they keep the tokens of both lexers until they are done, and a copy of the code for the other lexer while it runs. Lexers of literate programs and sessions also note where each piece of the code and each token between the pieces goes.

| Memory | Median | Largest |
|---|---:|---:|
| Decoded data of a lexer | 92 KiB | 6.1 MiB (wikitext) |
| Time to decode it, once | 0.60 ms | 17.9 ms (logos) |
| While lexing its fixtures, per byte of code | 2 bytes | 32 bytes (php) |
| Tokens per byte of its fixtures | 0.10 | 0.64 (befunge) |
| While lexing hostile input, per byte of code | 10 bytes | 82 bytes (literate-agda) |

All 600 lexers decoded take 105.4 MiB; the 60 on by default, 11.5 MiB. Wikitext has the largest data (6.1 MiB: its states for bold, italic, tables, templates and links each include the same 60 or so inline rules), then Logos (3.3 MiB) and the other lexers with thousands of names, as Objective-C, MATLAB and LilyPond. Decoding a lexer that is compressed after another's data decompresses that first: HTML takes 0.6 ms (CSS's data first), Logos 18 ms (Objective-C's and Objective-C++'s); Python takes 1.8 ms, C++ 6.6 ms. Times are those of the machine above; the laptop of earlier releases took about a quarter longer. The figures come from dhat's heap statistics, each lexer in a fresh process: the bytes still allocated after its first use, and the peak of the bytes allocated while it highlights its fixtures (`tests/corpus`, repeated to 1 MiB) or hostile input (39 units such as unclosed openers, each repeated to 64 KiB), per byte of code. Decoding times include loading the embedded data from the binary.

## Corpora

`bench/corpora.sh DIR` fetches the corpora into DIR from their public sources at these versions (shallow, sparse git clones of the tags, npm from its registry) and prints this table; the language is as rubricator and Pygments name it, the directories are those of the source that are read, with the patterns of the files' names:

| Language | Corpus | Source | Version | Directories | Files | Size |
|---|---|---|---|---|---:|---:|
| python | CPython standard library | python/cpython | v3.14.11 | `Lib` (`*.py`) | 1875 | 35.6 MiB |
| go | Go standard library (net, crypto, go) | golang/go | go1.27.5 | `src/net`, `src/crypto`, `src/go` (`*.go`) | 1297 | 11.8 MiB |
| rust | Rust standard library (core, alloc, std) | rust-lang/rust | 1.100.1 | `library/core`, `library/alloc`, `library/std` (`*.rs`) | 1082 | 13.7 MiB |
| c | Linux (kernel, mm, lib, fs/ext4) | torvalds/linux | v7.3 | `kernel`, `mm`, `lib`, `fs/ext4` (`*.c,*.h`) | 1654 | 31.1 MiB |
| cpp | Boost.JSON | boostorg/json | boost-1.93.0 | `include`, `src` (`*.hpp,*.ipp,*.cpp`) | 119 | 1.1 MiB |
| cpp | Boost.Filesystem | boostorg/filesystem | boost-1.93.0 | `include`, `src` (`*.hpp,*.ipp,*.cpp`) | 34 | 0.7 MiB |
| cpp | Boost.Regex | boostorg/regex | boost-1.93.0 | `include`, `src` (`*.hpp,*.ipp,*.cpp`) | 57 | 0.8 MiB |
| javascript | npm and its dependencies | npm | 11.21.3 | the package (`*.js`) | 1136 | 6.3 MiB |
| java | JDK (java.base, java.sql, java.awt) | openjdk/jdk25u | jdk-25.0.5-ga | `src/java.base/share/classes`, `src/java.sql/share/classes`, `src/java.desktop/share/classes/java/awt` (`*.java`) | 3540 | 51.4 MiB |
| typescript | Vue (core packages) | vuejs/core | v3.5.47 | `packages` (`*.ts`) | 455 | 4.5 MiB |
| csharp | ASP.NET Core (Mvc, Http, Servers) | dotnet/aspnetcore | v10.0.16 | `src/Mvc`, `src/Http`, `src/Servers` (`*.cs`) | 4611 | 31.0 MiB |
| kotlin | kotlinx.coroutines | Kotlin/kotlinx.coroutines | 1.11.0 | all files (`*.kt`) | 1039 | 3.8 MiB |
| swift | SwiftNIO | apple/swift-nio | 2.106.0 | `Sources`, `Tests` (`*.swift`) | 483 | 7.7 MiB |
| php | Laravel framework | laravel/framework | v12.77.0 | `src` (`*.php`) | 1562 | 6.7 MiB |
| zig | Zig standard library | ziglang/zig | 0.15.2 | `lib/std` (`*.zig`) | 540 | 14.4 MiB |
| groovy | Spock | spockframework/spock | spock-2.5 | all files (`*.groovy`) | 609 | 1.7 MiB |
| ruby | Ruby standard library | ruby/ruby | v3_4_13 | `lib` (`*.rb`) | 869 | 6.4 MiB |
| lua | Neovim's Lua runtime | neovim/neovim | v0.13.0 | `runtime/lua` (`*.lua`) | 167 | 3.4 MiB |
| latex | PGF/TikZ | pgf-tikz/pgf | 3.1.12 | `tex` (`*.tex`) | 221 | 3.3 MiB |
| restructuredtext | CMake documentation | Kitware/CMake | v4.5.1 | `Help` (`*.rst`) | 2493 | 4.0 MiB |
| yaml | MLT's module descriptions | mltframework/mlt | v7.42.0 | `src/modules` (`*.yml,*.yaml`) | 200 | 0.4 MiB |
| make | Linux's Makefiles | torvalds/linux | v7.3 | all files (`Makefile`) | 3214 | 2.8 MiB |
| perl | Perl 5 modules (cpan, dist, lib) | Perl/perl5 | v5.44.0 | `cpan`, `dist`, `lib` (`*.pm`) | 892 | 12.1 MiB |
| fortran | GCC's Fortran tests | gcc-mirror/gcc | releases/gcc-16.2.0 | `gcc/testsuite/gfortran.dg` (`*.f90`) | 7218 | 8.8 MiB |
| splus | R's base packages | wch/r-source | tags/R-4-6-2 | `src/library` (`*.R`) | 844 | 7.5 MiB |

## Reproducing

```sh
# the corpora, and the list of them for the scripts below
bench/corpora.sh corpora
# rubricator and Pygments per language: the first table
bench/by_language.sh corpora/corpora.tsv
# the comparison with other highlighters; needs Go and Podman (see the script)
bench/compare.sh corpora/corpora.tsv
# sizes and memory, per lexer into a table if given (see the script)
bench/memory_and_size.sh memory.tsv
# rubricator alone on a list of files (one path per line), and Pygments
cargo run --release --example speed -- python 5 < files.txt
python3 -I bench/pygments_speed.py python 4 < files.txt
# the formatters against Pygments' on the tokens of a list of files
bench/formatters.sh python 5 < files.txt
# choosing lexers by code (and file name) for files of each size, against highlighting them
cargo run --release --all-features --example guess -- 5 < files.txt
```

The figures in this document are measured again before each release.

## Under hostile input

On input made to make regular expressions look far ahead again and again (unclosed strings, comments and here-documents, repeated thousands of times), Pygments may slow down to quadratic time. rubricator counts the steps of its automata and, past a budget of 64 steps per byte of code plus 16,384, gives the rest of the code as plain text; a test checks every lexer for linear time on such input.

The bounds of time and tokens below were measured for 0.3 over its 471 lexers, that of memory after 0.7 over all 600 (and the linear-time test checks all of them on such input): each lexer on 39 units of hostile input (openers that are never closed, lone backslashes, non-ASCII letters and the like), each repeated to 64 KiB, and on Pygments' example files and its fixtures, repeated to 1 MiB.

| Resource | Bound | Where it is reached |
|---|---|---|
| Time | about 1.5 µs per byte of code (0.7 MiB/s), once the budget is used up | rules that scan ahead and fail at every position, on non-ASCII letters (Makefiles, Nix) or unclosed comments |
| Tokens | at most one per byte, two with empty tokens (Racket) | |
| Memory while lexing | at most about 85 bytes per byte of code, in lexers of literate programs and sessions, and 58 in lexers that delegate; 10 in the median ([Memory and size](#memory-and-size)) | `literate-agda`, `literate-haskell`, `doscon` |

Most lexers lex real code at 40 to 200 MiB/s (median 114 MiB/s). Mason and Myghty templates run at about 1.5 MiB/s: rules of Pygments' Mason and Myghty lexers take cubic time on `<%name>` blocks, and rubricator spends its whole budget on them.
