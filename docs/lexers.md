# Lexers

rubricator has 248 of Pygments' lexers. Each is known by Pygments' name and aliases (`Lexer::by_name`), and is built with the Cargo feature named here; the features in `default` are on by default, and `all` enables every lexer. Written by `rubricator-gen`; do not edit.

| Lexer | Aliases | Feature |
|---|---|---|
| ABAP | `abap` | `lexers-business` |
| ABNF | `abnf` | `lexers-grammar_notation` |
| ActionScript | `actionscript`, `as` | `lexers-actionscript` |
| ActionScript 3 | `actionscript3`, `as3` | `lexers-actionscript` |
| Ada | `ada`, `ada95`, `ada2005` | `lexers-ada` |
| Agda | `agda` | `lexers-haskell` |
| Angular2 | `ng2` | `lexers-templates` |
| ANTLR | `antlr` | `lexers-parsers` |
| ANTLR With C# Target | `antlr-csharp`, `antlr-c#` | `lexers-parsers` |
| ANTLR With CPP Target | `antlr-cpp` | `lexers-parsers` |
| ANTLR With Java Target | `antlr-java` | `lexers-parsers` |
| ANTLR With Python Target | `antlr-python` | `lexers-parsers` |
| ApacheConf | `apacheconf`, `aconf`, `apache` | `lexers-configs` |
| AppleScript | `applescript` | `lexers-scripting` |
| ASCII armored | `asc`, `pem` | `lexers-asc` |
| ASN.1 | `asn1` | `lexers-asn1` |
| autohotkey | `autohotkey`, `ahk` | `lexers-automation` |
| AutoIt | `autoit` | `lexers-automation` |
| Awk | `awk`, `gawk`, `mawk`, `nawk` | `lexers-textedit` |
| Base Makefile | `basemake` | `basemake` |
| Bash | `bash`, `sh`, `ksh`, `zsh`, `shell`, `openrc` | `bash` |
| Bash Session | `console`, `shell-session` | `console` |
| Batchfile | `batch`, `bat`, `dosbatch`, `winbatch` | `lexers-shell` |
| BBCode | `bbcode` | `lexers-markup` |
| BitBake | `bitbake` | `lexers-bitbake` |
| BNF | `bnf` | `lexers-grammar_notation` |
| C | `c` | `c` |
| C# | `csharp`, `c#`, `cs` | `csharp` |
| C++ | `cpp`, `c++` | `cpp` |
| c-objdump | `c-objdump` | `lexers-asm` |
| Caddyfile | `caddyfile`, `caddy` | `lexers-configs` |
| Cap'n Proto | `capnp` | `lexers-capnproto` |
| CFEngine3 | `cfengine3`, `cf3` | `lexers-configs` |
| Chapel | `chapel`, `chpl` | `lexers-chapel` |
| Clojure | `clojure`, `clj` | `lexers-jvm` |
| ClojureScript | `clojurescript`, `cljs` | `lexers-jvm` |
| CMake | `cmake` | `cmake` |
| COBOL | `cobol` | `lexers-business` |
| COBOLFree | `cobolfree` | `lexers-business` |
| CodeQL | `codeql`, `ql` | `lexers-codeql` |
| CoffeeScript | `coffeescript`, `coffee-script`, `coffee` | `lexers-javascript` |
| cpp-objdump | `cpp-objdump`, `c++-objdumb`, `cxx-objdump` | `lexers-asm` |
| CSS | `css` | `css` |
| CSS+Django/Jinja | `css+django`, `css+jinja` | `css+django` |
| CSS+Mako | `css+mako` | `lexers-templates` |
| CSS+PHP | `css+php` | `lexers-templates` |
| Cypher | `cypher` | `lexers-graph` |
| Cython | `cython`, `pyx`, `pyrex` | `lexers-python` |
| D | `d` | `lexers-d` |
| Dart | `dart` | `lexers-javascript` |
| Dax | `dax` | `lexers-dax` |
| Debian Control file | `debcontrol`, `control` | `lexers-installers` |
| Debian Sourcelist | `debsources`, `sourceslist`, `sources.list` | `lexers-installers` |
| Debian Sources file | `debian.sources` | `lexers-installers` |
| Desktop file | `desktop` | `lexers-configs` |
| Devicetree | `devicetree`, `dts` | `lexers-devicetree` |
| Diff | `diff`, `udiff` | `diff` |
| Django/Jinja | `django`, `jinja` | `django` |
| Docker | `docker`, `dockerfile` | `docker` |
| DTD | `dtd` | `lexers-html` |
| EBNF | `ebnf` | `lexers-parsers` |
| Eiffel | `eiffel` | `lexers-eiffel` |
| Elm | `elm` | `lexers-elm` |
| Erlang | `erlang` | `lexers-erlang` |
| F# | `fsharp`, `f#` | `lexers-dotnet` |
| Factor | `factor` | `lexers-factor` |
| Fennel | `fennel`, `fnl` | `lexers-lisp` |
| Fish | `fish`, `fishshell` | `lexers-shell` |
| Forth | `forth` | `lexers-forth` |
| Fortran | `fortran`, `f90` | `lexers-fortran` |
| FoxPro | `foxpro`, `vfp`, `clipper`, `xbase` | `lexers-foxpro` |
| g-code | `gcode` | `lexers-gcodelexer` |
| GAS | `gas`, `asm` | `lexers-asm` |
| GDScript | `gdscript`, `gd` | `lexers-gdscript` |
| Gettext Catalog | `pot`, `po` | `pot` |
| Gherkin | `gherkin`, `cucumber` | `lexers-testing` |
| Gleam | `gleam` | `lexers-gleam` |
| GLSL | `glsl` | `lexers-graphics` |
| Gnuplot | `gnuplot` | `lexers-graphics` |
| Go | `go`, `golang` | `go` |
| GoogleSQL | `googlesql`, `zetasql` | `lexers-sql` |
| GraphQL | `graphql` | `lexers-graphql` |
| Graphviz | `graphviz`, `dot` | `lexers-graphviz` |
| Groff | `groff`, `nroff`, `man` | `lexers-markup` |
| Groovy | `groovy` | `groovy` |
| Handlebars | `handlebars` | `handlebars` |
| Haskell | `haskell`, `hs` | `lexers-haskell` |
| Hexdump | `hexdump` | `lexers-hexdump` |
| HLSL | `hlsl` | `lexers-graphics` |
| HTML | `html` | `html` |
| HTML + Angular2 | `html+ng2` | `lexers-templates` |
| HTML+Django/Jinja | `html+django`, `html+jinja`, `htmldjango` | `html+django` |
| HTML+Handlebars | `html+handlebars` | `html+handlebars` |
| HTML+Mako | `html+mako` | `lexers-templates` |
| HTML+PHP | `html+php` | `lexers-templates` |
| HTML+Twig | `html+twig` | `lexers-templates` |
| HTML+Velocity | `html+velocity` | `lexers-templates` |
| Hy | `hylang`, `hy` | `lexers-lisp` |
| Idris | `idris`, `idr` | `lexers-haskell` |
| INI | `ini`, `cfg`, `dosini` | `ini` |
| IRC logs | `irc` | `lexers-textfmts` |
| Isabelle | `isabelle` | `lexers-theorem` |
| Janet | `janet` | `lexers-lisp` |
| Java | `java` | `java` |
| JavaScript | `javascript`, `js` | `javascript` |
| JavaScript+Django/Jinja | `javascript+django`, `js+django`, `javascript+jinja`, `js+jinja` | `javascript+django` |
| JavaScript+Mako | `javascript+mako`, `js+mako` | `lexers-templates` |
| JavaScript+PHP | `javascript+php`, `js+php` | `lexers-templates` |
| JMESPath | `jmespath`, `jp` | `lexers-jmespath` |
| JSON | `json`, `json-object` | `json` |
| JSON5 | `json5` | `lexers-json5` |
| Jsonnet | `jsonnet` | `lexers-jsonnet` |
| JSX | `jsx`, `react` | `jsx` |
| Julia | `julia`, `jl` | `lexers-julia` |
| K | `k` | `lexers-q` |
| Kconfig | `kconfig`, `menuconfig`, `linux-config`, `kernel-config` | `lexers-configs` |
| Kernel log | `kmsg`, `dmesg` | `lexers-textfmts` |
| Kotlin | `kotlin` | `kotlin` |
| Kusto | `kql`, `kusto` | `lexers-kusto` |
| LDIF | `ldif` | `lexers-ldap` |
| Lean | `lean`, `lean3` | `lexers-lean` |
| Lean4 | `lean4` | `lexers-lean` |
| LessCss | `less` | `lexers-css` |
| Lighttpd configuration file | `lighttpd`, `lighty` | `lexers-configs` |
| liquid | `liquid` | `lexers-templates` |
| LiveScript | `livescript`, `live-script` | `lexers-javascript` |
| LLVM | `llvm` | `lexers-asm` |
| Lua | `lua` | `lua` |
| Makefile | `make`, `makefile`, `mf`, `bsdmake` | `make` |
| Mako | `mako` | `lexers-templates` |
| Markdown | `markdown`, `md` | `markdown` |
| Mathematica | `mathematica`, `mma`, `nb`, `wl`, `wolfram` | `lexers-algebra` |
| Maxima | `maxima`, `macsyma` | `lexers-maxima` |
| MCFunction | `mcfunction`, `mcf` | `lexers-minecraft` |
| Meson | `meson`, `meson.build` | `lexers-meson` |
| MIPS | `mips` | `lexers-mips` |
| Modelica | `modelica` | `lexers-modeling` |
| MoinMoin/Trac Wiki markup | `trac-wiki`, `moin` | `lexers-markup` |
| Mojo | `mojo`, `🔥` | `lexers-mojo` |
| MXML | `mxml` | `lexers-actionscript` |
| MySQL | `mysql` | `lexers-sql` |
| NASM | `nasm` | `lexers-asm` |
| Nginx configuration file | `nginx` | `lexers-configs` |
| Nimrod | `nimrod`, `nim` | `lexers-nimrod` |
| Nix | `nixos`, `nix` | `lexers-nix` |
| NSIS | `nsis`, `nsi`, `nsh` | `lexers-installers` |
| objdump | `objdump` | `lexers-asm` |
| objdump-nasm | `objdump-nasm` | `lexers-asm` |
| OCaml | `ocaml` | `lexers-ml` |
| Octave | `octave` | `lexers-matlab` |
| OpenEdge ABL | `openedge`, `abl`, `progress` | `lexers-business` |
| OpenSCAD | `openscad` | `lexers-openscad` |
| Org Mode | `org`, `orgmode`, `org-mode` | `lexers-markup` |
| PacmanConf | `pacmanconf` | `lexers-configs` |
| PEG | `peg` | `lexers-grammar_notation` |
| Perl | `perl`, `pl` | `lexers-perl` |
| PHP | `php`, `php3`, `php4`, `php5` | `php` |
| PkgConfig | `pkgconfig` | `lexers-configs` |
| PostScript | `postscript`, `postscr` | `lexers-graphics` |
| PowerShell | `powershell`, `pwsh`, `posh`, `ps1`, `psm1` | `lexers-shell` |
| Procfile | `procfile` | `lexers-procfile` |
| Prolog | `prolog` | `lexers-prolog` |
| PromQL | `promql` | `lexers-promql` |
| Properties | `properties`, `jproperties` | `lexers-configs` |
| Protocol Buffer | `protobuf`, `proto` | `lexers-dsls` |
| PRQL | `prql` | `lexers-prql` |
| PTX | `ptx` | `lexers-ptx` |
| Puppet | `puppet` | `lexers-dsls` |
| PureScript | `purescript`, `purs` | `lexers-purescript` |
| Python | `python`, `py`, `sage`, `python3`, `py3`, `bazel`, `starlark`, `pyi` | `python` |
| Python 2.x | `python2`, `py2` | `lexers-python` |
| Python 2.x Traceback | `py2tb` | `lexers-python` |
| Python console session | `pycon`, `python-console` | `pycon` |
| Python Traceback | `pytb`, `py3tb` | `pytb` |
| Q | `q` | `lexers-q` |
| QBasic | `qbasic`, `basic` | `lexers-basic` |
| Racket | `racket`, `rkt` | `lexers-lisp` |
| Rd | `rd` | `lexers-r` |
| ReasonML | `reasonml`, `reason` | `lexers-ml` |
| reg | `registry` | `lexers-configs` |
| Rego | `rego` | `lexers-rego` |
| reStructuredText | `restructuredtext`, `rst`, `rest` | `restructuredtext` |
| Rocq Prover | `coq`, `rocq`, `rocq-prover` | `lexers-theorem` |
| RPMSpec | `spec` | `lexers-installers` |
| Ruby | `ruby`, `rb`, `duby` | `ruby` |
| Rust | `rust`, `rs` | `rust` |
| S | `splus`, `s`, `r` | `lexers-r` |
| SAS | `sas` | `lexers-sas` |
| Scala | `scala` | `lexers-jvm` |
| Scilab | `scilab` | `lexers-matlab` |
| SCSS | `scss` | `lexers-css` |
| Sed | `sed`, `gsed`, `ssed` | `lexers-textedit` |
| Sieve | `sieve` | `lexers-sieve` |
| Smali | `smali` | `lexers-dalvik` |
| Smalltalk | `smalltalk`, `squeak`, `st` | `lexers-smalltalk` |
| Smithy | `smithy` | `lexers-smithy` |
| Solidity | `solidity` | `lexers-solidity` |
| SPARQL | `sparql` | `lexers-rdf` |
| SQL | `sql` | `sql` |
| SQL+Jinja | `sql+jinja` | `sql+jinja` |
| SquidConf | `squidconf`, `squid.conf`, `squid` | `lexers-configs` |
| Srcinfo | `srcinfo` | `lexers-srcinfo` |
| Stan | `stan` | `lexers-modeling` |
| Stata | `stata`, `do` | `lexers-stata` |
| SuperCollider | `supercollider`, `sc` | `lexers-supercollider` |
| Swift | `swift` | `swift` |
| Systemd | `systemd` | `lexers-configs` |
| systemverilog | `systemverilog`, `sv` | `lexers-hdl` |
| TableGen | `tablegen`, `td` | `lexers-tablegen` |
| TAP | `tap` | `lexers-testing` |
| TASM | `tasm` | `lexers-asm` |
| Tcl | `tcl` | `lexers-tcl` |
| Tcsh | `tcsh`, `csh` | `lexers-shell` |
| TeX | `tex`, `latex` | `tex` |
| Text only | `text` | (always) |
| Thrift | `thrift` | `lexers-dsls` |
| Todotxt | `todotxt` | `lexers-textfmts` |
| TOML | `toml` | `toml` |
| Transact-SQL | `tsql`, `t-sql` | `lexers-sql` |
| TSX | `tsx` | `lexers-jsx` |
| Twig | `twig` | `lexers-templates` |
| TypeScript | `typescript`, `ts` | `typescript` |
| Unix/Linux config files | `unixconfig`, `linuxconfig` | `lexers-configs` |
| urlencoded | `urlencoded` | `lexers-html` |
| USD | `usd`, `usda` | `lexers-usd` |
| Vala | `vala`, `vapi` | `lexers-c_like` |
| VB.net | `vb.net`, `vbnet`, `lobas`, `oobas`, `sobas`, `visual-basic`, `visualbasic` | `lexers-dotnet` |
| VBScript | `vbscript` | `lexers-basic` |
| Velocity | `velocity` | `lexers-templates` |
| verilog | `verilog`, `v` | `lexers-hdl` |
| vhdl | `vhdl` | `lexers-hdl` |
| Vue | `vue` | `lexers-html` |
| Vyper | `vyper` | `lexers-vyper` |
| WDiff | `wdiff` | `lexers-diff` |
| Web IDL | `webidl` | `lexers-webidl` |
| WebAssembly | `wast`, `wat` | `lexers-webassembly` |
| WebGPU Shading Language | `wgsl` | `lexers-wgsl` |
| XML | `xml` | `xml` |
| XML+Django/Jinja | `xml+django`, `xml+jinja` | `xml+django` |
| XML+PHP | `xml+php` | `lexers-templates` |
| Xorg | `xorg.conf` | `lexers-xorg` |
| YAML | `yaml`, `yml` | `yaml` |
| YAML+Jinja | `yaml+jinja`, `salt`, `sls` | `yaml+jinja` |
| YANG | `yang` | `lexers-yang` |
| YARA | `yara`, `yar` | `lexers-yara` |
| Zeek | `zeek`, `bro` | `lexers-dsls` |
| Zig | `zig` | `zig` |
| Zone | `zone` | `lexers-dns` |
