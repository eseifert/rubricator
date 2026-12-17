# rubricator-cli

`rubricator` highlights code on the command line as Pygments' `pygmentize` does, with the same options, and writes what `pygmentize` writes, byte for byte: the lexers of [rubricator](https://crates.io/crates/rubricator), all of Pygments' 600, compiled to Rust.

```sh
cargo install --locked rubricator-cli

rubricator src/main.rs                                  # in the terminal's colors
rubricator -f html -O linenos=inline -o main.html src/main.rs
rubricator -S monokai -f html -a .highlight > style.css
rubricator -l python -f json < script.py                # the tokens, for scripts
tail -f server.log | rubricator -s -l sql
```

Prebuilt binaries for Linux (x86-64 and ARM, static), macOS (Apple silicon and Intel) and Windows (x86-64) come with each [release on GitHub](https://github.com/eseifert/rubricator/releases), built by the release workflow from the signed tag and attested: `gh attestation verify rubricator-VERSION-TARGET.tar.gz --repo eseifert/rubricator` checks that an archive is one of them.

It takes pygmentize's options: `-l` (lexer), `-g` (guess it from the code), `-f` (formatter: `html`, `latex`, `rtf`, `svg`, `terminal`, `terminal256`, `terminal16m`, `raw`, `text`, and its own `json` and `typst`), `-O` and `-P` (options of the lexer and the formatter), `-o` (output file, whose name may choose the formatter), `-s` (line by line), `-S` and `-a` (style sheets), `-L` (lists, also `--json`), `-N` and `-C` (the lexer for a file name or for code), `-H`.

Where it differs from `pygmentize`:

| | |
|---|---|
| Formatters | not yet BBCode, IRC, groff, Pango, images, testcase |
| Filters (`-F`) | not yet |
| Custom lexers (`-x`) | no: they are Python files |
| Encodings | UTF-8 and Latin-1 (input is UTF-8 if it is valid UTF-8, else Latin-1) |
| `-L`, `-H`, `-V`, `--help` | rubricator's own words and version |
| Options | parsed by [clap](https://crates.io/crates/clap), which differs from Python's `argparse` in rare corner cases |

Use `--locked` to build with the versions of its dependencies that its release was tested with. The library does not depend on clap; only this tool does.
