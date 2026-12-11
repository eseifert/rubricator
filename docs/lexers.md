# Lexers

rubricator has 48 of Pygments' lexers. Each is known by Pygments' name and aliases (`Lexer::by_name`), and is built with the Cargo feature named here; the features in `default` are on by default, and `all` enables every lexer. Written by `rubricator-gen`; do not edit.

| Lexer | Aliases | Feature |
|---|---|---|
| Base Makefile | `basemake` | `basemake` |
| Bash | `bash`, `sh`, `ksh`, `zsh`, `shell`, `openrc` | `bash` |
| Bash Session | `console`, `shell-session` | `console` |
| C | `c` | `c` |
| C# | `csharp`, `c#`, `cs` | `csharp` |
| C++ | `cpp`, `c++` | `cpp` |
| CMake | `cmake` | `cmake` |
| CSS | `css` | `css` |
| CSS+Django/Jinja | `css+django`, `css+jinja` | `css+django` |
| Diff | `diff`, `udiff` | `diff` |
| Django/Jinja | `django`, `jinja` | `django` |
| Docker | `docker`, `dockerfile` | `docker` |
| Gettext Catalog | `pot`, `po` | `pot` |
| Go | `go`, `golang` | `go` |
| Groovy | `groovy` | `groovy` |
| Handlebars | `handlebars` | `handlebars` |
| HTML | `html` | `html` |
| HTML+Django/Jinja | `html+django`, `html+jinja`, `htmldjango` | `html+django` |
| HTML+Handlebars | `html+handlebars` | `html+handlebars` |
| INI | `ini`, `cfg`, `dosini` | `ini` |
| Java | `java` | `java` |
| JavaScript | `javascript`, `js` | `javascript` |
| JavaScript+Django/Jinja | `javascript+django`, `js+django`, `javascript+jinja`, `js+jinja` | `javascript+django` |
| JSON | `json`, `json-object` | `json` |
| JSX | `jsx`, `react` | `jsx` |
| Kotlin | `kotlin` | `kotlin` |
| Lua | `lua` | `lua` |
| Makefile | `make`, `makefile`, `mf`, `bsdmake` | `make` |
| Markdown | `markdown`, `md` | `markdown` |
| PHP | `php`, `php3`, `php4`, `php5` | `php` |
| Python | `python`, `py`, `sage`, `python3`, `py3`, `bazel`, `starlark`, `pyi` | `python` |
| Python console session | `pycon`, `python-console` | `pycon` |
| Python Traceback | `pytb`, `py3tb` | `pytb` |
| reStructuredText | `restructuredtext`, `rst`, `rest` | `restructuredtext` |
| Ruby | `ruby`, `rb`, `duby` | `ruby` |
| Rust | `rust`, `rs` | `rust` |
| SQL | `sql` | `sql` |
| SQL+Jinja | `sql+jinja` | `sql+jinja` |
| Swift | `swift` | `swift` |
| TeX | `tex`, `latex` | `tex` |
| Text only | `text` | (always) |
| TOML | `toml` | `toml` |
| TypeScript | `typescript`, `ts` | `typescript` |
| XML | `xml` | `xml` |
| XML+Django/Jinja | `xml+django`, `xml+jinja` | `xml+django` |
| YAML | `yaml`, `yml` | `yaml` |
| YAML+Jinja | `yaml+jinja`, `salt`, `sls` | `yaml+jinja` |
| Zig | `zig` | `zig` |
