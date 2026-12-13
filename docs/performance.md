# Performance

rubricator's lexers run as automata over tables: per state of a lexer, one pass over the characters finds the rule that Pygments' regular expressions would match, with no backtracking (but for the few rules Pygments needs it for, which a budget bounds). Time is linear in the length of the code on any input. [architecture.md](architecture.md) explains where the time goes.

## By language, compared with Pygments

On one core of an AMD Ryzen 7 4800H (Linux; it runs at about 2.1 GHz under this load), with whole files in memory. rubricator: the fastest of five rounds over the whole corpus, going through all tokens; Pygments 2.21 (Python 3.14): the first 4 MiB of the corpus, once, through `pygments.lex`. Measured in December 2026 for version 0.4, on the corpora listed [below](#corpora), which `bench/corpora.sh` fetches at these versions; they hold for 0.5, whose engine and lexers (their decoded data, byte for byte) are those of 0.4.

| Language | Corpus | rubricator | Pygments 2.21 | Ratio |
|---|---|---:|---:|---:|
| Python | CPython 3.14.11 standard library | 98.4 MiB/s | 0.45 MiB/s | 219× |
| Go | Go 1.27.5 standard library (net, crypto, go) | 100.5 MiB/s | 0.51 MiB/s | 197× |
| Rust | Rust 1.100.1 standard library (core, alloc, std) | 125.0 MiB/s | 0.75 MiB/s | 167× |
| C | Linux 7.3 (kernel, mm, lib, fs/ext4) | 58.2 MiB/s | 0.36 MiB/s | 162× |
| C++ | Boost 1.93 (JSON, Filesystem, Regex) | 62.6 MiB/s | 0.40 MiB/s | 156× |
| JavaScript | npm 11.21.3 and its dependencies | 70.4 MiB/s | 0.56 MiB/s | 126× |
| TypeScript | Vue 3.5.47 (core packages) | 69.2 MiB/s | 0.48 MiB/s | 144× |
| Java | JDK 25.0.5 (java.base, java.sql, java.awt) | 119.1 MiB/s | 1.07 MiB/s | 111× |
| C# | ASP.NET Core 10.0.16 (Mvc, Http, Servers) | 95.0 MiB/s | 0.71 MiB/s | 134× |
| Kotlin | kotlinx.coroutines 1.11.0 | 101.9 MiB/s | 0.80 MiB/s | 127× |
| Swift | SwiftNIO 2.106.0 | 96.4 MiB/s | 0.98 MiB/s | 98× |
| PHP | Laravel framework 12.77.0 | 105.6 MiB/s | 1.34 MiB/s | 79× |
| Ruby | Ruby 3.4.13 standard library | 66.0 MiB/s | 0.30 MiB/s | 220× |
| Perl | Perl 5.44.0 modules (cpan, dist, lib) | 105.6 MiB/s | 0.54 MiB/s | 196× |
| Lua | Neovim 0.13.0 Lua runtime | 107.9 MiB/s | 1.56 MiB/s | 69× |
| Zig | Zig 0.15.2 standard library | 113.4 MiB/s | 0.57 MiB/s | 199× |
| Groovy | Spock 2.5 | 78.7 MiB/s | 0.85 MiB/s | 93× |
| Fortran | GCC 16.2.0 Fortran tests | 88.7 MiB/s | 0.65 MiB/s | 136× |
| R | R 4.6.2 base packages | 102.2 MiB/s | 0.94 MiB/s | 109× |
| TeX/LaTeX | PGF/TikZ 3.1.12 | 154.3 MiB/s | 1.80 MiB/s | 86× |
| reStructuredText | CMake 4.5.1 documentation | 55.5 MiB/s | 1.22 MiB/s | 45× |
| YAML | MLT 7.42.0 module descriptions | 30.2 MiB/s | 0.83 MiB/s | 36× |
| Makefile | Linux 7.3 Makefiles | 25.3 MiB/s | 0.83 MiB/s | 30× |

Against 0.3, most languages are within a few percent: YAML is about 10% faster (lookarounds of short sequences decided by a character), Ruby about 5% slower (the token list of 8 bytes per token, which takes a third of the memory, costs some cycles). The corpora are new in 0.3: earlier versions were measured on files at hand, so their figures are not quite comparable. Against 0.1, most languages got faster, though lexers are now data rather than compiled tables; [architecture.md](architecture.md#from-compiled-tables-to-data) compares the two versions.

The figures vary by language with how the grammar is built:

- lookaheads tested at many positions;
- rules that need the backtracking matcher (C's function definitions, Ruby's here-documents and percent strings);
- lexers that lex parts of the code again (Makefiles, sessions, templates in other languages);
- the size of the tokens (about 5 bytes in Python, 10 in TeX; YAML's tokens are short).

## Compared with other highlighters

The same corpora for five languages, the same files for every highlighter (each file whole, valid UTF-8 only), the fastest of three rounds, measured in December 2026 with `bench/compare.sh`. In MiB/s:

| | Python | Go | C | JavaScript | TeX/LaTeX |
|---|---:|---:|---:|---:|---:|
| rubricator (tokens) | 96.3 | 94.7 | 57.8 | 68.1 | 154.5 |
| tree-sitter 0.25, parsing only | 4.2 | 3.7 | 2.4 | 4.1 | 0.8 |
| tree-sitter-highlight 0.25 | 2.5 | 2.3 | 1.8 | 2.1 | no query |
| syntect 5.3 (Oniguruma), scopes only | 0.54 | 1.01 | 0.82 | 0.23 | 2.00 |
| syntect 5.3 (Oniguruma), styles | 0.37 | 0.49 | 0.52 | 0.18 | 1.08 |
| Chroma 2.27, tokens | 0.32 | 0.41 | 0.51 | 0.51 | 1.48 |
| Chroma 2.27, styles | 0.31 | 0.39 | 0.49 | 0.49 | 1.41 |
| Skylighting 0.16, tokens | 0.34 | 0.54 | 0.56 | 0.18 | 0.24 |
| Pygments 2.21, tokens | 0.32 | 0.55 | 0.37 | 0.55 | 1.81 |

The memory each takes beyond the files it reads, at its peak, in MiB: each highlighter alone in a process for one round, its peak (Linux's `VmHWM`) less what the process takes after reading the files and a garbage collection where the runtime has one (`VmRSS`). It includes the highlighter's grammars or data and what it needs for the largest file.

| | Python | Go | C | JavaScript | TeX/LaTeX |
|---|---:|---:|---:|---:|---:|
| rubricator (tokens) | 1.9 | 3.0 | 3.7 | 1.1 | 0.5 |
| tree-sitter 0.25, parsing only | 14.4 | 35.6 | 18.8 | 7.6 | 7.5 |
| tree-sitter-highlight 0.25 | 15.5 | 36.7 | 20.0 | 8.6 | no query |
| syntect 5.3 (Oniguruma), scopes only | 3.3 | 18.2 | 2.5 | 7.1 | 2.2 |
| syntect 5.3 (Oniguruma), styles | 3.4 | 29.3 | 2.9 | 8.2 | 2.4 |
| Chroma 2.27, tokens | 46.4 | 19.6 | 41.1 | 23.0 | 7.2 |
| Chroma 2.27, styles | 46.6 | 19.3 | 41.3 | 23.7 | 7.5 |
| Skylighting 0.16, tokens | 15.6 | 96.4 | 49.2 | 12.1 | 23.5 |
| Pygments 2.21, tokens | 4.7 | 2.8 | 4.8 | 12.7 | 6.0 |

- rubricator is 17 to 190 times as fast as tree-sitter's parser alone, and 70 to 640 times as fast as syntect, Chroma, Skylighting and Pygments (85 to 300 times as fast as Pygments).
- It takes the least memory but for syntect on C (2.5 MiB to rubricator's 3.7, whose largest file there has about a million tokens) and Pygments on Go (2.8 to 3.0); the garbage-collected highlighters (Chroma, Skylighting, Pygments) depend on when their runtimes collect.
- tree-sitter builds a whole syntax tree and can parse again after an edit, which rubricator does not: the comparison is for highlighting whole files. Its LaTeX grammar (`codebook-tree-sitter-latex`) has no highlight query, so only its parsing is measured.
- syntect (Rust) runs Sublime Text's grammars line by line with Oniguruma, its fastest regular expression engine; "styles" also gives each piece its style (theme `InspiredGitHub`).
- Chroma (Go) is a port of Pygments' lexers to Go's `regexp2`, a backtracking engine; its tokens are close to Pygments' and rubricator's. "styles" also looks up each token's style (`github`).
- Skylighting (Haskell) is the highlighter of pandoc, with KDE's syntax definitions; built with GHC 9.10.3 in the official Haskell image, the versions of its dependencies pinned (`bench/skylighting/cabal.project.freeze`).
- Pygments (Python 3.14) is measured as docutils uses it: `pygments.lex`, going through all of its tokens (`bench/pygments_bench.py`).

## Memory and size

Measured for 0.5 on Linux (x86-64, release builds) with `bench/memory_and_size.sh`, which prints the tables below; it is run again before each release. The fixtures it lexes are those of the repository (`tests/corpus`).

### Size

| Size | |
|---|---:|
| Data of the lexers (460 files: one per grammar, and the analysers' patterns; lexers that only delegate to others have none) | 6.8 MiB (median 7 KiB, largest 329 KiB) |
| Crate `rubricator`, packaged | 1.9 MiB (1.3 MiB compressed) |
| Crate `rubricator-data-1`, packaged | 1.2 MiB (1.2 MiB compressed) |
| Crate `rubricator-data-2`, packaged | 1.5 MiB (1.4 MiB compressed) |
| Crate `rubricator-data-3`, packaged | 1.3 MiB (1.3 MiB compressed) |
| Crate `rubricator-data-4`, packaged | 1.8 MiB (1.8 MiB compressed) |
| Stripped binary, lexers on by default | 1.7 MiB |
| Stripped binary, all lexers | 7.7 MiB |

In 0.4 the data took 11.8 MiB, in one crate of 8.1 MiB compressed, and binaries were 2.1 MiB with the lexers on by default and 12.8 MiB with all. Since 0.5 a build downloads the library and the data crates its features need ([why](design.md#data-crates)), near-copies of other lexers are compressed after their data, and the compressed data is coded with Huffman codes ([format](format.md#compression)). The data of each lexer is embedded compressed, so a lexer adds its compressed size to a binary (about 15 KiB on average; the lexers with thousands of names, as Logos', MATLAB's and LilyPond's, take more) and a lexer left out by its feature adds nothing; a lexer compressed after another's data brings that along (C++'s for CUDA's). Choosing a lexer by file name and code adds 88 KiB (the analysers, their patterns and the table of Pygments' lexers), to binaries that use it. The binaries are the `speed` example, which reads files and highlights them; most of their size is rubricator. Lexers left out of a build can be loaded at run time from the same data files (`LoadedLexer::from_bytes`).

### Memory at run time

A lexer built in decodes its data when it is first used and keeps it for the rest of the process; a `LoadedLexer` decodes when it is loaded and frees it when dropped. A lexer that delegates decodes both of its lexers (`html+django`: HTML and Django), and the figures below include them; lexers that a rule uses (CSS and JavaScript within HTML) are decoded when such a rule first matches. Lexing allocates the token list (8 bytes per token: its type and length; reserved for one token per sixteen bytes of code at first, growing as it needs to), a copy of the code where Pygments' preparation changes it (line ends, a byte order mark), and nothing per token beyond that, except in lexers that delegate: they keep the language lexer's tokens and a copy of the code for the other lexer until they are done.

| Memory | Median | Largest |
|---|---:|---:|
| Decoded data of a lexer | 91 KiB | 3.3 MiB (logos) |
| Time to decode it, once | 1.28 ms | 28.7 ms (logos) |
| While lexing its fixtures, per byte of code | 2 bytes | 35 bytes (xml+evoque) |
| Tokens per byte of its fixtures | 0.10 | 0.64 (befunge) |
| While lexing hostile input, per byte of code | 10 bytes | 108 bytes (xml+myghty) |

All 522 lexers decoded take 86.2 MiB; the 56 on by default, 10.3 MiB (0.4: 107.3 MiB, and 11.1 MiB for its 48; the lists of decoded data now take the room they need, not more). Decoding a lexer that is compressed after another's data decompresses that first: HTML took 0.3 ms in 0.4 and 1.3 ms now (CSS's data first), Logos 18 and 26 ms (Objective-C's and Objective-C++'s); the others take as long as in 0.4 or less (Python 2.8 and 2.4 ms, C++ 9.9 and 8.9 ms). All lexers decode in 0.89 s instead of 0.73 s. The lexers that came with 0.4, as Objective-C, MATLAB and LilyPond with their thousands of names, have the largest data. The figures come from dhat's heap statistics, each lexer in a fresh process: the bytes still allocated after its first use, and the peak of the bytes allocated while it highlights its fixtures (`tests/corpus`, repeated to 1 MiB) or hostile input (39 units such as unclosed openers, each repeated to 64 KiB), per byte of code. Decoding times include loading the embedded data from the binary.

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
```

The figures in this document are measured again before each release.

## Under hostile input

On input made to make regular expressions look far ahead again and again (unclosed strings, comments and here-documents, repeated thousands of times), Pygments may slow down to quadratic time. rubricator counts the steps of its automata and, past a budget of 64 steps per byte of code plus 16,384, gives the rest of the code as plain text; a test checks every lexer for linear time on such input.

The bounds of time and tokens below were measured for 0.3 over its 471 lexers, that of memory for 0.4 over all 522 (and the linear-time test checks all of them on such input): each lexer on 39 units of hostile input (openers that are never closed, lone backslashes, non-ASCII letters and the like), each repeated to 64 KiB, and on Pygments' example files and its fixtures, repeated to 1 MiB.

| Resource | Bound | Where it is reached |
|---|---|---|
| Time | about 1.5 µs per byte of code (0.7 MiB/s), once the budget is used up | rules that scan ahead and fail at every position, on non-ASCII letters (Makefiles, Nix) or unclosed comments |
| Tokens | at most one per byte, two with empty tokens (Racket) | |
| Memory while lexing | at most about 110 bytes per byte of code, in lexers that delegate; 10 in the median ([Memory and size](#memory-and-size)) | `xml+myghty`, `xml+mako`, `javascript+mako` on unclosed openers |

Most lexers lex real code at 40 to 200 MiB/s (median 114 MiB/s). Mason and Myghty templates run at about 1.5 MiB/s: rules of Pygments' Mason and Myghty lexers take cubic time on `<%name>` blocks, and rubricator spends its whole budget on them.
