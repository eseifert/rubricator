# Compatibility with Pygments

rubricator's lexers give the tokens that Pygments' lexers give: the same token types and the same text, for every input. They are generated from the rules of Pygments 2.21.0 (the version the project pins), with hand-written Rust for what Pygments' lexers do in Python code, and checked against Pygments itself.

## What is the same

- **The tokens.** Each token has Pygments' type (`Token.Name.Builtin`, also types that lexers make up, such as YAML's `Literal.Scalar.Plain`), with the short class name of Pygments' HTML formatter (`nb`, `l-Scalar-Plain`) and the long one that docutils writes (`name builtin`).
- **The stream, as docutils gives it.** `Lexer::highlight` returns what docutils' `code_analyzer` makes of `pygments.lex`: the input prepared as Pygments prepares it (byte order mark removed, `\r\n` and `\r` as `\n`, line ends at the start and the end removed and one added), adjacent tokens of the same type joined, and the line end that Pygments added removed from the last token. Empty tokens, which Pygments yields for rules that match nothing, are kept, as docutils keeps them.
- **The names.** `Lexer::by_name` knows Pygments' names and aliases of each lexer; `Lexer::for_filename` and `Lexer::for_mimetype` pick the lexer that Pygments' `get_lexer_for_filename` (without the code) and `get_lexer_for_mimetype` pick, and give none where that is a lexer rubricator does not have.
- **The quirks.** Where Pygments' lexers behave oddly, rubricator does the same, so that the tokens stay Pygments' (for example, a shell here-document ends at the first occurrence of its name, even within a line).

## How it is checked

- **Fixtures in CI**: for the languages on by default, a sample file and 200 snippets made of each language's corner cases; for the other lexers, 40 snippets made from their grammars (strings that their patterns match, and the literal strings in them); each with the tokens that the pinned Pygments gives for them. CI generates them again with Pygments and fails if anything changes, and so for the snapshots of Pygments' grammars and the generated lexers.
- **Corpora outside CI**: whole projects of real code, each file compared token for token with Pygments' output.

| Language | Corpus | Files identical to Pygments |
|---|---|---:|
| Python | CPython 3.14 standard library | 1,870 of 1,870 |
| Bazel's Starlark (Python lexer) | rules_python | 879 of 879 |
| Go | Go 1.27 standard library | 8,081 of 8,081 |
| Rust | files of crates from crates.io | 4,000 of 4,000 |
| Java | JDK 25 sources (java.base, java.sql, java.awt) | 3,889 of 3,889 |
| Kotlin | kotlinx.coroutines and others | 1,087 of 1,087 |
| Groovy | Spock and Gradle scripts | 730 of 730 |
| JavaScript | Node.js 26 (lib, tests, undici) | 5,047 of 5,047 |
| TypeScript | Vue 3 and other TypeScript code | 3,300 of 3,300 |
| JSX | JSX files | 362 of 362 |
| C | Linux 6.19 (kernel, lib, ext4, include) | 3,000 of 3,000 |
| C++ | Boost 1.91 (json, filesystem, regex, asio; headers and sources) | 1,144 of 1,144 |
| C# | ASP.NET Core | 3,000 of 3,000 |
| Swift | SwiftNIO | 559 of 559 |
| Ruby | RuboCop | 1,808 of 1,808 |
| PHP | Laravel framework | 1,766 of 1,766 |
| Lua | Lua files of TeX Live | 484 of 484 |
| Zig | Zig standard library | 551 of 551 |
| bash | shell scripts and ebuilds | 1,432 of 1,432 |
| SQL | SQL files | 1,305 of 1,305 |
| HTML | HTML files | 2,989 of 2,989 |
| CSS | CSS files | 2,995 of 2,995 |
| XML | XML files | 3,000 of 3,000 |
| JSON | JSON files | 2,992 of 2,992 |
| YAML | YAML files | 3,001 of 3,001 |
| TOML | Cargo manifests and pyproject files | 1,162 of 1,162 |
| INI | INI files | 2,500 of 2,500 |
| CMake | CMake files | 3,000 of 3,000 |
| Makefile | Makefiles | 2,500 of 2,500 |
| Dockerfile | Dockerfiles | 138 of 138 |
| gettext | `.po` and `.pot` catalogs | 1,977 of 1,977 |
| diff | patches | 3,015 of 3,015 |
| TeX/LaTeX | TeX Live and docutils `.tex` files | 417 of 417 |
| Django/Jinja, and in HTML, CSS, JavaScript, XML, YAML and SQL | Jinja and Django templates | 964 of 964, with each lexer |
| Handlebars, and in HTML | Handlebars templates | 18 of 18 |
| reStructuredText | CPython and docutils documentation | 720 of 726 |
| Markdown | Markdown files | 2,939 of 2,994 |
| Shell and Python console sessions, Python tracebacks | Pygments' examples, and the sessions in CPython's and docutils' documentation | all |
| Perl | Perl 5 modules of the system | 1,249 of 1,249 |
| Fortran | Fortran 90 files of GCC and others | 131 of 131 |
| R | R files of R's own packages | 95 of 95 |
| All lexers that Pygments has example files for (361, among them 321 of those not on by default) | Pygments' own example files (`tests/examplefiles` of its source) | 542 of 543 |

The reStructuredText and Markdown files that differ have code blocks in languages that rubricator has no lexer for yet, and the example file that differs is Myghty's, which exhausts the budget of steps (see below). The tools to compare a corpus with Pygments are described in [CONTRIBUTING.md](../CONTRIBUTING.md).

## Where rubricator differs

- **Languages.** rubricator has the lexers listed in [lexers.md](lexers.md), not all of Pygments' (about 600). Code blocks in Markdown and reStructuredText are highlighted only in the languages rubricator has; Pygments highlights them in all of its own, so such blocks differ.
- **Hostile input.** On input that would make Pygments' regular expressions look far ahead again and again (where Pygments slows down to quadratic time or worse), rubricator stops after a budget of steps proportional to the length of the code and gives the rest as plain text. Real code stays far within the budget, except Myghty templates: a rule of Pygments' Myghty lexer takes cubic time on every `<%name>` block (its backreference refers to the wrong group, so it never matches), and a template of a few kilobytes exhausts the budget.
- **Options.** The lexers run with Pygments' default options (`stripnl`, `ensurenl`, no tab expansion, and the defaults of the lexers' own options, such as the builtin names of PHP and Lua).
- **The stream.** Only the stream as docutils gives it (joined tokens, the final line end removed); Pygments' raw stream (`get_tokens`) is to follow.
- **Guessing.** No guessing of the language from the code (`guess_lexer`, `analyse_text`) yet.
