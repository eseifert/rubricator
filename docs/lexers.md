# Lexers

rubricator has 600 of Pygments' lexers. Each is known by Pygments' name and aliases (`Lexer::by_name`), and is built with the Cargo feature named here: the 60 lexers on by default each with a feature of its own (the features in `default`), the others with a feature per module of Pygments (`lexers-*`, which also enables the module's lexers on by default); `all` enables every lexer. [design.md](design.md#lexers-on-by-default) says why these are on by default. The data of the others is in the crates `rubricator-data-1` to `-4` ([why](design.md#data-crates)), which Cargo downloads only for the features that need them. Written by `rubricator-gen`; do not edit.

## On by default

| Lexer | Aliases | Feature |
|---|---|---|
| Base Makefile | `basemake` | `basemake` |
| Bash | `bash`, `sh`, `ksh`, `zsh`, `shell`, `openrc` | `bash` |
| Bash Session | `console`, `shell-session` | `console` |
| BibTeX | `bibtex`, `bib` | `bibtex` |
| C | `c` | `c` |
| C# | `csharp`, `c#`, `cs` | `csharp` |
| C++ | `cpp`, `c++` | `cpp` |
| CMake | `cmake` | `cmake` |
| CSS | `css` | `css` |
| CSS+Django/Jinja | `css+django`, `css+jinja` | `css+django` |
| Dart | `dart` | `dart` |
| Diff | `diff`, `udiff` | `diff` |
| Django/Jinja | `django`, `jinja` | `django` |
| Docker | `docker`, `dockerfile`, `containerfile` | `docker` |
| GDScript | `gdscript`, `gd` | `gdscript` |
| Gettext Catalog | `pot`, `po` | `pot` |
| Go | `go`, `golang` | `go` |
| Groovy | `groovy` | `groovy` |
| Handlebars | `handlebars` | `handlebars` |
| HTML | `html` | `html` |
| HTML+Django/Jinja | `html+django`, `html+jinja`, `htmldjango` | `html+django` |
| HTML+Handlebars | `html+handlebars` | `html+handlebars` |
| HTTP | `http` | `http` |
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
| Matlab | `matlab` | `matlab` |
| Nix | `nixos`, `nix` | `nixos` |
| Perl | `perl`, `pl` | `perl` |
| PHP | `php`, `php3`, `php4`, `php5` | `php` |
| PowerShell | `powershell`, `pwsh`, `posh`, `ps1`, `psm1` | `powershell` |
| Python | `python`, `py`, `sage`, `python3`, `py3`, `bazel`, `starlark`, `pyi` | `python` |
| Python console session | `pycon`, `python-console` | `pycon` |
| Python Traceback | `pytb`, `py3tb` | `pytb` |
| reStructuredText | `restructuredtext`, `rst`, `rest` | `restructuredtext` |
| Ruby | `ruby`, `rb`, `duby` | `ruby` |
| Rust | `rust`, `rs` | `rust` |
| S | `splus`, `s`, `r` | `splus` |
| SQL | `sql` | `sql` |
| SQL+Jinja | `sql+jinja` | `sql+jinja` |
| Swift | `swift` | `swift` |
| Terraform | `terraform`, `tf`, `hcl` | `terraform` |
| TeX | `tex`, `latex` | `tex` |
| Text only | `text` | (always) |
| Text output | `output` | (always) |
| TOML | `toml` | `toml` |
| TypeScript | `typescript`, `ts` | `typescript` |
| VB.net | `vb.net`, `vbnet`, `lobas`, `oobas`, `sobas`, `visual-basic`, `visualbasic` | `vb.net` |
| XML | `xml` | `xml` |
| XML+Django/Jinja | `xml+django`, `xml+jinja` | `xml+django` |
| YAML | `yaml`, `yml` | `yaml` |
| YAML+Jinja | `yaml+jinja`, `salt`, `sls` | `yaml+jinja` |
| Zig | `zig` | `zig` |

## All lexers

| Lexer | Aliases | Feature |
|---|---|---|
| ABAP | `abap` | `lexers-business` |
| ABNF | `abnf` | `lexers-grammar_notation` |
| ActionScript | `actionscript`, `as` | `lexers-actionscript` |
| ActionScript 3 | `actionscript3`, `as3` | `lexers-actionscript` |
| Ada | `ada`, `ada95`, `ada2005` | `lexers-ada` |
| ADL | `adl` | `lexers-archetype` |
| Agda | `agda` | `lexers-haskell` |
| Aheui | `aheui` | `lexers-esoteric` |
| Alloy | `alloy` | `lexers-dsls` |
| AmbientTalk | `ambienttalk`, `ambienttalk/2`, `at` | `lexers-ambient` |
| AMDGPU | `amdgpu` | `lexers-amdgpu` |
| Ampl | `ampl` | `lexers-ampl` |
| Angular2 | `ng2` | `lexers-templates` |
| ANSYS parametric design language | `ansys`, `apdl` | `lexers-apdlexer` |
| ANTLR | `antlr` | `lexers-parsers` |
| ANTLR With ActionScript Target | `antlr-actionscript`, `antlr-as` | `lexers-parsers` |
| ANTLR With C# Target | `antlr-csharp`, `antlr-c#` | `lexers-parsers` |
| ANTLR With CPP Target | `antlr-cpp` | `lexers-parsers` |
| ANTLR With Java Target | `antlr-java` | `lexers-parsers` |
| ANTLR With ObjectiveC Target | `antlr-objc` | `lexers-parsers` |
| ANTLR With Perl Target | `antlr-perl` | `lexers-parsers` |
| ANTLR With Python Target | `antlr-python` | `lexers-parsers` |
| ANTLR With Ruby Target | `antlr-ruby`, `antlr-rb` | `lexers-parsers` |
| ApacheConf | `apacheconf`, `aconf`, `apache` | `lexers-configs` |
| APL | `apl` | `lexers-apl` |
| AppleScript | `applescript` | `lexers-scripting` |
| Arduino | `arduino` | `lexers-c_like` |
| Arrow | `arrow` | `lexers-arrow` |
| Arturo | `arturo`, `art` | `lexers-arturo` |
| ASCII armored | `asc`, `pem` | `lexers-asc` |
| ASN.1 | `asn1` | `lexers-asn1` |
| AspectJ | `aspectj` | `lexers-jvm` |
| aspx-cs | `aspx-cs` | `lexers-dotnet` |
| aspx-vb | `aspx-vb` | `lexers-dotnet` |
| Asymptote | `asymptote`, `asy` | `lexers-graphics` |
| Augeas | `augeas` | `lexers-configs` |
| autohotkey | `autohotkey`, `ahk` | `lexers-automation` |
| AutoIt | `autoit` | `lexers-automation` |
| Awk | `awk`, `gawk`, `mawk`, `nawk` | `lexers-textedit` |
| BARE | `bare` | `lexers-bare` |
| Base Makefile | `basemake` | `basemake` |
| Bash | `bash`, `sh`, `ksh`, `zsh`, `shell`, `openrc` | `bash` |
| Bash Session | `console`, `shell-session` | `console` |
| Batchfile | `batch`, `bat`, `dosbatch`, `winbatch` | `lexers-shell` |
| BBC Basic | `bbcbasic` | `lexers-basic` |
| BBCode | `bbcode` | `lexers-markup` |
| BC | `bc` | `lexers-algebra` |
| Bdd | `bdd` | `lexers-bdd` |
| Befunge | `befunge` | `lexers-esoteric` |
| Berry | `berry`, `be` | `lexers-berry` |
| BibTeX | `bibtex`, `bib` | `bibtex` |
| BitBake | `bitbake` | `lexers-bitbake` |
| BlitzBasic | `blitzbasic`, `b3d`, `bplus` | `lexers-basic` |
| BlitzMax | `blitzmax`, `bmax` | `lexers-basic` |
| Blueprint | `blueprint` | `lexers-blueprint` |
| BNF | `bnf` | `lexers-grammar_notation` |
| Boa | `boa` | `lexers-boa` |
| Boo | `boo` | `lexers-dotnet` |
| Boogie | `boogie` | `lexers-verification` |
| BQN | `bqn` | `lexers-bqn` |
| Brainfuck | `brainfuck`, `bf` | `lexers-esoteric` |
| BST | `bst`, `bst-pybtex` | `lexers-bibtex` |
| BUGS | `bugs`, `winbugs`, `openbugs` | `lexers-modeling` |
| C | `c` | `c` |
| C# | `csharp`, `c#`, `cs` | `csharp` |
| C++ | `cpp`, `c++` | `cpp` |
| c-objdump | `c-objdump` | `lexers-asm` |
| ca65 assembler | `ca65` | `lexers-asm` |
| Caddyfile | `caddyfile`, `caddy` | `lexers-configs` |
| cADL | `cadl` | `lexers-archetype` |
| CAmkES | `camkes`, `idl4` | `lexers-esoteric` |
| Cap'n Proto | `capnp` | `lexers-capnproto` |
| CapDL | `capdl` | `lexers-esoteric` |
| Carbon | `carbon` | `lexers-carbon` |
| CBM BASIC V2 | `cbmbas` | `lexers-basic` |
| CDDL | `cddl` | `lexers-cddl` |
| CEL | `cel` | `lexers-cel` |
| Ceylon | `ceylon` | `lexers-jvm` |
| CFEngine3 | `cfengine3`, `cf3` | `lexers-configs` |
| cfstatement | `cfs` | `lexers-templates` |
| ChaiScript | `chaiscript`, `chai` | `lexers-scripting` |
| Chapel | `chapel`, `chpl` | `lexers-chapel` |
| Charmci | `charmci` | `lexers-c_like` |
| Cheetah | `cheetah`, `spitfire` | `lexers-templates` |
| Cirru | `cirru` | `lexers-webmisc` |
| Clay | `clay` | `lexers-c_like` |
| Clean | `clean` | `lexers-clean` |
| Clojure | `clojure`, `clj` | `lexers-jvm` |
| ClojureScript | `clojurescript`, `cljs` | `lexers-jvm` |
| CMake | `cmake` | `cmake` |
| COBOL | `cobol` | `lexers-business` |
| COBOLFree | `cobolfree` | `lexers-business` |
| CodeQL | `codeql`, `ql` | `lexers-codeql` |
| CoffeeScript | `coffeescript`, `coffee-script`, `coffee` | `lexers-javascript` |
| Coldfusion CFC | `cfc` | `lexers-templates` |
| Coldfusion HTML | `cfm` | `lexers-templates` |
| COMAL-80 | `comal`, `comal80` | `lexers-comal` |
| Common Lisp | `common-lisp`, `cl`, `lisp` | `lexers-lisp` |
| Component Pascal | `componentpascal`, `cp` | `lexers-oberon` |
| cplint | `cplint` | `lexers-cplint` |
| cpp-objdump | `cpp-objdump`, `c++-objdumb`, `cxx-objdump` | `lexers-asm` |
| CPSA | `cpsa` | `lexers-lisp` |
| Crmsh | `crmsh`, `pcmk` | `lexers-dsls` |
| Croc | `croc` | `lexers-d` |
| Cryptol | `cryptol`, `cry` | `lexers-haskell` |
| Crystal | `cr`, `crystal` | `lexers-crystal` |
| Csound Document | `csound-document`, `csound-csd` | `lexers-csound` |
| Csound Orchestra | `csound`, `csound-orc` | `lexers-csound` |
| Csound Score | `csound-score`, `csound-sco` | `lexers-csound` |
| CSS | `css` | `css` |
| CSS+Django/Jinja | `css+django`, `css+jinja` | `css+django` |
| CSS+Genshi Text | `css+genshitext`, `css+genshi` | `lexers-templates` |
| CSS+Lasso | `css+lasso` | `lexers-templates` |
| CSS+Mako | `css+mako` | `lexers-templates` |
| CSS+mozpreproc | `css+mozpreproc` | `lexers-markup` |
| CSS+Myghty | `css+myghty` | `lexers-templates` |
| CSS+PHP | `css+php` | `lexers-templates` |
| CSS+Ruby | `css+ruby`, `css+erb` | `lexers-templates` |
| CSS+Smarty | `css+smarty` | `lexers-templates` |
| CSS+UL4 | `css+ul4` | `lexers-ul4` |
| CUDA | `cuda`, `cu` | `lexers-c_like` |
| Cypher | `cypher` | `lexers-graph` |
| Cython | `cython`, `pyx`, `pyrex` | `lexers-python` |
| D | `d` | `lexers-d` |
| d-objdump | `d-objdump` | `lexers-asm` |
| Darcs Patch | `dpatch` | `lexers-diff` |
| Dart | `dart` | `dart` |
| DASM16 | `dasm16` | `lexers-asm` |
| Dax | `dax` | `lexers-dax` |
| Debian Control file | `debcontrol`, `control` | `lexers-installers` |
| Debian Sourcelist | `debsources`, `sourceslist`, `sources.list` | `lexers-installers` |
| Debian Sources file | `debian.sources` | `lexers-installers` |
| Delphi | `delphi`, `pas`, `pascal`, `objectpascal` | `lexers-pascal` |
| Desktop file | `desktop` | `lexers-configs` |
| Devicetree | `devicetree`, `dts` | `lexers-devicetree` |
| dg | `dg` | `lexers-python` |
| Diff | `diff`, `udiff` | `diff` |
| Django/Jinja | `django`, `jinja` | `django` |
| Docker | `docker`, `dockerfile`, `containerfile` | `docker` |
| DTD | `dtd` | `lexers-html` |
| Duel | `duel`, `jbst`, `jsonml+bst` | `lexers-webmisc` |
| Dylan | `dylan` | `lexers-dylan` |
| Dylan session | `dylan-console`, `dylan-repl` | `lexers-dylan` |
| DylanLID | `dylan-lid`, `lid` | `lexers-dylan` |
| E-mail | `email`, `eml` | `lexers-email` |
| Earl Grey | `earl-grey`, `earlgrey`, `eg` | `lexers-javascript` |
| Easytrieve | `easytrieve` | `lexers-scripting` |
| EBNF | `ebnf` | `lexers-parsers` |
| eC | `ec` | `lexers-c_like` |
| ECL | `ecl` | `lexers-ecl` |
| Eiffel | `eiffel` | `lexers-eiffel` |
| Elixir | `elixir`, `ex`, `exs` | `lexers-erlang` |
| Elixir iex session | `iex` | `lexers-erlang` |
| Elm | `elm` | `lexers-elm` |
| Elpi | `elpi` | `lexers-elpi` |
| EmacsLisp | `emacs-lisp`, `elisp`, `emacs` | `lexers-lisp` |
| Embedded Ragel | `ragel-em` | `lexers-parsers` |
| ERB | `erb` | `lexers-templates` |
| Erlang | `erlang` | `lexers-erlang` |
| Erlang erl session | `erl` | `lexers-erlang` |
| Evoque | `evoque` | `lexers-templates` |
| execline | `execline` | `lexers-shell` |
| Ezhil | `ezhil` | `lexers-ezhil` |
| F# | `fsharp`, `f#` | `lexers-dotnet` |
| Factor | `factor` | `lexers-factor` |
| Fancy | `fancy`, `fy` | `lexers-ruby` |
| Fantom | `fan` | `lexers-fantom` |
| Felix | `felix`, `flx` | `lexers-felix` |
| Fennel | `fennel`, `fnl` | `lexers-lisp` |
| Fift | `fift`, `fif` | `lexers-fift` |
| Fish | `fish`, `fishshell` | `lexers-shell` |
| Flatline | `flatline` | `lexers-dsls` |
| FloScript | `floscript`, `flo` | `lexers-floscript` |
| Forth | `forth` | `lexers-forth` |
| Fortran | `fortran`, `f90` | `lexers-fortran` |
| FortranFixed | `fortranfixed` | `lexers-fortran` |
| FoxPro | `foxpro`, `vfp`, `clipper`, `xbase` | `lexers-foxpro` |
| Freefem | `freefem` | `lexers-freefem` |
| FStar | `fstar` | `lexers-ml` |
| FunC | `func`, `fc` | `lexers-func` |
| Futhark | `futhark` | `lexers-futhark` |
| g-code | `gcode` | `lexers-gcodelexer` |
| GAP | `gap` | `lexers-algebra` |
| GAP session | `gap-console`, `gap-repl` | `lexers-algebra` |
| GAS | `gas`, `asm` | `lexers-asm` |
| GDScript | `gdscript`, `gd` | `gdscript` |
| Genshi | `genshi`, `kid`, `xml+genshi`, `xml+kid` | `lexers-templates` |
| Genshi Text | `genshitext` | `lexers-templates` |
| Gettext Catalog | `pot`, `po` | `pot` |
| Gherkin | `gherkin`, `cucumber` | `lexers-testing` |
| Gleam | `gleam` | `lexers-gleam` |
| GLSL | `glsl` | `lexers-graphics` |
| Gnuplot | `gnuplot` | `lexers-graphics` |
| Go | `go`, `golang` | `go` |
| Golo | `golo` | `lexers-jvm` |
| GoodData-CL | `gooddata-cl` | `lexers-business` |
| GoogleSQL | `googlesql`, `zetasql` | `lexers-sql` |
| Gosu | `gosu` | `lexers-jvm` |
| Gosu Template | `gst` | `lexers-jvm` |
| GraphQL | `graphql` | `lexers-graphql` |
| Graphviz | `graphviz`, `dot` | `lexers-graphviz` |
| Groff | `groff`, `nroff`, `man` | `lexers-markup` |
| Groovy | `groovy` | `groovy` |
| GSQL | `gsql` | `lexers-gsql` |
| Haml | `haml` | `lexers-html` |
| Handlebars | `handlebars` | `handlebars` |
| Hare | `hare` | `lexers-hare` |
| Haskell | `haskell`, `hs` | `lexers-haskell` |
| Haxe | `haxe`, `hxsl`, `hx` | `lexers-haxe` |
| Hexdump | `hexdump` | `lexers-hexdump` |
| HLSL | `hlsl` | `lexers-graphics` |
| HSAIL | `hsail`, `hsa` | `lexers-asm` |
| Hspec | `hspec` | `lexers-haskell` |
| HTML | `html` | `html` |
| HTML + Angular2 | `html+ng2` | `lexers-templates` |
| HTML+Cheetah | `html+cheetah`, `html+spitfire`, `htmlcheetah` | `lexers-templates` |
| HTML+Django/Jinja | `html+django`, `html+jinja`, `htmldjango` | `html+django` |
| HTML+Evoque | `html+evoque` | `lexers-templates` |
| HTML+Genshi | `html+genshi`, `html+kid` | `lexers-templates` |
| HTML+Handlebars | `html+handlebars` | `html+handlebars` |
| HTML+Lasso | `html+lasso` | `lexers-templates` |
| HTML+Mako | `html+mako` | `lexers-templates` |
| HTML+Myghty | `html+myghty` | `lexers-templates` |
| HTML+PHP | `html+php` | `lexers-templates` |
| HTML+Smarty | `html+smarty` | `lexers-templates` |
| HTML+Twig | `html+twig` | `lexers-templates` |
| HTML+UL4 | `html+ul4` | `lexers-ul4` |
| HTML+Velocity | `html+velocity` | `lexers-templates` |
| HTTP | `http` | `http` |
| Hxml | `haxeml`, `hxml` | `lexers-haxe` |
| Hy | `hylang`, `hy` | `lexers-lisp` |
| Hybris | `hybris` | `lexers-scripting` |
| Icon | `icon` | `lexers-unicon` |
| IDL | `idl` | `lexers-idl` |
| Idris | `idris`, `idr` | `lexers-haskell` |
| Igor | `igor`, `igorpro` | `lexers-igor` |
| Inform 6 | `inform6`, `i6` | `lexers-int_fiction` |
| Inform 6 template | `i6t` | `lexers-int_fiction` |
| Inform 7 | `inform7`, `i7` | `lexers-int_fiction` |
| INI | `ini`, `cfg`, `dosini` | `ini` |
| Io | `io` | `lexers-iolang` |
| Ioke | `ioke`, `ik` | `lexers-jvm` |
| IRC logs | `irc` | `lexers-textfmts` |
| Isabelle | `isabelle` | `lexers-theorem` |
| J | `j` | `lexers-j` |
| JAGS | `jags` | `lexers-modeling` |
| Janet | `janet` | `lexers-lisp` |
| Jasmin | `jasmin`, `jasminxt` | `lexers-jvm` |
| Java | `java` | `java` |
| Java Server Page | `jsp` | `lexers-templates` |
| JavaScript | `javascript`, `js` | `javascript` |
| JavaScript+Cheetah | `javascript+cheetah`, `js+cheetah`, `javascript+spitfire`, `js+spitfire` | `lexers-templates` |
| JavaScript+Django/Jinja | `javascript+django`, `js+django`, `javascript+jinja`, `js+jinja` | `javascript+django` |
| JavaScript+Genshi Text | `js+genshitext`, `js+genshi`, `javascript+genshitext`, `javascript+genshi` | `lexers-templates` |
| JavaScript+Lasso | `javascript+lasso`, `js+lasso` | `lexers-templates` |
| JavaScript+Mako | `javascript+mako`, `js+mako` | `lexers-templates` |
| Javascript+mozpreproc | `javascript+mozpreproc` | `lexers-markup` |
| JavaScript+Myghty | `javascript+myghty`, `js+myghty` | `lexers-templates` |
| JavaScript+PHP | `javascript+php`, `js+php` | `lexers-templates` |
| JavaScript+Ruby | `javascript+ruby`, `js+ruby`, `javascript+erb`, `js+erb` | `lexers-templates` |
| JavaScript+Smarty | `javascript+smarty`, `js+smarty` | `lexers-templates` |
| Javascript+UL4 | `js+ul4` | `lexers-ul4` |
| JCL | `jcl` | `lexers-scripting` |
| JMESPath | `jmespath`, `jp` | `lexers-jmespath` |
| JSGF | `jsgf` | `lexers-grammar_notation` |
| JSLT | `jslt` | `lexers-jslt` |
| JSON | `json`, `json-object` | `json` |
| JSON-LD | `jsonld`, `json-ld` | `lexers-data` |
| JSON5 | `json5` | `lexers-json5` |
| Jsonnet | `jsonnet` | `lexers-jsonnet` |
| JSX | `jsx`, `react` | `jsx` |
| Julia | `julia`, `jl` | `lexers-julia` |
| Julia console | `jlcon`, `julia-repl` | `lexers-julia` |
| Juttle | `juttle` | `lexers-javascript` |
| K | `k` | `lexers-q` |
| Kal | `kal` | `lexers-javascript` |
| Kconfig | `kconfig`, `menuconfig`, `linux-config`, `kernel-config` | `lexers-configs` |
| Kernel log | `kmsg`, `dmesg` | `lexers-textfmts` |
| Koka | `koka` | `lexers-haskell` |
| Kotlin | `kotlin` | `kotlin` |
| Kuin | `kuin` | `lexers-kuin` |
| Kusto | `kql`, `kusto` | `lexers-kusto` |
| Lasso | `lasso`, `lassoscript` | `lexers-javascript` |
| LDAP configuration file | `ldapconf`, `ldaprc` | `lexers-ldap` |
| LDIF | `ldif` | `lexers-ldap` |
| Lean | `lean`, `lean3` | `lexers-lean` |
| Lean4 | `lean4` | `lexers-lean` |
| LessCss | `less` | `lexers-css` |
| Lighttpd configuration file | `lighttpd`, `lighty` | `lexers-configs` |
| LilyPond | `lilypond` | `lexers-lilypond` |
| Limbo | `limbo` | `lexers-inferno` |
| liquid | `liquid` | `lexers-templates` |
| Literate Agda | `literate-agda`, `lagda` | `lexers-haskell` |
| Literate Cryptol | `literate-cryptol`, `lcryptol`, `lcry` | `lexers-haskell` |
| Literate Haskell | `literate-haskell`, `lhaskell`, `lhs` | `lexers-haskell` |
| Literate Idris | `literate-idris`, `lidris`, `lidr` | `lexers-haskell` |
| LiveScript | `livescript`, `live-script` | `lexers-javascript` |
| LLVM | `llvm` | `lexers-asm` |
| LLVM-MIR | `llvm-mir` | `lexers-asm` |
| LLVM-MIR Body | `llvm-mir-body` | `lexers-asm` |
| Logos | `logos` | `lexers-objective` |
| Logtalk | `logtalk` | `lexers-prolog` |
| LSL | `lsl` | `lexers-scripting` |
| Lua | `lua` | `lua` |
| Luau | `luau` | `lexers-scripting` |
| Macaulay2 | `macaulay2` | `lexers-macaulay2` |
| Makefile | `make`, `makefile`, `mf`, `bsdmake` | `make` |
| Mako | `mako` | `lexers-templates` |
| Maple | `maple` | `lexers-maple` |
| MAQL | `maql` | `lexers-business` |
| Markdown | `markdown`, `md` | `markdown` |
| Mask | `mask` | `lexers-javascript` |
| Mason | `mason` | `lexers-templates` |
| Mathematica | `mathematica`, `mma`, `nb`, `wl`, `wolfram` | `lexers-algebra` |
| Matlab | `matlab` | `matlab` |
| Matlab session | `matlabsession` | `lexers-matlab` |
| Maxima | `maxima`, `macsyma` | `lexers-maxima` |
| MCFunction | `mcfunction`, `mcf` | `lexers-minecraft` |
| MCSchema | `mcschema` | `lexers-minecraft` |
| Meson | `meson`, `meson.build` | `lexers-meson` |
| MIME | `mime` | `lexers-mime` |
| MiniD | `minid` | `lexers-d` |
| MiniScript | `miniscript`, `ms` | `lexers-scripting` |
| MIPS | `mips` | `lexers-mips` |
| Modelica | `modelica` | `lexers-modeling` |
| Modula-2 | `modula2`, `m2` | `lexers-modula2` |
| MoinMoin/Trac Wiki markup | `trac-wiki`, `moin` | `lexers-markup` |
| Mojo | `mojo`, `🔥` | `lexers-mojo` |
| Monkey | `monkey` | `lexers-basic` |
| Monte | `monte` | `lexers-monte` |
| MOOCode | `moocode`, `moo` | `lexers-scripting` |
| MoonScript | `moonscript`, `moon` | `lexers-scripting` |
| Mosel | `mosel` | `lexers-mosel` |
| mozhashpreproc | `mozhashpreproc` | `lexers-markup` |
| mozpercentpreproc | `mozpercentpreproc` | `lexers-markup` |
| MQL | `mql`, `mq4`, `mq5`, `mql4`, `mql5` | `lexers-c_like` |
| Mscgen | `mscgen`, `msc` | `lexers-dsls` |
| MSDOS Session | `doscon` | `lexers-shell` |
| MuPAD | `mupad` | `lexers-algebra` |
| MXML | `mxml` | `lexers-actionscript` |
| Myghty | `myghty` | `lexers-templates` |
| MySQL | `mysql` | `lexers-sql` |
| NASM | `nasm` | `lexers-asm` |
| NCL | `ncl` | `lexers-ncl` |
| Nemerle | `nemerle` | `lexers-dotnet` |
| nesC | `nesc` | `lexers-c_like` |
| NestedText | `nestedtext`, `nt` | `lexers-configs` |
| NewLisp | `newlisp` | `lexers-lisp` |
| Newspeak | `newspeak` | `lexers-smalltalk` |
| Nginx configuration file | `nginx` | `lexers-configs` |
| Nimrod | `nimrod`, `nim` | `lexers-nimrod` |
| Nit | `nit` | `lexers-nit` |
| Nix | `nixos`, `nix` | `nixos` |
| Node.js REPL console session | `nodejsrepl` | `lexers-javascript` |
| Notmuch | `notmuch` | `lexers-textfmts` |
| NSIS | `nsis`, `nsi`, `nsh` | `lexers-installers` |
| Numba_IR | `numba_ir`, `numbair` | `lexers-numbair` |
| NumPy | `numpy` | `lexers-python` |
| NuSMV | `nusmv` | `lexers-smv` |
| objdump | `objdump` | `lexers-asm` |
| objdump-nasm | `objdump-nasm` | `lexers-asm` |
| Objective-C | `objective-c`, `objectivec`, `obj-c`, `objc` | `lexers-objective` |
| Objective-C++ | `objective-c++`, `objectivec++`, `obj-c++`, `objc++` | `lexers-objective` |
| Objective-J | `objective-j`, `objectivej`, `obj-j`, `objj` | `lexers-javascript` |
| OCaml | `ocaml` | `lexers-ml` |
| Octave | `octave` | `lexers-matlab` |
| ODIN | `odin` | `lexers-archetype` |
| OMG Interface Definition Language | `omg-idl` | `lexers-c_like` |
| Ooc | `ooc` | `lexers-ooc` |
| Opa | `opa` | `lexers-ml` |
| OpenEdge ABL | `openedge`, `abl`, `progress` | `lexers-business` |
| OpenSCAD | `openscad` | `lexers-openscad` |
| Org Mode | `org`, `orgmode`, `org-mode` | `lexers-markup` |
| PacmanConf | `pacmanconf` | `lexers-configs` |
| Pan | `pan` | `lexers-dsls` |
| ParaSail | `parasail` | `lexers-parasail` |
| Pawn | `pawn` | `lexers-pawn` |
| PDDL | `pddl` | `lexers-pddl` |
| PEG | `peg` | `lexers-grammar_notation` |
| Perl | `perl`, `pl` | `perl` |
| Perl6 | `perl6`, `pl6`, `raku` | `lexers-perl` |
| Phix | `phix` | `lexers-phix` |
| PHP | `php`, `php3`, `php4`, `php5` | `php` |
| Pig | `pig` | `lexers-jvm` |
| Pike | `pike` | `lexers-c_like` |
| PkgConfig | `pkgconfig` | `lexers-configs` |
| PL/pgSQL | `plpgsql` | `lexers-sql` |
| Pointless | `pointless` | `lexers-pointless` |
| Pony | `pony` | `lexers-pony` |
| Portugol | `portugol` | `lexers-pascal` |
| PostgreSQL console (psql) | `psql`, `postgresql-console`, `postgres-console` | `lexers-sql` |
| PostgreSQL EXPLAIN dialect | `postgres-explain` | `lexers-sql` |
| PostgreSQL SQL dialect | `postgresql`, `postgres` | `lexers-sql` |
| PostScript | `postscript`, `postscr` | `lexers-graphics` |
| POVRay | `pov` | `lexers-graphics` |
| PowerShell | `powershell`, `pwsh`, `posh`, `ps1`, `psm1` | `powershell` |
| PowerShell Session | `pwsh-session`, `ps1con` | `lexers-shell` |
| Praat | `praat` | `lexers-praat` |
| Procfile | `procfile` | `lexers-procfile` |
| Prolog | `prolog` | `lexers-prolog` |
| Promela | `promela` | `lexers-c_like` |
| PromQL | `promql` | `lexers-promql` |
| Properties | `properties`, `jproperties` | `lexers-configs` |
| Protocol Buffer | `protobuf`, `proto` | `lexers-dsls` |
| PRQL | `prql` | `lexers-prql` |
| PsySH console session for PHP | `psysh` | `lexers-php` |
| PTX | `ptx` | `lexers-ptx` |
| Pug | `pug`, `jade` | `lexers-html` |
| Puppet | `puppet` | `lexers-dsls` |
| PureScript | `purescript`, `purs` | `lexers-purescript` |
| PyPy Log | `pypylog`, `pypy` | `lexers-console` |
| Python | `python`, `py`, `sage`, `python3`, `py3`, `bazel`, `starlark`, `pyi` | `python` |
| Python 2.x | `python2`, `py2` | `lexers-python` |
| Python 2.x Traceback | `py2tb` | `lexers-python` |
| Python console session | `pycon`, `python-console` | `pycon` |
| Python Traceback | `pytb`, `py3tb` | `pytb` |
| Python+UL4 | `py+ul4` | `lexers-ul4` |
| Q | `q` | `lexers-q` |
| QBasic | `qbasic`, `basic` | `lexers-basic` |
| Qlik | `qlik`, `qlikview`, `qliksense`, `qlikscript` | `lexers-qlik` |
| QML | `qml`, `qbs` | `lexers-webmisc` |
| QVTO | `qvto`, `qvt` | `lexers-qvt` |
| Racket | `racket`, `rkt` | `lexers-lisp` |
| Ragel | `ragel` | `lexers-parsers` |
| Ragel in C Host | `ragel-c` | `lexers-parsers` |
| Ragel in CPP Host | `ragel-cpp` | `lexers-parsers` |
| Ragel in D Host | `ragel-d` | `lexers-parsers` |
| Ragel in Java Host | `ragel-java` | `lexers-parsers` |
| Ragel in Objective C Host | `ragel-objc` | `lexers-parsers` |
| Ragel in Ruby Host | `ragel-ruby`, `ragel-rb` | `lexers-parsers` |
| RConsole | `rconsole`, `rout` | `lexers-r` |
| Rd | `rd` | `lexers-r` |
| ReasonML | `reasonml`, `reason` | `lexers-ml` |
| REBOL | `rebol` | `lexers-rebol` |
| Red | `red`, `red/system` | `lexers-rebol` |
| Redcode | `redcode` | `lexers-esoteric` |
| reg | `registry` | `lexers-configs` |
| Rego | `rego` | `lexers-rego` |
| Relax-NG Compact | `rng-compact`, `rnc` | `lexers-rnc` |
| Rell | `rell` | `lexers-rell` |
| ResourceBundle | `resourcebundle`, `resource` | `lexers-resource` |
| reStructuredText | `restructuredtext`, `rst`, `rest` | `restructuredtext` |
| Rexx | `rexx`, `arexx` | `lexers-scripting` |
| RHTML | `rhtml`, `html+erb`, `html+ruby` | `lexers-templates` |
| Ride | `ride` | `lexers-ride` |
| Rita | `rita` | `lexers-rita` |
| Roboconf Graph | `roboconf-graph` | `lexers-roboconf` |
| Roboconf Instances | `roboconf-instances` | `lexers-roboconf` |
| RobotFramework | `robotframework` | `lexers-robotframework` |
| Rocq Prover | `coq`, `rocq`, `rocq-prover` | `lexers-theorem` |
| RPMSpec | `spec` | `lexers-installers` |
| RQL | `rql` | `lexers-sql` |
| RSL | `rsl` | `lexers-dsls` |
| Ruby | `ruby`, `rb`, `duby` | `ruby` |
| Ruby irb session | `rbcon`, `irb` | `lexers-ruby` |
| Rust | `rust`, `rs` | `rust` |
| S | `splus`, `s`, `r` | `splus` |
| SARL | `sarl` | `lexers-jvm` |
| SAS | `sas` | `lexers-sas` |
| Sass | `sass` | `lexers-css` |
| Savi | `savi` | `lexers-savi` |
| Scala | `scala` | `lexers-jvm` |
| Scalate Server Page | `ssp` | `lexers-templates` |
| Scaml | `scaml` | `lexers-html` |
| scdoc | `scdoc`, `scd` | `lexers-scdoc` |
| Scheme | `scheme`, `scm` | `lexers-lisp` |
| Scilab | `scilab` | `lexers-matlab` |
| SCSS | `scss` | `lexers-css` |
| Sed | `sed`, `gsed`, `ssed` | `lexers-textedit` |
| Shen | `shen` | `lexers-lisp` |
| ShExC | `shexc`, `shex` | `lexers-rdf` |
| Sieve | `sieve` | `lexers-sieve` |
| Silver | `silver` | `lexers-verification` |
| Singularity | `singularity` | `lexers-configs` |
| Slash | `slash` | `lexers-slash` |
| Slim | `slim` | `lexers-webmisc` |
| Slurm | `slurm`, `sbatch` | `lexers-shell` |
| Smali | `smali` | `lexers-dalvik` |
| Smalltalk | `smalltalk`, `squeak`, `st` | `lexers-smalltalk` |
| SmartGameFormat | `sgf` | `lexers-sgf` |
| Smarty | `smarty` | `lexers-templates` |
| Smithy | `smithy` | `lexers-smithy` |
| SNBT | `snbt` | `lexers-minecraft` |
| Snobol | `snobol` | `lexers-snobol` |
| Snowball | `snowball` | `lexers-dsls` |
| Solidity | `solidity` | `lexers-solidity` |
| Soong | `androidbp`, `bp`, `soong` | `lexers-soong` |
| Sophia | `sophia` | `lexers-sophia` |
| SourcePawn | `sp` | `lexers-pawn` |
| SPARQL | `sparql` | `lexers-rdf` |
| Spice | `spice`, `spicelang` | `lexers-spice` |
| SQL | `sql` | `sql` |
| SQL+Jinja | `sql+jinja` | `sql+jinja` |
| sqlite3con | `sqlite3` | `lexers-sql` |
| SquidConf | `squidconf`, `squid.conf`, `squid` | `lexers-configs` |
| Srcinfo | `srcinfo` | `lexers-srcinfo` |
| Stan | `stan` | `lexers-modeling` |
| Standard ML | `sml` | `lexers-ml` |
| Stata | `stata`, `do` | `lexers-stata` |
| SuperCollider | `supercollider`, `sc` | `lexers-supercollider` |
| Swift | `swift` | `swift` |
| SWIG | `swig` | `lexers-c_like` |
| Systemd | `systemd` | `lexers-configs` |
| systemverilog | `systemverilog`, `sv` | `lexers-hdl` |
| TableGen | `tablegen`, `td` | `lexers-tablegen` |
| Tact | `tact` | `lexers-tact` |
| TADS 3 | `tads3` | `lexers-int_fiction` |
| Tal | `tal`, `uxntal` | `lexers-tal` |
| TAP | `tap` | `lexers-testing` |
| TASM | `tasm` | `lexers-asm` |
| Tcl | `tcl` | `lexers-tcl` |
| Tcsh | `tcsh`, `csh` | `lexers-shell` |
| Tcsh Session | `tcshcon` | `lexers-shell` |
| Tea | `tea` | `lexers-templates` |
| teal | `teal` | `lexers-teal` |
| Tera Term macro | `teratermmacro`, `teraterm`, `ttl` | `lexers-teraterm` |
| Termcap | `termcap` | `lexers-configs` |
| Terminfo | `terminfo` | `lexers-configs` |
| Terraform | `terraform`, `tf`, `hcl` | `terraform` |
| TeX | `tex`, `latex` | `tex` |
| Text only | `text` | (always) |
| Text output | `output` | (always) |
| ThingsDB | `ti`, `thingsdb` | `lexers-thingsdb` |
| Thrift | `thrift` | `lexers-dsls` |
| tiddler | `tid` | `lexers-markup` |
| Tl-b | `tlb` | `lexers-tlb` |
| TLS Presentation Language | `tls` | `lexers-tls` |
| Todotxt | `todotxt` | `lexers-textfmts` |
| TOML | `toml` | `toml` |
| TrafficScript | `trafficscript`, `rts` | `lexers-trafficscript` |
| Transact-SQL | `tsql`, `t-sql` | `lexers-sql` |
| Treetop | `treetop` | `lexers-parsers` |
| TSX | `tsx` | `lexers-jsx` |
| Turtle | `turtle` | `lexers-rdf` |
| Twig | `twig` | `lexers-templates` |
| TypeScript | `typescript`, `ts` | `typescript` |
| Typographic Number Theory | `tnt` | `lexers-tnt` |
| TypoScript | `typoscript` | `lexers-typoscript` |
| TypoScriptCssData | `typoscriptcssdata` | `lexers-typoscript` |
| TypoScriptHtmlData | `typoscripthtmldata` | `lexers-typoscript` |
| Typst | `typst` | `lexers-typst` |
| ucode | `ucode` | `lexers-unicon` |
| UL4 | `ul4` | `lexers-ul4` |
| Unicon | `unicon` | `lexers-unicon` |
| Unix/Linux config files | `unixconfig`, `linuxconfig` | `lexers-configs` |
| UrbiScript | `urbiscript` | `lexers-urbi` |
| urlencoded | `urlencoded` | `lexers-html` |
| USD | `usd`, `usda` | `lexers-usd` |
| Vala | `vala`, `vapi` | `lexers-c_like` |
| VB.net | `vb.net`, `vbnet`, `lobas`, `oobas`, `sobas`, `visual-basic`, `visualbasic` | `vb.net` |
| VBScript | `vbscript` | `lexers-basic` |
| VCL | `vcl` | `lexers-varnish` |
| VCLSnippets | `vclsnippets`, `vclsnippet` | `lexers-varnish` |
| VCTreeStatus | `vctreestatus` | `lexers-console` |
| Velocity | `velocity` | `lexers-templates` |
| Verifpal | `verifpal` | `lexers-verifpal` |
| verilog | `verilog`, `v` | `lexers-hdl` |
| VGL | `vgl` | `lexers-dsls` |
| vhdl | `vhdl` | `lexers-hdl` |
| VimL | `vim` | `lexers-textedit` |
| Visual Prolog | `visualprolog` | `lexers-vip` |
| Visual Prolog Grammar | `visualprologgrammar` | `lexers-vip` |
| Vue | `vue` | `lexers-html` |
| Vyper | `vyper` | `lexers-vyper` |
| WDiff | `wdiff` | `lexers-diff` |
| Web IDL | `webidl` | `lexers-webidl` |
| WebAssembly | `wast`, `wat` | `lexers-webassembly` |
| WebGPU Shading Language | `wgsl` | `lexers-wgsl` |
| Whiley | `whiley` | `lexers-whiley` |
| Wikitext | `wikitext`, `mediawiki` | `lexers-markup` |
| World of Warcraft TOC | `wowtoc` | `lexers-wowtoc` |
| Wren | `wren` | `lexers-wren` |
| X++ | `xpp`, `x++` | `lexers-dotnet` |
| X10 | `x10`, `xten` | `lexers-x10` |
| XML | `xml` | `xml` |
| XML+Cheetah | `xml+cheetah`, `xml+spitfire` | `lexers-templates` |
| XML+Django/Jinja | `xml+django`, `xml+jinja` | `xml+django` |
| XML+Evoque | `xml+evoque` | `lexers-templates` |
| XML+Lasso | `xml+lasso` | `lexers-templates` |
| XML+Mako | `xml+mako` | `lexers-templates` |
| XML+Myghty | `xml+myghty` | `lexers-templates` |
| XML+PHP | `xml+php` | `lexers-templates` |
| XML+Ruby | `xml+ruby`, `xml+erb` | `lexers-templates` |
| XML+Smarty | `xml+smarty` | `lexers-templates` |
| XML+UL4 | `xml+ul4` | `lexers-ul4` |
| XML+Velocity | `xml+velocity` | `lexers-templates` |
| Xorg | `xorg.conf` | `lexers-xorg` |
| XQuery | `xquery`, `xqy`, `xq`, `xql`, `xqm` | `lexers-webmisc` |
| XSLT | `xslt` | `lexers-html` |
| Xtend | `xtend` | `lexers-jvm` |
| xtlang | `extempore` | `lexers-lisp` |
| XUL+mozpreproc | `xul+mozpreproc` | `lexers-markup` |
| YAML | `yaml`, `yml` | `yaml` |
| YAML+Jinja | `yaml+jinja`, `salt`, `sls` | `yaml+jinja` |
| YANG | `yang` | `lexers-yang` |
| YARA | `yara`, `yar` | `lexers-yara` |
| Zeek | `zeek`, `bro` | `lexers-dsls` |
| Zephir | `zephir` | `lexers-php` |
| Zig | `zig` | `zig` |
| Zone | `zone` | `lexers-dns` |
