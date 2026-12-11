// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lexers: the data generated from Pygments' grammars by
//! `rubricator-gen` (`NAME.bin`), hand-written ones and those that
//! delegate to others, each behind its Cargo feature; do not edit.

#![allow(clippy::too_many_lines)]

#[allow(unused_imports)]
use crate::data::Data;
use crate::engine::{Info, Kind};

/// Pygments' `TextLexer`.
pub(crate) static TEXT: Info = Info {
    name: "Text only",
    aliases: &["text"],
    kind: Kind::Text,
};

#[cfg(feature = "lexers-business")]
pub(crate) static ABAP_DATA: Data = Data::new(include_bytes!("abap.bin"));
/// Pygments' `ABAPLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static ABAP: Info = Info {
    name: "ABAP",
    aliases: &["abap"],
    kind: Kind::Data(&ABAP_DATA),
};

#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static ABNF_DATA: Data = Data::new(include_bytes!("abnf.bin"));
/// Pygments' `AbnfLexer`.
#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static ABNF: Info = Info {
    name: "ABNF",
    aliases: &["abnf"],
    kind: Kind::Data(&ABNF_DATA),
};

#[cfg(feature = "lexers-actionscript")]
pub(crate) static ACTIONSCRIPT_DATA: Data = Data::new(include_bytes!("actionscript.bin"));
/// Pygments' `ActionScriptLexer`.
#[cfg(feature = "lexers-actionscript")]
pub(crate) static ACTIONSCRIPT: Info = Info {
    name: "ActionScript",
    aliases: &["actionscript", "as"],
    kind: Kind::Data(&ACTIONSCRIPT_DATA),
};

#[cfg(feature = "lexers-actionscript")]
pub(crate) static ACTIONSCRIPT3_DATA: Data = Data::new(include_bytes!("actionscript3.bin"));
/// Pygments' `ActionScript3Lexer`.
#[cfg(feature = "lexers-actionscript")]
pub(crate) static ACTIONSCRIPT3: Info = Info {
    name: "ActionScript 3",
    aliases: &["actionscript3", "as3"],
    kind: Kind::Data(&ACTIONSCRIPT3_DATA),
};

#[cfg(feature = "lexers-ada")]
pub(crate) static ADA_DATA: Data = Data::new(include_bytes!("ada.bin"));
/// Pygments' `AdaLexer`.
#[cfg(feature = "lexers-ada")]
pub(crate) static ADA: Info = Info {
    name: "Ada",
    aliases: &["ada", "ada95", "ada2005"],
    kind: Kind::Data(&ADA_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static AGDA_DATA: Data = Data::new(include_bytes!("agda.bin"));
/// Pygments' `AgdaLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static AGDA: Info = Info {
    name: "Agda",
    aliases: &["agda"],
    kind: Kind::Data(&AGDA_DATA),
};

#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_DATA: Data = Data::new(include_bytes!("antlr.bin"));
/// Pygments' `AntlrLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR: Info = Info {
    name: "ANTLR",
    aliases: &["antlr"],
    kind: Kind::Data(&ANTLR_DATA),
};

/// Pygments' `AntlrCppLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_CPP: Info = Info {
    name: "ANTLR With CPP Target",
    aliases: &["antlr-cpp"],
    kind: Kind::Delegate {
        root: &CPP,
        language: &ANTLR,
        needle: crate::Token::Other,
    },
};

/// Pygments' `AntlrCSharpLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_CSHARP: Info = Info {
    name: "ANTLR With C# Target",
    aliases: &["antlr-csharp", "antlr-c#"],
    kind: Kind::Delegate {
        root: &CSHARP,
        language: &ANTLR,
        needle: crate::Token::Other,
    },
};

/// Pygments' `AntlrJavaLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_JAVA: Info = Info {
    name: "ANTLR With Java Target",
    aliases: &["antlr-java"],
    kind: Kind::Delegate {
        root: &JAVA,
        language: &ANTLR,
        needle: crate::Token::Other,
    },
};

/// Pygments' `AntlrPythonLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_PYTHON: Info = Info {
    name: "ANTLR With Python Target",
    aliases: &["antlr-python"],
    kind: Kind::Delegate {
        root: &PYTHON,
        language: &ANTLR,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "lexers-configs")]
pub(crate) static APACHECONF_DATA: Data = Data::new(include_bytes!("apacheconf.bin"));
/// Pygments' `ApacheConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static APACHECONF: Info = Info {
    name: "ApacheConf",
    aliases: &["apacheconf", "aconf", "apache"],
    kind: Kind::Data(&APACHECONF_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static APPLESCRIPT_DATA: Data = Data::new(include_bytes!("applescript.bin"));
/// Pygments' `AppleScriptLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static APPLESCRIPT: Info = Info {
    name: "AppleScript",
    aliases: &["applescript"],
    kind: Kind::Data(&APPLESCRIPT_DATA),
};

#[cfg(feature = "lexers-asc")]
pub(crate) static ASC_DATA: Data = Data::new(include_bytes!("asc.bin"));
/// Pygments' `AscLexer`.
#[cfg(feature = "lexers-asc")]
pub(crate) static ASC: Info = Info {
    name: "ASCII armored",
    aliases: &["asc", "pem"],
    kind: Kind::Data(&ASC_DATA),
};

#[cfg(feature = "lexers-asn1")]
pub(crate) static ASN1_DATA: Data = Data::new(include_bytes!("asn1.bin"));
/// Pygments' `Asn1Lexer`.
#[cfg(feature = "lexers-asn1")]
pub(crate) static ASN1: Info = Info {
    name: "ASN.1",
    aliases: &["asn1"],
    kind: Kind::Data(&ASN1_DATA),
};

#[cfg(feature = "lexers-automation")]
pub(crate) static AUTOHOTKEY_DATA: Data = Data::new(include_bytes!("autohotkey.bin"));
/// Pygments' `AutohotkeyLexer`.
#[cfg(feature = "lexers-automation")]
pub(crate) static AUTOHOTKEY: Info = Info {
    name: "autohotkey",
    aliases: &["autohotkey", "ahk"],
    kind: Kind::Data(&AUTOHOTKEY_DATA),
};

#[cfg(feature = "lexers-automation")]
pub(crate) static AUTOIT_DATA: Data = Data::new(include_bytes!("autoit.bin"));
/// Pygments' `AutoItLexer`.
#[cfg(feature = "lexers-automation")]
pub(crate) static AUTOIT: Info = Info {
    name: "AutoIt",
    aliases: &["autoit"],
    kind: Kind::Data(&AUTOIT_DATA),
};

#[cfg(feature = "lexers-textedit")]
pub(crate) static AWK_DATA: Data = Data::new(include_bytes!("awk.bin"));
/// Pygments' `AwkLexer`.
#[cfg(feature = "lexers-textedit")]
pub(crate) static AWK: Info = Info {
    name: "Awk",
    aliases: &["awk", "gawk", "mawk", "nawk"],
    kind: Kind::Data(&AWK_DATA),
};

#[cfg(feature = "basemake")]
pub(crate) static BASEMAKE_DATA: Data = Data::new(include_bytes!("basemake.bin"));
/// Pygments' `BaseMakefileLexer`.
#[cfg(feature = "basemake")]
pub(crate) static BASEMAKE: Info = Info {
    name: "Base Makefile",
    aliases: &["basemake"],
    kind: Kind::Data(&BASEMAKE_DATA),
};

#[cfg(feature = "bash")]
pub(crate) static BASH_DATA: Data = Data::new(include_bytes!("bash.bin"));
/// Pygments' `BashLexer`.
#[cfg(feature = "bash")]
pub(crate) static BASH: Info = Info {
    name: "Bash",
    aliases: &["bash", "sh", "ksh", "zsh", "shell", "openrc"],
    kind: Kind::Data(&BASH_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static BATCH_DATA: Data = Data::new(include_bytes!("batch.bin"));
/// Pygments' `BatchLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static BATCH: Info = Info {
    name: "Batchfile",
    aliases: &["batch", "bat", "dosbatch", "winbatch"],
    kind: Kind::Data(&BATCH_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static BBCODE_DATA: Data = Data::new(include_bytes!("bbcode.bin"));
/// Pygments' `BBCodeLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static BBCODE: Info = Info {
    name: "BBCode",
    aliases: &["bbcode"],
    kind: Kind::Data(&BBCODE_DATA),
};

#[cfg(feature = "lexers-bitbake")]
pub(crate) static BITBAKE_DATA: Data = Data::new(include_bytes!("bitbake.bin"));
/// Pygments' `BitBakeLexer`.
#[cfg(feature = "lexers-bitbake")]
pub(crate) static BITBAKE: Info = Info {
    name: "BitBake",
    aliases: &["bitbake"],
    kind: Kind::Data(&BITBAKE_DATA),
};

#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static BNF_DATA: Data = Data::new(include_bytes!("bnf.bin"));
/// Pygments' `BnfLexer`.
#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static BNF: Info = Info {
    name: "BNF",
    aliases: &["bnf"],
    kind: Kind::Data(&BNF_DATA),
};

#[cfg(feature = "c")]
pub(crate) static C_DATA: Data = Data::new(include_bytes!("c.bin"));
/// Pygments' `CLexer`.
#[cfg(feature = "c")]
pub(crate) static C: Info = Info {
    name: "C",
    aliases: &["c"],
    kind: Kind::Data(&C_DATA),
};

/// Pygments' `CObjdumpLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static C_OBJDUMP: Info = Info {
    name: "c-objdump",
    aliases: &["c-objdump"],
    kind: Kind::Delegate {
        root: &C,
        language: &OBJDUMP,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "lexers-configs")]
pub(crate) static CADDYFILE_DATA: Data = Data::new(include_bytes!("caddyfile.bin"));
/// Pygments' `CaddyfileLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static CADDYFILE: Info = Info {
    name: "Caddyfile",
    aliases: &["caddyfile", "caddy"],
    kind: Kind::Data(&CADDYFILE_DATA),
};

#[cfg(feature = "lexers-capnproto")]
pub(crate) static CAPNP_DATA: Data = Data::new(include_bytes!("capnp.bin"));
/// Pygments' `CapnProtoLexer`.
#[cfg(feature = "lexers-capnproto")]
pub(crate) static CAPNP: Info = Info {
    name: "Cap'n Proto",
    aliases: &["capnp"],
    kind: Kind::Data(&CAPNP_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static CFENGINE3_DATA: Data = Data::new(include_bytes!("cfengine3.bin"));
/// Pygments' `Cfengine3Lexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static CFENGINE3: Info = Info {
    name: "CFEngine3",
    aliases: &["cfengine3", "cf3"],
    kind: Kind::Data(&CFENGINE3_DATA),
};

#[cfg(feature = "lexers-chapel")]
pub(crate) static CHAPEL_DATA: Data = Data::new(include_bytes!("chapel.bin"));
/// Pygments' `ChapelLexer`.
#[cfg(feature = "lexers-chapel")]
pub(crate) static CHAPEL: Info = Info {
    name: "Chapel",
    aliases: &["chapel", "chpl"],
    kind: Kind::Data(&CHAPEL_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static CLOJURE_DATA: Data = Data::new(include_bytes!("clojure.bin"));
/// Pygments' `ClojureLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static CLOJURE: Info = Info {
    name: "Clojure",
    aliases: &["clojure", "clj"],
    kind: Kind::Data(&CLOJURE_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static CLOJURESCRIPT_DATA: Data = Data::new(include_bytes!("clojurescript.bin"));
/// Pygments' `ClojureScriptLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static CLOJURESCRIPT: Info = Info {
    name: "ClojureScript",
    aliases: &["clojurescript", "cljs"],
    kind: Kind::Data(&CLOJURESCRIPT_DATA),
};

#[cfg(feature = "cmake")]
pub(crate) static CMAKE_DATA: Data = Data::new(include_bytes!("cmake.bin"));
/// Pygments' `CMakeLexer`.
#[cfg(feature = "cmake")]
pub(crate) static CMAKE: Info = Info {
    name: "CMake",
    aliases: &["cmake"],
    kind: Kind::Data(&CMAKE_DATA),
};

#[cfg(feature = "lexers-business")]
pub(crate) static COBOL_DATA: Data = Data::new(include_bytes!("cobol.bin"));
/// Pygments' `CobolLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static COBOL: Info = Info {
    name: "COBOL",
    aliases: &["cobol"],
    kind: Kind::Data(&COBOL_DATA),
};

#[cfg(feature = "lexers-business")]
pub(crate) static COBOLFREE_DATA: Data = Data::new(include_bytes!("cobolfree.bin"));
/// Pygments' `CobolFreeformatLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static COBOLFREE: Info = Info {
    name: "COBOLFree",
    aliases: &["cobolfree"],
    kind: Kind::Data(&COBOLFREE_DATA),
};

#[cfg(feature = "lexers-codeql")]
pub(crate) static CODEQL_DATA: Data = Data::new(include_bytes!("codeql.bin"));
/// Pygments' `CodeQLLexer`.
#[cfg(feature = "lexers-codeql")]
pub(crate) static CODEQL: Info = Info {
    name: "CodeQL",
    aliases: &["codeql", "ql"],
    kind: Kind::Data(&CODEQL_DATA),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static COFFEESCRIPT_DATA: Data = Data::new(include_bytes!("coffeescript.bin"));
/// Pygments' `CoffeeScriptLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static COFFEESCRIPT: Info = Info {
    name: "CoffeeScript",
    aliases: &["coffeescript", "coffee-script", "coffee"],
    kind: Kind::Data(&COFFEESCRIPT_DATA),
};

#[cfg(feature = "console")]
pub(crate) static CONSOLE_DATA: Data = Data::new(include_bytes!("console.bin"));
/// Pygments' `BashSessionLexer`.
#[cfg(feature = "console")]
pub(crate) static CONSOLE: Info = Info {
    name: "Bash Session",
    aliases: &["console", "shell-session"],
    kind: Kind::Native(crate::custom::sessions::console),
};

#[cfg(feature = "lexers-theorem")]
pub(crate) static COQ_DATA: Data = Data::new(include_bytes!("coq.bin"));
/// Pygments' `RocqLexer`.
#[cfg(feature = "lexers-theorem")]
pub(crate) static COQ: Info = Info {
    name: "Rocq Prover",
    aliases: &["coq", "rocq", "rocq-prover"],
    kind: Kind::Data(&COQ_DATA),
};

#[cfg(feature = "cpp")]
pub(crate) static CPP_DATA: Data = Data::new(include_bytes!("cpp.bin"));
/// Pygments' `CppLexer`.
#[cfg(feature = "cpp")]
pub(crate) static CPP: Info = Info {
    name: "C++",
    aliases: &["cpp", "c++"],
    kind: Kind::Data(&CPP_DATA),
};

/// Pygments' `CppObjdumpLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static CPP_OBJDUMP: Info = Info {
    name: "cpp-objdump",
    aliases: &["cpp-objdump", "c++-objdumb", "cxx-objdump"],
    kind: Kind::Delegate {
        root: &CPP,
        language: &OBJDUMP,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "csharp")]
pub(crate) static CSHARP_DATA: Data = Data::new(include_bytes!("csharp.bin"));
/// Pygments' `CSharpLexer`.
#[cfg(feature = "csharp")]
pub(crate) static CSHARP: Info = Info {
    name: "C#",
    aliases: &["csharp", "c#", "cs"],
    kind: Kind::Data(&CSHARP_DATA),
};

#[cfg(feature = "css")]
pub(crate) static CSS_DATA: Data = Data::new(include_bytes!("css.bin"));
/// Pygments' `CssLexer`.
#[cfg(feature = "css")]
pub(crate) static CSS: Info = Info {
    name: "CSS",
    aliases: &["css"],
    kind: Kind::Data(&CSS_DATA),
};

/// Pygments' `CssDjangoLexer`.
#[cfg(feature = "css+django")]
pub(crate) static CSS_DJANGO: Info = Info {
    name: "CSS+Django/Jinja",
    aliases: &["css+django", "css+jinja"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `MakoCssLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CSS_MAKO: Info = Info {
    name: "CSS+Mako",
    aliases: &["css+mako"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &MAKO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `CssPhpLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CSS_PHP: Info = Info {
    name: "CSS+PHP",
    aliases: &["css+php"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &PHP,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "lexers-graph")]
pub(crate) static CYPHER_DATA: Data = Data::new(include_bytes!("cypher.bin"));
/// Pygments' `CypherLexer`.
#[cfg(feature = "lexers-graph")]
pub(crate) static CYPHER: Info = Info {
    name: "Cypher",
    aliases: &["cypher"],
    kind: Kind::Data(&CYPHER_DATA),
};

#[cfg(feature = "lexers-python")]
pub(crate) static CYTHON_DATA: Data = Data::new(include_bytes!("cython.bin"));
/// Pygments' `CythonLexer`.
#[cfg(feature = "lexers-python")]
pub(crate) static CYTHON: Info = Info {
    name: "Cython",
    aliases: &["cython", "pyx", "pyrex"],
    kind: Kind::Data(&CYTHON_DATA),
};

#[cfg(feature = "lexers-d")]
pub(crate) static D_DATA: Data = Data::new(include_bytes!("d.bin"));
/// Pygments' `DLexer`.
#[cfg(feature = "lexers-d")]
pub(crate) static D: Info = Info {
    name: "D",
    aliases: &["d"],
    kind: Kind::Data(&D_DATA),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static DART_DATA: Data = Data::new(include_bytes!("dart.bin"));
/// Pygments' `DartLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static DART: Info = Info {
    name: "Dart",
    aliases: &["dart"],
    kind: Kind::Data(&DART_DATA),
};

#[cfg(feature = "lexers-dax")]
pub(crate) static DAX_DATA: Data = Data::new(include_bytes!("dax.bin"));
/// Pygments' `DaxLexer`.
#[cfg(feature = "lexers-dax")]
pub(crate) static DAX: Info = Info {
    name: "Dax",
    aliases: &["dax"],
    kind: Kind::Data(&DAX_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static DEBCONTROL_DATA: Data = Data::new(include_bytes!("debcontrol.bin"));
/// Pygments' `DebianControlLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static DEBCONTROL: Info = Info {
    name: "Debian Control file",
    aliases: &["debcontrol", "control"],
    kind: Kind::Data(&DEBCONTROL_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static DEBIAN_SOURCES_DATA: Data = Data::new(include_bytes!("debian_sources.bin"));
/// Pygments' `DebianSourcesLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static DEBIAN_SOURCES: Info = Info {
    name: "Debian Sources file",
    aliases: &["debian.sources"],
    kind: Kind::Data(&DEBIAN_SOURCES_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static DEBSOURCES_DATA: Data = Data::new(include_bytes!("debsources.bin"));
/// Pygments' `SourcesListLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static DEBSOURCES: Info = Info {
    name: "Debian Sourcelist",
    aliases: &["debsources", "sourceslist", "sources.list"],
    kind: Kind::Data(&DEBSOURCES_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static DESKTOP_DATA: Data = Data::new(include_bytes!("desktop.bin"));
/// Pygments' `DesktopLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static DESKTOP: Info = Info {
    name: "Desktop file",
    aliases: &["desktop"],
    kind: Kind::Data(&DESKTOP_DATA),
};

#[cfg(feature = "lexers-devicetree")]
pub(crate) static DEVICETREE_DATA: Data = Data::new(include_bytes!("devicetree.bin"));
/// Pygments' `DevicetreeLexer`.
#[cfg(feature = "lexers-devicetree")]
pub(crate) static DEVICETREE: Info = Info {
    name: "Devicetree",
    aliases: &["devicetree", "dts"],
    kind: Kind::Data(&DEVICETREE_DATA),
};

#[cfg(feature = "diff")]
pub(crate) static DIFF_DATA: Data = Data::new(include_bytes!("diff.bin"));
/// Pygments' `DiffLexer`.
#[cfg(feature = "diff")]
pub(crate) static DIFF: Info = Info {
    name: "Diff",
    aliases: &["diff", "udiff"],
    kind: Kind::Data(&DIFF_DATA),
};

#[cfg(feature = "django")]
pub(crate) static DJANGO_DATA: Data = Data::new(include_bytes!("django.bin"));
/// Pygments' `DjangoLexer`.
#[cfg(feature = "django")]
pub(crate) static DJANGO: Info = Info {
    name: "Django/Jinja",
    aliases: &["django", "jinja"],
    kind: Kind::Data(&DJANGO_DATA),
};

#[cfg(feature = "docker")]
pub(crate) static DOCKER_DATA: Data = Data::new(include_bytes!("docker.bin"));
/// Pygments' `DockerLexer`.
#[cfg(feature = "docker")]
pub(crate) static DOCKER: Info = Info {
    name: "Docker",
    aliases: &["docker", "dockerfile"],
    kind: Kind::Data(&DOCKER_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static DTD_DATA: Data = Data::new(include_bytes!("dtd.bin"));
/// Pygments' `DtdLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static DTD: Info = Info {
    name: "DTD",
    aliases: &["dtd"],
    kind: Kind::Data(&DTD_DATA),
};

#[cfg(feature = "lexers-parsers")]
pub(crate) static EBNF_DATA: Data = Data::new(include_bytes!("ebnf.bin"));
/// Pygments' `EbnfLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static EBNF: Info = Info {
    name: "EBNF",
    aliases: &["ebnf"],
    kind: Kind::Data(&EBNF_DATA),
};

#[cfg(feature = "lexers-eiffel")]
pub(crate) static EIFFEL_DATA: Data = Data::new(include_bytes!("eiffel.bin"));
/// Pygments' `EiffelLexer`.
#[cfg(feature = "lexers-eiffel")]
pub(crate) static EIFFEL: Info = Info {
    name: "Eiffel",
    aliases: &["eiffel"],
    kind: Kind::Data(&EIFFEL_DATA),
};

#[cfg(feature = "lexers-elm")]
pub(crate) static ELM_DATA: Data = Data::new(include_bytes!("elm.bin"));
/// Pygments' `ElmLexer`.
#[cfg(feature = "lexers-elm")]
pub(crate) static ELM: Info = Info {
    name: "Elm",
    aliases: &["elm"],
    kind: Kind::Data(&ELM_DATA),
};

#[cfg(feature = "lexers-erlang")]
pub(crate) static ERLANG_DATA: Data = Data::new(include_bytes!("erlang.bin"));
/// Pygments' `ErlangLexer`.
#[cfg(feature = "lexers-erlang")]
pub(crate) static ERLANG: Info = Info {
    name: "Erlang",
    aliases: &["erlang"],
    kind: Kind::Data(&ERLANG_DATA),
};

#[cfg(feature = "lexers-factor")]
pub(crate) static FACTOR_DATA: Data = Data::new(include_bytes!("factor.bin"));
/// Pygments' `FactorLexer`.
#[cfg(feature = "lexers-factor")]
pub(crate) static FACTOR: Info = Info {
    name: "Factor",
    aliases: &["factor"],
    kind: Kind::Data(&FACTOR_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static FENNEL_DATA: Data = Data::new(include_bytes!("fennel.bin"));
/// Pygments' `FennelLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static FENNEL: Info = Info {
    name: "Fennel",
    aliases: &["fennel", "fnl"],
    kind: Kind::Data(&FENNEL_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static FISH_DATA: Data = Data::new(include_bytes!("fish.bin"));
/// Pygments' `FishShellLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static FISH: Info = Info {
    name: "Fish",
    aliases: &["fish", "fishshell"],
    kind: Kind::Data(&FISH_DATA),
};

#[cfg(feature = "lexers-forth")]
pub(crate) static FORTH_DATA: Data = Data::new(include_bytes!("forth.bin"));
/// Pygments' `ForthLexer`.
#[cfg(feature = "lexers-forth")]
pub(crate) static FORTH: Info = Info {
    name: "Forth",
    aliases: &["forth"],
    kind: Kind::Data(&FORTH_DATA),
};

#[cfg(feature = "lexers-fortran")]
pub(crate) static FORTRAN_DATA: Data = Data::new(include_bytes!("fortran.bin"));
/// Pygments' `FortranLexer`.
#[cfg(feature = "lexers-fortran")]
pub(crate) static FORTRAN: Info = Info {
    name: "Fortran",
    aliases: &["fortran", "f90"],
    kind: Kind::Data(&FORTRAN_DATA),
};

#[cfg(feature = "lexers-foxpro")]
pub(crate) static FOXPRO_DATA: Data = Data::new(include_bytes!("foxpro.bin"));
/// Pygments' `FoxProLexer`.
#[cfg(feature = "lexers-foxpro")]
pub(crate) static FOXPRO: Info = Info {
    name: "FoxPro",
    aliases: &["foxpro", "vfp", "clipper", "xbase"],
    kind: Kind::Data(&FOXPRO_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static FSHARP_DATA: Data = Data::new(include_bytes!("fsharp.bin"));
/// Pygments' `FSharpLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static FSHARP: Info = Info {
    name: "F#",
    aliases: &["fsharp", "f#"],
    kind: Kind::Data(&FSHARP_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static GAS_DATA: Data = Data::new(include_bytes!("gas.bin"));
/// Pygments' `GasLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static GAS: Info = Info {
    name: "GAS",
    aliases: &["gas", "asm"],
    kind: Kind::Data(&GAS_DATA),
};

#[cfg(feature = "lexers-gcodelexer")]
pub(crate) static GCODE_DATA: Data = Data::new(include_bytes!("gcode.bin"));
/// Pygments' `GcodeLexer`.
#[cfg(feature = "lexers-gcodelexer")]
pub(crate) static GCODE: Info = Info {
    name: "g-code",
    aliases: &["gcode"],
    kind: Kind::Data(&GCODE_DATA),
};

#[cfg(feature = "lexers-gdscript")]
pub(crate) static GDSCRIPT_DATA: Data = Data::new(include_bytes!("gdscript.bin"));
/// Pygments' `GDScriptLexer`.
#[cfg(feature = "lexers-gdscript")]
pub(crate) static GDSCRIPT: Info = Info {
    name: "GDScript",
    aliases: &["gdscript", "gd"],
    kind: Kind::Data(&GDSCRIPT_DATA),
};

#[cfg(feature = "lexers-testing")]
pub(crate) static GHERKIN_DATA: Data = Data::new(include_bytes!("gherkin.bin"));
/// Pygments' `GherkinLexer`.
#[cfg(feature = "lexers-testing")]
pub(crate) static GHERKIN: Info = Info {
    name: "Gherkin",
    aliases: &["gherkin", "cucumber"],
    kind: Kind::Data(&GHERKIN_DATA),
};

#[cfg(feature = "lexers-gleam")]
pub(crate) static GLEAM_DATA: Data = Data::new(include_bytes!("gleam.bin"));
/// Pygments' `GleamLexer`.
#[cfg(feature = "lexers-gleam")]
pub(crate) static GLEAM: Info = Info {
    name: "Gleam",
    aliases: &["gleam"],
    kind: Kind::Data(&GLEAM_DATA),
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static GLSL_DATA: Data = Data::new(include_bytes!("glsl.bin"));
/// Pygments' `GLShaderLexer`.
#[cfg(feature = "lexers-graphics")]
pub(crate) static GLSL: Info = Info {
    name: "GLSL",
    aliases: &["glsl"],
    kind: Kind::Data(&GLSL_DATA),
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static GNUPLOT_DATA: Data = Data::new(include_bytes!("gnuplot.bin"));
/// Pygments' `GnuplotLexer`.
#[cfg(feature = "lexers-graphics")]
pub(crate) static GNUPLOT: Info = Info {
    name: "Gnuplot",
    aliases: &["gnuplot"],
    kind: Kind::Data(&GNUPLOT_DATA),
};

#[cfg(feature = "go")]
pub(crate) static GO_DATA: Data = Data::new(include_bytes!("go.bin"));
/// Pygments' `GoLexer`.
#[cfg(feature = "go")]
pub(crate) static GO: Info = Info {
    name: "Go",
    aliases: &["go", "golang"],
    kind: Kind::Data(&GO_DATA),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static GOOGLESQL_DATA: Data = Data::new(include_bytes!("googlesql.bin"));
/// Pygments' `GoogleSqlLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static GOOGLESQL: Info = Info {
    name: "GoogleSQL",
    aliases: &["googlesql", "zetasql"],
    kind: Kind::Data(&GOOGLESQL_DATA),
};

#[cfg(feature = "lexers-graphql")]
pub(crate) static GRAPHQL_DATA: Data = Data::new(include_bytes!("graphql.bin"));
/// Pygments' `GraphQLLexer`.
#[cfg(feature = "lexers-graphql")]
pub(crate) static GRAPHQL: Info = Info {
    name: "GraphQL",
    aliases: &["graphql"],
    kind: Kind::Data(&GRAPHQL_DATA),
};

#[cfg(feature = "lexers-graphviz")]
pub(crate) static GRAPHVIZ_DATA: Data = Data::new(include_bytes!("graphviz.bin"));
/// Pygments' `GraphvizLexer`.
#[cfg(feature = "lexers-graphviz")]
pub(crate) static GRAPHVIZ: Info = Info {
    name: "Graphviz",
    aliases: &["graphviz", "dot"],
    kind: Kind::Data(&GRAPHVIZ_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static GROFF_DATA: Data = Data::new(include_bytes!("groff.bin"));
/// Pygments' `GroffLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static GROFF: Info = Info {
    name: "Groff",
    aliases: &["groff", "nroff", "man"],
    kind: Kind::Data(&GROFF_DATA),
};

#[cfg(feature = "groovy")]
pub(crate) static GROOVY_DATA: Data = Data::new(include_bytes!("groovy.bin"));
/// Pygments' `GroovyLexer`.
#[cfg(feature = "groovy")]
pub(crate) static GROOVY: Info = Info {
    name: "Groovy",
    aliases: &["groovy"],
    kind: Kind::Data(&GROOVY_DATA),
};

#[cfg(feature = "handlebars")]
pub(crate) static HANDLEBARS_DATA: Data = Data::new(include_bytes!("handlebars.bin"));
/// Pygments' `HandlebarsLexer`.
#[cfg(feature = "handlebars")]
pub(crate) static HANDLEBARS: Info = Info {
    name: "Handlebars",
    aliases: &["handlebars"],
    kind: Kind::Data(&HANDLEBARS_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static HASKELL_DATA: Data = Data::new(include_bytes!("haskell.bin"));
/// Pygments' `HaskellLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static HASKELL: Info = Info {
    name: "Haskell",
    aliases: &["haskell", "hs"],
    kind: Kind::Data(&HASKELL_DATA),
};

#[cfg(feature = "lexers-hexdump")]
pub(crate) static HEXDUMP_DATA: Data = Data::new(include_bytes!("hexdump.bin"));
/// Pygments' `HexdumpLexer`.
#[cfg(feature = "lexers-hexdump")]
pub(crate) static HEXDUMP: Info = Info {
    name: "Hexdump",
    aliases: &["hexdump"],
    kind: Kind::Data(&HEXDUMP_DATA),
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static HLSL_DATA: Data = Data::new(include_bytes!("hlsl.bin"));
/// Pygments' `HLSLShaderLexer`.
#[cfg(feature = "lexers-graphics")]
pub(crate) static HLSL: Info = Info {
    name: "HLSL",
    aliases: &["hlsl"],
    kind: Kind::Data(&HLSL_DATA),
};

#[cfg(feature = "html")]
pub(crate) static HTML_DATA: Data = Data::new(include_bytes!("html.bin"));
/// Pygments' `HtmlLexer`.
#[cfg(feature = "html")]
pub(crate) static HTML: Info = Info {
    name: "HTML",
    aliases: &["html"],
    kind: Kind::Data(&HTML_DATA),
};

/// Pygments' `HtmlDjangoLexer`.
#[cfg(feature = "html+django")]
pub(crate) static HTML_DJANGO: Info = Info {
    name: "HTML+Django/Jinja",
    aliases: &["html+django", "html+jinja", "htmldjango"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `HandlebarsHtmlLexer`.
#[cfg(feature = "html+handlebars")]
pub(crate) static HTML_HANDLEBARS: Info = Info {
    name: "HTML+Handlebars",
    aliases: &["html+handlebars"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &HANDLEBARS,
        needle: crate::Token::Other,
    },
};

/// Pygments' `MakoHtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_MAKO: Info = Info {
    name: "HTML+Mako",
    aliases: &["html+mako"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &MAKO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `Angular2HtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_NG2: Info = Info {
    name: "HTML + Angular2",
    aliases: &["html+ng2"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &NG2,
        needle: crate::Token::Other,
    },
};

/// Pygments' `HtmlPhpLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_PHP: Info = Info {
    name: "HTML+PHP",
    aliases: &["html+php"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &PHP,
        needle: crate::Token::Other,
    },
};

/// Pygments' `TwigHtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_TWIG: Info = Info {
    name: "HTML+Twig",
    aliases: &["html+twig"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &TWIG,
        needle: crate::Token::Other,
    },
};

/// Pygments' `VelocityHtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_VELOCITY: Info = Info {
    name: "HTML+Velocity",
    aliases: &["html+velocity"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &VELOCITY,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static HYLANG_DATA: Data = Data::new(include_bytes!("hylang.bin"));
/// Pygments' `HyLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static HYLANG: Info = Info {
    name: "Hy",
    aliases: &["hylang", "hy"],
    kind: Kind::Data(&HYLANG_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static IDRIS_DATA: Data = Data::new(include_bytes!("idris.bin"));
/// Pygments' `IdrisLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static IDRIS: Info = Info {
    name: "Idris",
    aliases: &["idris", "idr"],
    kind: Kind::Data(&IDRIS_DATA),
};

#[cfg(feature = "ini")]
pub(crate) static INI_DATA: Data = Data::new(include_bytes!("ini.bin"));
/// Pygments' `IniLexer`.
#[cfg(feature = "ini")]
pub(crate) static INI: Info = Info {
    name: "INI",
    aliases: &["ini", "cfg", "dosini"],
    kind: Kind::Data(&INI_DATA),
};

#[cfg(feature = "lexers-textfmts")]
pub(crate) static IRC_DATA: Data = Data::new(include_bytes!("irc.bin"));
/// Pygments' `IrcLogsLexer`.
#[cfg(feature = "lexers-textfmts")]
pub(crate) static IRC: Info = Info {
    name: "IRC logs",
    aliases: &["irc"],
    kind: Kind::Data(&IRC_DATA),
};

#[cfg(feature = "lexers-theorem")]
pub(crate) static ISABELLE_DATA: Data = Data::new(include_bytes!("isabelle.bin"));
/// Pygments' `IsabelleLexer`.
#[cfg(feature = "lexers-theorem")]
pub(crate) static ISABELLE: Info = Info {
    name: "Isabelle",
    aliases: &["isabelle"],
    kind: Kind::Data(&ISABELLE_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static JANET_DATA: Data = Data::new(include_bytes!("janet.bin"));
/// Pygments' `JanetLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static JANET: Info = Info {
    name: "Janet",
    aliases: &["janet"],
    kind: Kind::Data(&JANET_DATA),
};

#[cfg(feature = "java")]
pub(crate) static JAVA_DATA: Data = Data::new(include_bytes!("java.bin"));
/// Pygments' `JavaLexer`.
#[cfg(feature = "java")]
pub(crate) static JAVA: Info = Info {
    name: "Java",
    aliases: &["java"],
    kind: Kind::Data(&JAVA_DATA),
};

#[cfg(feature = "javascript")]
pub(crate) static JAVASCRIPT_DATA: Data = Data::new(include_bytes!("javascript.bin"));
/// Pygments' `JavascriptLexer`.
#[cfg(feature = "javascript")]
pub(crate) static JAVASCRIPT: Info = Info {
    name: "JavaScript",
    aliases: &["javascript", "js"],
    kind: Kind::Data(&JAVASCRIPT_DATA),
};

/// Pygments' `JavascriptDjangoLexer`.
#[cfg(feature = "javascript+django")]
pub(crate) static JAVASCRIPT_DJANGO: Info = Info {
    name: "JavaScript+Django/Jinja",
    aliases: &["javascript+django", "js+django", "javascript+jinja", "js+jinja"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `MakoJavascriptLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JAVASCRIPT_MAKO: Info = Info {
    name: "JavaScript+Mako",
    aliases: &["javascript+mako", "js+mako"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &MAKO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `JavascriptPhpLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JAVASCRIPT_PHP: Info = Info {
    name: "JavaScript+PHP",
    aliases: &["javascript+php", "js+php"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &PHP,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "lexers-jmespath")]
pub(crate) static JMESPATH_DATA: Data = Data::new(include_bytes!("jmespath.bin"));
/// Pygments' `JMESPathLexer`.
#[cfg(feature = "lexers-jmespath")]
pub(crate) static JMESPATH: Info = Info {
    name: "JMESPath",
    aliases: &["jmespath", "jp"],
    kind: Kind::Data(&JMESPATH_DATA),
};

/// Pygments' `JsonLexer`.
#[cfg(feature = "json")]
pub(crate) static JSON: Info = Info {
    name: "JSON",
    aliases: &["json", "json-object"],
    kind: Kind::Native(crate::custom::json::lex),
};

#[cfg(feature = "lexers-json5")]
pub(crate) static JSON5_DATA: Data = Data::new(include_bytes!("json5.bin"));
/// Pygments' `Json5Lexer`.
#[cfg(feature = "lexers-json5")]
pub(crate) static JSON5: Info = Info {
    name: "JSON5",
    aliases: &["json5"],
    kind: Kind::Data(&JSON5_DATA),
};

#[cfg(feature = "lexers-jsonnet")]
pub(crate) static JSONNET_DATA: Data = Data::new(include_bytes!("jsonnet.bin"));
/// Pygments' `JsonnetLexer`.
#[cfg(feature = "lexers-jsonnet")]
pub(crate) static JSONNET: Info = Info {
    name: "Jsonnet",
    aliases: &["jsonnet"],
    kind: Kind::Data(&JSONNET_DATA),
};

#[cfg(feature = "jsx")]
pub(crate) static JSX_DATA: Data = Data::new(include_bytes!("jsx.bin"));
/// Pygments' `JsxLexer`.
#[cfg(feature = "jsx")]
pub(crate) static JSX: Info = Info {
    name: "JSX",
    aliases: &["jsx", "react"],
    kind: Kind::Data(&JSX_DATA),
};

#[cfg(feature = "lexers-julia")]
pub(crate) static JULIA_DATA: Data = Data::new(include_bytes!("julia.bin"));
/// Pygments' `JuliaLexer`.
#[cfg(feature = "lexers-julia")]
pub(crate) static JULIA: Info = Info {
    name: "Julia",
    aliases: &["julia", "jl"],
    kind: Kind::Data(&JULIA_DATA),
};

#[cfg(feature = "lexers-q")]
pub(crate) static K_DATA: Data = Data::new(include_bytes!("k.bin"));
/// Pygments' `KLexer`.
#[cfg(feature = "lexers-q")]
pub(crate) static K: Info = Info {
    name: "K",
    aliases: &["k"],
    kind: Kind::Data(&K_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static KCONFIG_DATA: Data = Data::new(include_bytes!("kconfig.bin"));
/// Pygments' `KconfigLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static KCONFIG: Info = Info {
    name: "Kconfig",
    aliases: &["kconfig", "menuconfig", "linux-config", "kernel-config"],
    kind: Kind::Data(&KCONFIG_DATA),
};

#[cfg(feature = "lexers-textfmts")]
pub(crate) static KMSG_DATA: Data = Data::new(include_bytes!("kmsg.bin"));
/// Pygments' `KernelLogLexer`.
#[cfg(feature = "lexers-textfmts")]
pub(crate) static KMSG: Info = Info {
    name: "Kernel log",
    aliases: &["kmsg", "dmesg"],
    kind: Kind::Data(&KMSG_DATA),
};

#[cfg(feature = "kotlin")]
pub(crate) static KOTLIN_DATA: Data = Data::new(include_bytes!("kotlin.bin"));
/// Pygments' `KotlinLexer`.
#[cfg(feature = "kotlin")]
pub(crate) static KOTLIN: Info = Info {
    name: "Kotlin",
    aliases: &["kotlin"],
    kind: Kind::Data(&KOTLIN_DATA),
};

#[cfg(feature = "lexers-kusto")]
pub(crate) static KQL_DATA: Data = Data::new(include_bytes!("kql.bin"));
/// Pygments' `KustoLexer`.
#[cfg(feature = "lexers-kusto")]
pub(crate) static KQL: Info = Info {
    name: "Kusto",
    aliases: &["kql", "kusto"],
    kind: Kind::Data(&KQL_DATA),
};

#[cfg(feature = "lexers-ldap")]
pub(crate) static LDIF_DATA: Data = Data::new(include_bytes!("ldif.bin"));
/// Pygments' `LdifLexer`.
#[cfg(feature = "lexers-ldap")]
pub(crate) static LDIF: Info = Info {
    name: "LDIF",
    aliases: &["ldif"],
    kind: Kind::Data(&LDIF_DATA),
};

#[cfg(feature = "lexers-lean")]
pub(crate) static LEAN_DATA: Data = Data::new(include_bytes!("lean.bin"));
/// Pygments' `Lean3Lexer`.
#[cfg(feature = "lexers-lean")]
pub(crate) static LEAN: Info = Info {
    name: "Lean",
    aliases: &["lean", "lean3"],
    kind: Kind::Data(&LEAN_DATA),
};

#[cfg(feature = "lexers-lean")]
pub(crate) static LEAN4_DATA: Data = Data::new(include_bytes!("lean4.bin"));
/// Pygments' `Lean4Lexer`.
#[cfg(feature = "lexers-lean")]
pub(crate) static LEAN4: Info = Info {
    name: "Lean4",
    aliases: &["lean4"],
    kind: Kind::Data(&LEAN4_DATA),
};

#[cfg(feature = "lexers-css")]
pub(crate) static LESS_DATA: Data = Data::new(include_bytes!("less.bin"));
/// Pygments' `LessCssLexer`.
#[cfg(feature = "lexers-css")]
pub(crate) static LESS: Info = Info {
    name: "LessCss",
    aliases: &["less"],
    kind: Kind::Data(&LESS_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static LIGHTTPD_DATA: Data = Data::new(include_bytes!("lighttpd.bin"));
/// Pygments' `LighttpdConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static LIGHTTPD: Info = Info {
    name: "Lighttpd configuration file",
    aliases: &["lighttpd", "lighty"],
    kind: Kind::Data(&LIGHTTPD_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static LIQUID_DATA: Data = Data::new(include_bytes!("liquid.bin"));
/// Pygments' `LiquidLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static LIQUID: Info = Info {
    name: "liquid",
    aliases: &["liquid"],
    kind: Kind::Data(&LIQUID_DATA),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static LIVESCRIPT_DATA: Data = Data::new(include_bytes!("livescript.bin"));
/// Pygments' `LiveScriptLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static LIVESCRIPT: Info = Info {
    name: "LiveScript",
    aliases: &["livescript", "live-script"],
    kind: Kind::Data(&LIVESCRIPT_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static LLVM_DATA: Data = Data::new(include_bytes!("llvm.bin"));
/// Pygments' `LlvmLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static LLVM: Info = Info {
    name: "LLVM",
    aliases: &["llvm"],
    kind: Kind::Data(&LLVM_DATA),
};

#[cfg(feature = "lua")]
pub(crate) static LUA_DATA: Data = Data::new(include_bytes!("lua.bin"));
/// Pygments' `LuaLexer`.
#[cfg(feature = "lua")]
pub(crate) static LUA: Info = Info {
    name: "Lua",
    aliases: &["lua"],
    kind: Kind::Data(&LUA_DATA),
};

#[cfg(feature = "make")]
pub(crate) static MAKE_DATA: Data = Data::new(include_bytes!("make.bin"));
/// Pygments' `MakefileLexer`.
#[cfg(feature = "make")]
pub(crate) static MAKE: Info = Info {
    name: "Makefile",
    aliases: &["make", "makefile", "mf", "bsdmake"],
    kind: Kind::Native(crate::custom::make::lex),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static MAKO_DATA: Data = Data::new(include_bytes!("mako.bin"));
/// Pygments' `MakoLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static MAKO: Info = Info {
    name: "Mako",
    aliases: &["mako"],
    kind: Kind::Data(&MAKO_DATA),
};

#[cfg(feature = "markdown")]
pub(crate) static MARKDOWN_DATA: Data = Data::new(include_bytes!("markdown.bin"));
/// Pygments' `MarkdownLexer`.
#[cfg(feature = "markdown")]
pub(crate) static MARKDOWN: Info = Info {
    name: "Markdown",
    aliases: &["markdown", "md"],
    kind: Kind::Data(&MARKDOWN_DATA),
};

#[cfg(feature = "lexers-algebra")]
pub(crate) static MATHEMATICA_DATA: Data = Data::new(include_bytes!("mathematica.bin"));
/// Pygments' `MathematicaLexer`.
#[cfg(feature = "lexers-algebra")]
pub(crate) static MATHEMATICA: Info = Info {
    name: "Mathematica",
    aliases: &["mathematica", "mma", "nb", "wl", "wolfram"],
    kind: Kind::Data(&MATHEMATICA_DATA),
};

#[cfg(feature = "lexers-maxima")]
pub(crate) static MAXIMA_DATA: Data = Data::new(include_bytes!("maxima.bin"));
/// Pygments' `MaximaLexer`.
#[cfg(feature = "lexers-maxima")]
pub(crate) static MAXIMA: Info = Info {
    name: "Maxima",
    aliases: &["maxima", "macsyma"],
    kind: Kind::Data(&MAXIMA_DATA),
};

#[cfg(feature = "lexers-minecraft")]
pub(crate) static MCFUNCTION_DATA: Data = Data::new(include_bytes!("mcfunction.bin"));
/// Pygments' `MCFunctionLexer`.
#[cfg(feature = "lexers-minecraft")]
pub(crate) static MCFUNCTION: Info = Info {
    name: "MCFunction",
    aliases: &["mcfunction", "mcf"],
    kind: Kind::Data(&MCFUNCTION_DATA),
};

#[cfg(feature = "lexers-meson")]
pub(crate) static MESON_DATA: Data = Data::new(include_bytes!("meson.bin"));
/// Pygments' `MesonLexer`.
#[cfg(feature = "lexers-meson")]
pub(crate) static MESON: Info = Info {
    name: "Meson",
    aliases: &["meson", "meson.build"],
    kind: Kind::Data(&MESON_DATA),
};

#[cfg(feature = "lexers-mips")]
pub(crate) static MIPS_DATA: Data = Data::new(include_bytes!("mips.bin"));
/// Pygments' `MIPSLexer`.
#[cfg(feature = "lexers-mips")]
pub(crate) static MIPS: Info = Info {
    name: "MIPS",
    aliases: &["mips"],
    kind: Kind::Data(&MIPS_DATA),
};

#[cfg(feature = "lexers-modeling")]
pub(crate) static MODELICA_DATA: Data = Data::new(include_bytes!("modelica.bin"));
/// Pygments' `ModelicaLexer`.
#[cfg(feature = "lexers-modeling")]
pub(crate) static MODELICA: Info = Info {
    name: "Modelica",
    aliases: &["modelica"],
    kind: Kind::Data(&MODELICA_DATA),
};

#[cfg(feature = "lexers-mojo")]
pub(crate) static MOJO_DATA: Data = Data::new(include_bytes!("mojo.bin"));
/// Pygments' `MojoLexer`.
#[cfg(feature = "lexers-mojo")]
pub(crate) static MOJO: Info = Info {
    name: "Mojo",
    aliases: &["mojo", "🔥"],
    kind: Kind::Data(&MOJO_DATA),
};

#[cfg(feature = "lexers-actionscript")]
pub(crate) static MXML_DATA: Data = Data::new(include_bytes!("mxml.bin"));
/// Pygments' `MxmlLexer`.
#[cfg(feature = "lexers-actionscript")]
pub(crate) static MXML: Info = Info {
    name: "MXML",
    aliases: &["mxml"],
    kind: Kind::Data(&MXML_DATA),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static MYSQL_DATA: Data = Data::new(include_bytes!("mysql.bin"));
/// Pygments' `MySqlLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static MYSQL: Info = Info {
    name: "MySQL",
    aliases: &["mysql"],
    kind: Kind::Data(&MYSQL_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static NASM_DATA: Data = Data::new(include_bytes!("nasm.bin"));
/// Pygments' `NasmLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static NASM: Info = Info {
    name: "NASM",
    aliases: &["nasm"],
    kind: Kind::Data(&NASM_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static NG2_DATA: Data = Data::new(include_bytes!("ng2.bin"));
/// Pygments' `Angular2Lexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static NG2: Info = Info {
    name: "Angular2",
    aliases: &["ng2"],
    kind: Kind::Data(&NG2_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static NGINX_DATA: Data = Data::new(include_bytes!("nginx.bin"));
/// Pygments' `NginxConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static NGINX: Info = Info {
    name: "Nginx configuration file",
    aliases: &["nginx"],
    kind: Kind::Data(&NGINX_DATA),
};

#[cfg(feature = "lexers-nimrod")]
pub(crate) static NIMROD_DATA: Data = Data::new(include_bytes!("nimrod.bin"));
/// Pygments' `NimrodLexer`.
#[cfg(feature = "lexers-nimrod")]
pub(crate) static NIMROD: Info = Info {
    name: "Nimrod",
    aliases: &["nimrod", "nim"],
    kind: Kind::Data(&NIMROD_DATA),
};

#[cfg(feature = "lexers-nix")]
pub(crate) static NIXOS_DATA: Data = Data::new(include_bytes!("nixos.bin"));
/// Pygments' `NixLexer`.
#[cfg(feature = "lexers-nix")]
pub(crate) static NIXOS: Info = Info {
    name: "Nix",
    aliases: &["nixos", "nix"],
    kind: Kind::Data(&NIXOS_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static NSIS_DATA: Data = Data::new(include_bytes!("nsis.bin"));
/// Pygments' `NSISLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static NSIS: Info = Info {
    name: "NSIS",
    aliases: &["nsis", "nsi", "nsh"],
    kind: Kind::Data(&NSIS_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static OBJDUMP_DATA: Data = Data::new(include_bytes!("objdump.bin"));
/// Pygments' `ObjdumpLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static OBJDUMP: Info = Info {
    name: "objdump",
    aliases: &["objdump"],
    kind: Kind::Data(&OBJDUMP_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static OBJDUMP_NASM_DATA: Data = Data::new(include_bytes!("objdump_nasm.bin"));
/// Pygments' `NasmObjdumpLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static OBJDUMP_NASM: Info = Info {
    name: "objdump-nasm",
    aliases: &["objdump-nasm"],
    kind: Kind::Data(&OBJDUMP_NASM_DATA),
};

#[cfg(feature = "lexers-ml")]
pub(crate) static OCAML_DATA: Data = Data::new(include_bytes!("ocaml.bin"));
/// Pygments' `OcamlLexer`.
#[cfg(feature = "lexers-ml")]
pub(crate) static OCAML: Info = Info {
    name: "OCaml",
    aliases: &["ocaml"],
    kind: Kind::Data(&OCAML_DATA),
};

#[cfg(feature = "lexers-matlab")]
pub(crate) static OCTAVE_DATA: Data = Data::new(include_bytes!("octave.bin"));
/// Pygments' `OctaveLexer`.
#[cfg(feature = "lexers-matlab")]
pub(crate) static OCTAVE: Info = Info {
    name: "Octave",
    aliases: &["octave"],
    kind: Kind::Data(&OCTAVE_DATA),
};

#[cfg(feature = "lexers-business")]
pub(crate) static OPENEDGE_DATA: Data = Data::new(include_bytes!("openedge.bin"));
/// Pygments' `OpenEdgeLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static OPENEDGE: Info = Info {
    name: "OpenEdge ABL",
    aliases: &["openedge", "abl", "progress"],
    kind: Kind::Data(&OPENEDGE_DATA),
};

#[cfg(feature = "lexers-openscad")]
pub(crate) static OPENSCAD_DATA: Data = Data::new(include_bytes!("openscad.bin"));
/// Pygments' `OpenScadLexer`.
#[cfg(feature = "lexers-openscad")]
pub(crate) static OPENSCAD: Info = Info {
    name: "OpenSCAD",
    aliases: &["openscad"],
    kind: Kind::Data(&OPENSCAD_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static ORG_DATA: Data = Data::new(include_bytes!("org.bin"));
/// Pygments' `OrgLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static ORG: Info = Info {
    name: "Org Mode",
    aliases: &["org", "orgmode", "org-mode"],
    kind: Kind::Data(&ORG_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static PACMANCONF_DATA: Data = Data::new(include_bytes!("pacmanconf.bin"));
/// Pygments' `PacmanConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static PACMANCONF: Info = Info {
    name: "PacmanConf",
    aliases: &["pacmanconf"],
    kind: Kind::Data(&PACMANCONF_DATA),
};

#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static PEG_DATA: Data = Data::new(include_bytes!("peg.bin"));
/// Pygments' `PegLexer`.
#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static PEG: Info = Info {
    name: "PEG",
    aliases: &["peg"],
    kind: Kind::Data(&PEG_DATA),
};

#[cfg(feature = "lexers-perl")]
pub(crate) static PERL_DATA: Data = Data::new(include_bytes!("perl.bin"));
/// Pygments' `PerlLexer`.
#[cfg(feature = "lexers-perl")]
pub(crate) static PERL: Info = Info {
    name: "Perl",
    aliases: &["perl", "pl"],
    kind: Kind::Data(&PERL_DATA),
};

#[cfg(feature = "php")]
pub(crate) static PHP_DATA: Data = Data::new(include_bytes!("php.bin"));
/// Pygments' `PhpLexer`.
#[cfg(feature = "php")]
pub(crate) static PHP: Info = Info {
    name: "PHP",
    aliases: &["php", "php3", "php4", "php5"],
    kind: Kind::Data(&PHP_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static PKGCONFIG_DATA: Data = Data::new(include_bytes!("pkgconfig.bin"));
/// Pygments' `PkgConfigLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static PKGCONFIG: Info = Info {
    name: "PkgConfig",
    aliases: &["pkgconfig"],
    kind: Kind::Data(&PKGCONFIG_DATA),
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static POSTSCRIPT_DATA: Data = Data::new(include_bytes!("postscript.bin"));
/// Pygments' `PostScriptLexer`.
#[cfg(feature = "lexers-graphics")]
pub(crate) static POSTSCRIPT: Info = Info {
    name: "PostScript",
    aliases: &["postscript", "postscr"],
    kind: Kind::Data(&POSTSCRIPT_DATA),
};

#[cfg(feature = "pot")]
pub(crate) static POT_DATA: Data = Data::new(include_bytes!("pot.bin"));
/// Pygments' `GettextLexer`.
#[cfg(feature = "pot")]
pub(crate) static POT: Info = Info {
    name: "Gettext Catalog",
    aliases: &["pot", "po"],
    kind: Kind::Data(&POT_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static POWERSHELL_DATA: Data = Data::new(include_bytes!("powershell.bin"));
/// Pygments' `PowerShellLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static POWERSHELL: Info = Info {
    name: "PowerShell",
    aliases: &["powershell", "pwsh", "posh", "ps1", "psm1"],
    kind: Kind::Data(&POWERSHELL_DATA),
};

#[cfg(feature = "lexers-procfile")]
pub(crate) static PROCFILE_DATA: Data = Data::new(include_bytes!("procfile.bin"));
/// Pygments' `ProcfileLexer`.
#[cfg(feature = "lexers-procfile")]
pub(crate) static PROCFILE: Info = Info {
    name: "Procfile",
    aliases: &["procfile"],
    kind: Kind::Data(&PROCFILE_DATA),
};

#[cfg(feature = "lexers-prolog")]
pub(crate) static PROLOG_DATA: Data = Data::new(include_bytes!("prolog.bin"));
/// Pygments' `PrologLexer`.
#[cfg(feature = "lexers-prolog")]
pub(crate) static PROLOG: Info = Info {
    name: "Prolog",
    aliases: &["prolog"],
    kind: Kind::Data(&PROLOG_DATA),
};

#[cfg(feature = "lexers-promql")]
pub(crate) static PROMQL_DATA: Data = Data::new(include_bytes!("promql.bin"));
/// Pygments' `PromQLLexer`.
#[cfg(feature = "lexers-promql")]
pub(crate) static PROMQL: Info = Info {
    name: "PromQL",
    aliases: &["promql"],
    kind: Kind::Data(&PROMQL_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static PROPERTIES_DATA: Data = Data::new(include_bytes!("properties.bin"));
/// Pygments' `PropertiesLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static PROPERTIES: Info = Info {
    name: "Properties",
    aliases: &["properties", "jproperties"],
    kind: Kind::Data(&PROPERTIES_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static PROTOBUF_DATA: Data = Data::new(include_bytes!("protobuf.bin"));
/// Pygments' `ProtoBufLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static PROTOBUF: Info = Info {
    name: "Protocol Buffer",
    aliases: &["protobuf", "proto"],
    kind: Kind::Data(&PROTOBUF_DATA),
};

#[cfg(feature = "lexers-prql")]
pub(crate) static PRQL_DATA: Data = Data::new(include_bytes!("prql.bin"));
/// Pygments' `PrqlLexer`.
#[cfg(feature = "lexers-prql")]
pub(crate) static PRQL: Info = Info {
    name: "PRQL",
    aliases: &["prql"],
    kind: Kind::Data(&PRQL_DATA),
};

#[cfg(feature = "lexers-ptx")]
pub(crate) static PTX_DATA: Data = Data::new(include_bytes!("ptx.bin"));
/// Pygments' `PtxLexer`.
#[cfg(feature = "lexers-ptx")]
pub(crate) static PTX: Info = Info {
    name: "PTX",
    aliases: &["ptx"],
    kind: Kind::Data(&PTX_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static PUPPET_DATA: Data = Data::new(include_bytes!("puppet.bin"));
/// Pygments' `PuppetLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static PUPPET: Info = Info {
    name: "Puppet",
    aliases: &["puppet"],
    kind: Kind::Data(&PUPPET_DATA),
};

#[cfg(feature = "lexers-purescript")]
pub(crate) static PURESCRIPT_DATA: Data = Data::new(include_bytes!("purescript.bin"));
/// Pygments' `PureScriptLexer`.
#[cfg(feature = "lexers-purescript")]
pub(crate) static PURESCRIPT: Info = Info {
    name: "PureScript",
    aliases: &["purescript", "purs"],
    kind: Kind::Data(&PURESCRIPT_DATA),
};

#[cfg(feature = "lexers-python")]
pub(crate) static PY2TB_DATA: Data = Data::new(include_bytes!("py2tb.bin"));
/// Pygments' `Python2TracebackLexer`.
#[cfg(feature = "lexers-python")]
pub(crate) static PY2TB: Info = Info {
    name: "Python 2.x Traceback",
    aliases: &["py2tb"],
    kind: Kind::Data(&PY2TB_DATA),
};

/// Pygments' `PythonConsoleLexer`.
#[cfg(feature = "pycon")]
pub(crate) static PYCON: Info = Info {
    name: "Python console session",
    aliases: &["pycon", "python-console"],
    kind: Kind::Native(crate::custom::sessions::pycon),
};

#[cfg(feature = "pycon")]
pub(crate) static PYCON_BASE_DATA: Data = Data::new(include_bytes!("pycon_base.bin"));
/// Pygments' `_PythonConsoleLexerBase`.
#[cfg(feature = "pycon")]
pub(crate) static PYCON_BASE: Info = Info {
    name: "Python console session",
    aliases: &["pycon", "python-console"],
    kind: Kind::Data(&PYCON_BASE_DATA),
};

#[cfg(feature = "pytb")]
pub(crate) static PYTB_DATA: Data = Data::new(include_bytes!("pytb.bin"));
/// Pygments' `PythonTracebackLexer`.
#[cfg(feature = "pytb")]
pub(crate) static PYTB: Info = Info {
    name: "Python Traceback",
    aliases: &["pytb", "py3tb"],
    kind: Kind::Data(&PYTB_DATA),
};

#[cfg(feature = "python")]
pub(crate) static PYTHON_DATA: Data = Data::new(include_bytes!("python.bin"));
/// Pygments' `PythonLexer`.
#[cfg(feature = "python")]
pub(crate) static PYTHON: Info = Info {
    name: "Python",
    aliases: &["python", "py", "sage", "python3", "py3", "bazel", "starlark", "pyi"],
    kind: Kind::Data(&PYTHON_DATA),
};

#[cfg(feature = "lexers-python")]
pub(crate) static PYTHON2_DATA: Data = Data::new(include_bytes!("python2.bin"));
/// Pygments' `Python2Lexer`.
#[cfg(feature = "lexers-python")]
pub(crate) static PYTHON2: Info = Info {
    name: "Python 2.x",
    aliases: &["python2", "py2"],
    kind: Kind::Data(&PYTHON2_DATA),
};

#[cfg(feature = "lexers-q")]
pub(crate) static Q_DATA: Data = Data::new(include_bytes!("q.bin"));
/// Pygments' `QLexer`.
#[cfg(feature = "lexers-q")]
pub(crate) static Q: Info = Info {
    name: "Q",
    aliases: &["q"],
    kind: Kind::Data(&Q_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static QBASIC_DATA: Data = Data::new(include_bytes!("qbasic.bin"));
/// Pygments' `QBasicLexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static QBASIC: Info = Info {
    name: "QBasic",
    aliases: &["qbasic", "basic"],
    kind: Kind::Data(&QBASIC_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static RACKET_DATA: Data = Data::new(include_bytes!("racket.bin"));
/// Pygments' `RacketLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static RACKET: Info = Info {
    name: "Racket",
    aliases: &["racket", "rkt"],
    kind: Kind::Data(&RACKET_DATA),
};

#[cfg(feature = "lexers-r")]
pub(crate) static RD_DATA: Data = Data::new(include_bytes!("rd.bin"));
/// Pygments' `RdLexer`.
#[cfg(feature = "lexers-r")]
pub(crate) static RD: Info = Info {
    name: "Rd",
    aliases: &["rd"],
    kind: Kind::Data(&RD_DATA),
};

#[cfg(feature = "lexers-ml")]
pub(crate) static REASONML_DATA: Data = Data::new(include_bytes!("reasonml.bin"));
/// Pygments' `ReasonLexer`.
#[cfg(feature = "lexers-ml")]
pub(crate) static REASONML: Info = Info {
    name: "ReasonML",
    aliases: &["reasonml", "reason"],
    kind: Kind::Data(&REASONML_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static REGISTRY_DATA: Data = Data::new(include_bytes!("registry.bin"));
/// Pygments' `RegeditLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static REGISTRY: Info = Info {
    name: "reg",
    aliases: &["registry"],
    kind: Kind::Data(&REGISTRY_DATA),
};

#[cfg(feature = "lexers-rego")]
pub(crate) static REGO_DATA: Data = Data::new(include_bytes!("rego.bin"));
/// Pygments' `RegoLexer`.
#[cfg(feature = "lexers-rego")]
pub(crate) static REGO: Info = Info {
    name: "Rego",
    aliases: &["rego"],
    kind: Kind::Data(&REGO_DATA),
};

#[cfg(feature = "restructuredtext")]
pub(crate) static RESTRUCTUREDTEXT_DATA: Data = Data::new(include_bytes!("restructuredtext.bin"));
/// Pygments' `RstLexer`.
#[cfg(feature = "restructuredtext")]
pub(crate) static RESTRUCTUREDTEXT: Info = Info {
    name: "reStructuredText",
    aliases: &["restructuredtext", "rst", "rest"],
    kind: Kind::Data(&RESTRUCTUREDTEXT_DATA),
};

#[cfg(feature = "ruby")]
pub(crate) static RUBY_DATA: Data = Data::new(include_bytes!("ruby.bin"));
/// Pygments' `RubyLexer`.
#[cfg(feature = "ruby")]
pub(crate) static RUBY: Info = Info {
    name: "Ruby",
    aliases: &["ruby", "rb", "duby"],
    kind: Kind::Data(&RUBY_DATA),
};

#[cfg(feature = "rust")]
pub(crate) static RUST_DATA: Data = Data::new(include_bytes!("rust.bin"));
/// Pygments' `RustLexer`.
#[cfg(feature = "rust")]
pub(crate) static RUST: Info = Info {
    name: "Rust",
    aliases: &["rust", "rs"],
    kind: Kind::Data(&RUST_DATA),
};

#[cfg(feature = "lexers-sas")]
pub(crate) static SAS_DATA: Data = Data::new(include_bytes!("sas.bin"));
/// Pygments' `SASLexer`.
#[cfg(feature = "lexers-sas")]
pub(crate) static SAS: Info = Info {
    name: "SAS",
    aliases: &["sas"],
    kind: Kind::Data(&SAS_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static SCALA_DATA: Data = Data::new(include_bytes!("scala.bin"));
/// Pygments' `ScalaLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static SCALA: Info = Info {
    name: "Scala",
    aliases: &["scala"],
    kind: Kind::Data(&SCALA_DATA),
};

#[cfg(feature = "lexers-matlab")]
pub(crate) static SCILAB_DATA: Data = Data::new(include_bytes!("scilab.bin"));
/// Pygments' `ScilabLexer`.
#[cfg(feature = "lexers-matlab")]
pub(crate) static SCILAB: Info = Info {
    name: "Scilab",
    aliases: &["scilab"],
    kind: Kind::Data(&SCILAB_DATA),
};

#[cfg(feature = "lexers-css")]
pub(crate) static SCSS_DATA: Data = Data::new(include_bytes!("scss.bin"));
/// Pygments' `ScssLexer`.
#[cfg(feature = "lexers-css")]
pub(crate) static SCSS: Info = Info {
    name: "SCSS",
    aliases: &["scss"],
    kind: Kind::Data(&SCSS_DATA),
};

#[cfg(feature = "lexers-textedit")]
pub(crate) static SED_DATA: Data = Data::new(include_bytes!("sed.bin"));
/// Pygments' `SedLexer`.
#[cfg(feature = "lexers-textedit")]
pub(crate) static SED: Info = Info {
    name: "Sed",
    aliases: &["sed", "gsed", "ssed"],
    kind: Kind::Data(&SED_DATA),
};

#[cfg(feature = "lexers-sieve")]
pub(crate) static SIEVE_DATA: Data = Data::new(include_bytes!("sieve.bin"));
/// Pygments' `SieveLexer`.
#[cfg(feature = "lexers-sieve")]
pub(crate) static SIEVE: Info = Info {
    name: "Sieve",
    aliases: &["sieve"],
    kind: Kind::Data(&SIEVE_DATA),
};

#[cfg(feature = "lexers-dalvik")]
pub(crate) static SMALI_DATA: Data = Data::new(include_bytes!("smali.bin"));
/// Pygments' `SmaliLexer`.
#[cfg(feature = "lexers-dalvik")]
pub(crate) static SMALI: Info = Info {
    name: "Smali",
    aliases: &["smali"],
    kind: Kind::Data(&SMALI_DATA),
};

#[cfg(feature = "lexers-smalltalk")]
pub(crate) static SMALLTALK_DATA: Data = Data::new(include_bytes!("smalltalk.bin"));
/// Pygments' `SmalltalkLexer`.
#[cfg(feature = "lexers-smalltalk")]
pub(crate) static SMALLTALK: Info = Info {
    name: "Smalltalk",
    aliases: &["smalltalk", "squeak", "st"],
    kind: Kind::Data(&SMALLTALK_DATA),
};

#[cfg(feature = "lexers-smithy")]
pub(crate) static SMITHY_DATA: Data = Data::new(include_bytes!("smithy.bin"));
/// Pygments' `SmithyLexer`.
#[cfg(feature = "lexers-smithy")]
pub(crate) static SMITHY: Info = Info {
    name: "Smithy",
    aliases: &["smithy"],
    kind: Kind::Data(&SMITHY_DATA),
};

#[cfg(feature = "lexers-solidity")]
pub(crate) static SOLIDITY_DATA: Data = Data::new(include_bytes!("solidity.bin"));
/// Pygments' `SolidityLexer`.
#[cfg(feature = "lexers-solidity")]
pub(crate) static SOLIDITY: Info = Info {
    name: "Solidity",
    aliases: &["solidity"],
    kind: Kind::Data(&SOLIDITY_DATA),
};

#[cfg(feature = "lexers-rdf")]
pub(crate) static SPARQL_DATA: Data = Data::new(include_bytes!("sparql.bin"));
/// Pygments' `SparqlLexer`.
#[cfg(feature = "lexers-rdf")]
pub(crate) static SPARQL: Info = Info {
    name: "SPARQL",
    aliases: &["sparql"],
    kind: Kind::Data(&SPARQL_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static SPEC_DATA: Data = Data::new(include_bytes!("spec.bin"));
/// Pygments' `RPMSpecLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static SPEC: Info = Info {
    name: "RPMSpec",
    aliases: &["spec"],
    kind: Kind::Data(&SPEC_DATA),
};

#[cfg(feature = "lexers-r")]
pub(crate) static SPLUS_DATA: Data = Data::new(include_bytes!("splus.bin"));
/// Pygments' `SLexer`.
#[cfg(feature = "lexers-r")]
pub(crate) static SPLUS: Info = Info {
    name: "S",
    aliases: &["splus", "s", "r"],
    kind: Kind::Data(&SPLUS_DATA),
};

#[cfg(feature = "sql")]
pub(crate) static SQL_DATA: Data = Data::new(include_bytes!("sql.bin"));
/// Pygments' `SqlLexer`.
#[cfg(feature = "sql")]
pub(crate) static SQL: Info = Info {
    name: "SQL",
    aliases: &["sql"],
    kind: Kind::Data(&SQL_DATA),
};

/// Pygments' `SqlJinjaLexer`.
#[cfg(feature = "sql+jinja")]
pub(crate) static SQL_JINJA: Info = Info {
    name: "SQL+Jinja",
    aliases: &["sql+jinja"],
    kind: Kind::Delegate {
        root: &SQL,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "lexers-configs")]
pub(crate) static SQUIDCONF_DATA: Data = Data::new(include_bytes!("squidconf.bin"));
/// Pygments' `SquidConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static SQUIDCONF: Info = Info {
    name: "SquidConf",
    aliases: &["squidconf", "squid.conf", "squid"],
    kind: Kind::Data(&SQUIDCONF_DATA),
};

#[cfg(feature = "lexers-srcinfo")]
pub(crate) static SRCINFO_DATA: Data = Data::new(include_bytes!("srcinfo.bin"));
/// Pygments' `SrcinfoLexer`.
#[cfg(feature = "lexers-srcinfo")]
pub(crate) static SRCINFO: Info = Info {
    name: "Srcinfo",
    aliases: &["srcinfo"],
    kind: Kind::Data(&SRCINFO_DATA),
};

#[cfg(feature = "lexers-modeling")]
pub(crate) static STAN_DATA: Data = Data::new(include_bytes!("stan.bin"));
/// Pygments' `StanLexer`.
#[cfg(feature = "lexers-modeling")]
pub(crate) static STAN: Info = Info {
    name: "Stan",
    aliases: &["stan"],
    kind: Kind::Data(&STAN_DATA),
};

#[cfg(feature = "lexers-stata")]
pub(crate) static STATA_DATA: Data = Data::new(include_bytes!("stata.bin"));
/// Pygments' `StataLexer`.
#[cfg(feature = "lexers-stata")]
pub(crate) static STATA: Info = Info {
    name: "Stata",
    aliases: &["stata", "do"],
    kind: Kind::Data(&STATA_DATA),
};

#[cfg(feature = "lexers-supercollider")]
pub(crate) static SUPERCOLLIDER_DATA: Data = Data::new(include_bytes!("supercollider.bin"));
/// Pygments' `SuperColliderLexer`.
#[cfg(feature = "lexers-supercollider")]
pub(crate) static SUPERCOLLIDER: Info = Info {
    name: "SuperCollider",
    aliases: &["supercollider", "sc"],
    kind: Kind::Data(&SUPERCOLLIDER_DATA),
};

#[cfg(feature = "swift")]
pub(crate) static SWIFT_DATA: Data = Data::new(include_bytes!("swift.bin"));
/// Pygments' `SwiftLexer`.
#[cfg(feature = "swift")]
pub(crate) static SWIFT: Info = Info {
    name: "Swift",
    aliases: &["swift"],
    kind: Kind::Data(&SWIFT_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static SYSTEMD_DATA: Data = Data::new(include_bytes!("systemd.bin"));
/// Pygments' `SystemdLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static SYSTEMD: Info = Info {
    name: "Systemd",
    aliases: &["systemd"],
    kind: Kind::Data(&SYSTEMD_DATA),
};

#[cfg(feature = "lexers-hdl")]
pub(crate) static SYSTEMVERILOG_DATA: Data = Data::new(include_bytes!("systemverilog.bin"));
/// Pygments' `SystemVerilogLexer`.
#[cfg(feature = "lexers-hdl")]
pub(crate) static SYSTEMVERILOG: Info = Info {
    name: "systemverilog",
    aliases: &["systemverilog", "sv"],
    kind: Kind::Data(&SYSTEMVERILOG_DATA),
};

#[cfg(feature = "lexers-tablegen")]
pub(crate) static TABLEGEN_DATA: Data = Data::new(include_bytes!("tablegen.bin"));
/// Pygments' `TableGenLexer`.
#[cfg(feature = "lexers-tablegen")]
pub(crate) static TABLEGEN: Info = Info {
    name: "TableGen",
    aliases: &["tablegen", "td"],
    kind: Kind::Data(&TABLEGEN_DATA),
};

#[cfg(feature = "lexers-testing")]
pub(crate) static TAP_DATA: Data = Data::new(include_bytes!("tap.bin"));
/// Pygments' `TAPLexer`.
#[cfg(feature = "lexers-testing")]
pub(crate) static TAP: Info = Info {
    name: "TAP",
    aliases: &["tap"],
    kind: Kind::Data(&TAP_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static TASM_DATA: Data = Data::new(include_bytes!("tasm.bin"));
/// Pygments' `TasmLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static TASM: Info = Info {
    name: "TASM",
    aliases: &["tasm"],
    kind: Kind::Data(&TASM_DATA),
};

#[cfg(feature = "lexers-tcl")]
pub(crate) static TCL_DATA: Data = Data::new(include_bytes!("tcl.bin"));
/// Pygments' `TclLexer`.
#[cfg(feature = "lexers-tcl")]
pub(crate) static TCL: Info = Info {
    name: "Tcl",
    aliases: &["tcl"],
    kind: Kind::Data(&TCL_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static TCSH_DATA: Data = Data::new(include_bytes!("tcsh.bin"));
/// Pygments' `TcshLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static TCSH: Info = Info {
    name: "Tcsh",
    aliases: &["tcsh", "csh"],
    kind: Kind::Data(&TCSH_DATA),
};

#[cfg(feature = "tex")]
pub(crate) static TEX_DATA: Data = Data::new(include_bytes!("tex.bin"));
/// Pygments' `TexLexer`.
#[cfg(feature = "tex")]
pub(crate) static TEX: Info = Info {
    name: "TeX",
    aliases: &["tex", "latex"],
    kind: Kind::Data(&TEX_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static THRIFT_DATA: Data = Data::new(include_bytes!("thrift.bin"));
/// Pygments' `ThriftLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static THRIFT: Info = Info {
    name: "Thrift",
    aliases: &["thrift"],
    kind: Kind::Data(&THRIFT_DATA),
};

#[cfg(feature = "lexers-textfmts")]
pub(crate) static TODOTXT_DATA: Data = Data::new(include_bytes!("todotxt.bin"));
/// Pygments' `TodotxtLexer`.
#[cfg(feature = "lexers-textfmts")]
pub(crate) static TODOTXT: Info = Info {
    name: "Todotxt",
    aliases: &["todotxt"],
    kind: Kind::Data(&TODOTXT_DATA),
};

#[cfg(feature = "toml")]
pub(crate) static TOML_DATA: Data = Data::new(include_bytes!("toml.bin"));
/// Pygments' `TOMLLexer`.
#[cfg(feature = "toml")]
pub(crate) static TOML: Info = Info {
    name: "TOML",
    aliases: &["toml"],
    kind: Kind::Data(&TOML_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static TRAC_WIKI_DATA: Data = Data::new(include_bytes!("trac_wiki.bin"));
/// Pygments' `MoinWikiLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static TRAC_WIKI: Info = Info {
    name: "MoinMoin/Trac Wiki markup",
    aliases: &["trac-wiki", "moin"],
    kind: Kind::Data(&TRAC_WIKI_DATA),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static TSQL_DATA: Data = Data::new(include_bytes!("tsql.bin"));
/// Pygments' `TransactSqlLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static TSQL: Info = Info {
    name: "Transact-SQL",
    aliases: &["tsql", "t-sql"],
    kind: Kind::Data(&TSQL_DATA),
};

#[cfg(feature = "lexers-jsx")]
pub(crate) static TSX_DATA: Data = Data::new(include_bytes!("tsx.bin"));
/// Pygments' `TsxLexer`.
#[cfg(feature = "lexers-jsx")]
pub(crate) static TSX: Info = Info {
    name: "TSX",
    aliases: &["tsx"],
    kind: Kind::Data(&TSX_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static TWIG_DATA: Data = Data::new(include_bytes!("twig.bin"));
/// Pygments' `TwigLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static TWIG: Info = Info {
    name: "Twig",
    aliases: &["twig"],
    kind: Kind::Data(&TWIG_DATA),
};

#[cfg(feature = "typescript")]
pub(crate) static TYPESCRIPT_DATA: Data = Data::new(include_bytes!("typescript.bin"));
/// Pygments' `TypeScriptLexer`.
#[cfg(feature = "typescript")]
pub(crate) static TYPESCRIPT: Info = Info {
    name: "TypeScript",
    aliases: &["typescript", "ts"],
    kind: Kind::Data(&TYPESCRIPT_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static UNIXCONFIG_DATA: Data = Data::new(include_bytes!("unixconfig.bin"));
/// Pygments' `UnixConfigLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static UNIXCONFIG: Info = Info {
    name: "Unix/Linux config files",
    aliases: &["unixconfig", "linuxconfig"],
    kind: Kind::Data(&UNIXCONFIG_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static URLENCODED_DATA: Data = Data::new(include_bytes!("urlencoded.bin"));
/// Pygments' `UrlEncodedLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static URLENCODED: Info = Info {
    name: "urlencoded",
    aliases: &["urlencoded"],
    kind: Kind::Data(&URLENCODED_DATA),
};

#[cfg(feature = "lexers-usd")]
pub(crate) static USD_DATA: Data = Data::new(include_bytes!("usd.bin"));
/// Pygments' `UsdLexer`.
#[cfg(feature = "lexers-usd")]
pub(crate) static USD: Info = Info {
    name: "USD",
    aliases: &["usd", "usda"],
    kind: Kind::Data(&USD_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static VALA_DATA: Data = Data::new(include_bytes!("vala.bin"));
/// Pygments' `ValaLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static VALA: Info = Info {
    name: "Vala",
    aliases: &["vala", "vapi"],
    kind: Kind::Data(&VALA_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static VB_NET_DATA: Data = Data::new(include_bytes!("vb_net.bin"));
/// Pygments' `VbNetLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static VB_NET: Info = Info {
    name: "VB.net",
    aliases: &["vb.net", "vbnet", "lobas", "oobas", "sobas", "visual-basic", "visualbasic"],
    kind: Kind::Data(&VB_NET_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static VBSCRIPT_DATA: Data = Data::new(include_bytes!("vbscript.bin"));
/// Pygments' `VBScriptLexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static VBSCRIPT: Info = Info {
    name: "VBScript",
    aliases: &["vbscript"],
    kind: Kind::Data(&VBSCRIPT_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static VELOCITY_DATA: Data = Data::new(include_bytes!("velocity.bin"));
/// Pygments' `VelocityLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static VELOCITY: Info = Info {
    name: "Velocity",
    aliases: &["velocity"],
    kind: Kind::Data(&VELOCITY_DATA),
};

#[cfg(feature = "lexers-hdl")]
pub(crate) static VERILOG_DATA: Data = Data::new(include_bytes!("verilog.bin"));
/// Pygments' `VerilogLexer`.
#[cfg(feature = "lexers-hdl")]
pub(crate) static VERILOG: Info = Info {
    name: "verilog",
    aliases: &["verilog", "v"],
    kind: Kind::Data(&VERILOG_DATA),
};

#[cfg(feature = "lexers-hdl")]
pub(crate) static VHDL_DATA: Data = Data::new(include_bytes!("vhdl.bin"));
/// Pygments' `VhdlLexer`.
#[cfg(feature = "lexers-hdl")]
pub(crate) static VHDL: Info = Info {
    name: "vhdl",
    aliases: &["vhdl"],
    kind: Kind::Data(&VHDL_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static VUE_DATA: Data = Data::new(include_bytes!("vue.bin"));
/// Pygments' `VueLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static VUE: Info = Info {
    name: "Vue",
    aliases: &["vue"],
    kind: Kind::Data(&VUE_DATA),
};

#[cfg(feature = "lexers-vyper")]
pub(crate) static VYPER_DATA: Data = Data::new(include_bytes!("vyper.bin"));
/// Pygments' `VyperLexer`.
#[cfg(feature = "lexers-vyper")]
pub(crate) static VYPER: Info = Info {
    name: "Vyper",
    aliases: &["vyper"],
    kind: Kind::Data(&VYPER_DATA),
};

#[cfg(feature = "lexers-webassembly")]
pub(crate) static WAST_DATA: Data = Data::new(include_bytes!("wast.bin"));
/// Pygments' `WatLexer`.
#[cfg(feature = "lexers-webassembly")]
pub(crate) static WAST: Info = Info {
    name: "WebAssembly",
    aliases: &["wast", "wat"],
    kind: Kind::Data(&WAST_DATA),
};

#[cfg(feature = "lexers-diff")]
pub(crate) static WDIFF_DATA: Data = Data::new(include_bytes!("wdiff.bin"));
/// Pygments' `WDiffLexer`.
#[cfg(feature = "lexers-diff")]
pub(crate) static WDIFF: Info = Info {
    name: "WDiff",
    aliases: &["wdiff"],
    kind: Kind::Data(&WDIFF_DATA),
};

#[cfg(feature = "lexers-webidl")]
pub(crate) static WEBIDL_DATA: Data = Data::new(include_bytes!("webidl.bin"));
/// Pygments' `WebIDLLexer`.
#[cfg(feature = "lexers-webidl")]
pub(crate) static WEBIDL: Info = Info {
    name: "Web IDL",
    aliases: &["webidl"],
    kind: Kind::Data(&WEBIDL_DATA),
};

#[cfg(feature = "lexers-wgsl")]
pub(crate) static WGSL_DATA: Data = Data::new(include_bytes!("wgsl.bin"));
/// Pygments' `WgslLexer`.
#[cfg(feature = "lexers-wgsl")]
pub(crate) static WGSL: Info = Info {
    name: "WebGPU Shading Language",
    aliases: &["wgsl"],
    kind: Kind::Data(&WGSL_DATA),
};

#[cfg(feature = "xml")]
pub(crate) static XML_DATA: Data = Data::new(include_bytes!("xml.bin"));
/// Pygments' `XmlLexer`.
#[cfg(feature = "xml")]
pub(crate) static XML: Info = Info {
    name: "XML",
    aliases: &["xml"],
    kind: Kind::Data(&XML_DATA),
};

/// Pygments' `XmlDjangoLexer`.
#[cfg(feature = "xml+django")]
pub(crate) static XML_DJANGO: Info = Info {
    name: "XML+Django/Jinja",
    aliases: &["xml+django", "xml+jinja"],
    kind: Kind::Delegate {
        root: &XML,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

/// Pygments' `XmlPhpLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_PHP: Info = Info {
    name: "XML+PHP",
    aliases: &["xml+php"],
    kind: Kind::Delegate {
        root: &XML,
        language: &PHP,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "lexers-xorg")]
pub(crate) static XORG_CONF_DATA: Data = Data::new(include_bytes!("xorg_conf.bin"));
/// Pygments' `XorgLexer`.
#[cfg(feature = "lexers-xorg")]
pub(crate) static XORG_CONF: Info = Info {
    name: "Xorg",
    aliases: &["xorg.conf"],
    kind: Kind::Data(&XORG_CONF_DATA),
};

#[cfg(feature = "yaml")]
pub(crate) static YAML_DATA: Data = Data::new(include_bytes!("yaml.bin"));
/// Pygments' `YamlLexer`.
#[cfg(feature = "yaml")]
pub(crate) static YAML: Info = Info {
    name: "YAML",
    aliases: &["yaml", "yml"],
    kind: Kind::Data(&YAML_DATA),
};

/// Pygments' `YamlJinjaLexer`.
#[cfg(feature = "yaml+jinja")]
pub(crate) static YAML_JINJA: Info = Info {
    name: "YAML+Jinja",
    aliases: &["yaml+jinja", "salt", "sls"],
    kind: Kind::Delegate {
        root: &YAML,
        language: &DJANGO,
        needle: crate::Token::Other,
    },
};

#[cfg(feature = "lexers-yang")]
pub(crate) static YANG_DATA: Data = Data::new(include_bytes!("yang.bin"));
/// Pygments' `YangLexer`.
#[cfg(feature = "lexers-yang")]
pub(crate) static YANG: Info = Info {
    name: "YANG",
    aliases: &["yang"],
    kind: Kind::Data(&YANG_DATA),
};

#[cfg(feature = "lexers-yara")]
pub(crate) static YARA_DATA: Data = Data::new(include_bytes!("yara.bin"));
/// Pygments' `YaraLexer`.
#[cfg(feature = "lexers-yara")]
pub(crate) static YARA: Info = Info {
    name: "YARA",
    aliases: &["yara", "yar"],
    kind: Kind::Data(&YARA_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static ZEEK_DATA: Data = Data::new(include_bytes!("zeek.bin"));
/// Pygments' `ZeekLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static ZEEK: Info = Info {
    name: "Zeek",
    aliases: &["zeek", "bro"],
    kind: Kind::Data(&ZEEK_DATA),
};

#[cfg(feature = "zig")]
pub(crate) static ZIG_DATA: Data = Data::new(include_bytes!("zig.bin"));
/// Pygments' `ZigLexer`.
#[cfg(feature = "zig")]
pub(crate) static ZIG: Info = Info {
    name: "Zig",
    aliases: &["zig"],
    kind: Kind::Data(&ZIG_DATA),
};

#[cfg(feature = "lexers-dns")]
pub(crate) static ZONE_DATA: Data = Data::new(include_bytes!("zone.bin"));
/// Pygments' `DnsZoneLexer`.
#[cfg(feature = "lexers-dns")]
pub(crate) static ZONE: Info = Info {
    name: "Zone",
    aliases: &["zone"],
    kind: Kind::Data(&ZONE_DATA),
};

/// The lexers, by grammar.
pub(crate) static LEXERS: &[&Info] = &[
    &TEXT,
    #[cfg(feature = "lexers-business")]
    &ABAP,
    #[cfg(feature = "lexers-grammar_notation")]
    &ABNF,
    #[cfg(feature = "lexers-actionscript")]
    &ACTIONSCRIPT,
    #[cfg(feature = "lexers-actionscript")]
    &ACTIONSCRIPT3,
    #[cfg(feature = "lexers-ada")]
    &ADA,
    #[cfg(feature = "lexers-haskell")]
    &AGDA,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_CPP,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_CSHARP,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_JAVA,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_PYTHON,
    #[cfg(feature = "lexers-configs")]
    &APACHECONF,
    #[cfg(feature = "lexers-scripting")]
    &APPLESCRIPT,
    #[cfg(feature = "lexers-asc")]
    &ASC,
    #[cfg(feature = "lexers-asn1")]
    &ASN1,
    #[cfg(feature = "lexers-automation")]
    &AUTOHOTKEY,
    #[cfg(feature = "lexers-automation")]
    &AUTOIT,
    #[cfg(feature = "lexers-textedit")]
    &AWK,
    #[cfg(feature = "basemake")]
    &BASEMAKE,
    #[cfg(feature = "bash")]
    &BASH,
    #[cfg(feature = "lexers-shell")]
    &BATCH,
    #[cfg(feature = "lexers-markup")]
    &BBCODE,
    #[cfg(feature = "lexers-bitbake")]
    &BITBAKE,
    #[cfg(feature = "lexers-grammar_notation")]
    &BNF,
    #[cfg(feature = "c")]
    &C,
    #[cfg(feature = "lexers-asm")]
    &C_OBJDUMP,
    #[cfg(feature = "lexers-configs")]
    &CADDYFILE,
    #[cfg(feature = "lexers-capnproto")]
    &CAPNP,
    #[cfg(feature = "lexers-configs")]
    &CFENGINE3,
    #[cfg(feature = "lexers-chapel")]
    &CHAPEL,
    #[cfg(feature = "lexers-jvm")]
    &CLOJURE,
    #[cfg(feature = "lexers-jvm")]
    &CLOJURESCRIPT,
    #[cfg(feature = "cmake")]
    &CMAKE,
    #[cfg(feature = "lexers-business")]
    &COBOL,
    #[cfg(feature = "lexers-business")]
    &COBOLFREE,
    #[cfg(feature = "lexers-codeql")]
    &CODEQL,
    #[cfg(feature = "lexers-javascript")]
    &COFFEESCRIPT,
    #[cfg(feature = "console")]
    &CONSOLE,
    #[cfg(feature = "lexers-theorem")]
    &COQ,
    #[cfg(feature = "cpp")]
    &CPP,
    #[cfg(feature = "lexers-asm")]
    &CPP_OBJDUMP,
    #[cfg(feature = "csharp")]
    &CSHARP,
    #[cfg(feature = "css")]
    &CSS,
    #[cfg(feature = "css+django")]
    &CSS_DJANGO,
    #[cfg(feature = "lexers-templates")]
    &CSS_MAKO,
    #[cfg(feature = "lexers-templates")]
    &CSS_PHP,
    #[cfg(feature = "lexers-graph")]
    &CYPHER,
    #[cfg(feature = "lexers-python")]
    &CYTHON,
    #[cfg(feature = "lexers-d")]
    &D,
    #[cfg(feature = "lexers-javascript")]
    &DART,
    #[cfg(feature = "lexers-dax")]
    &DAX,
    #[cfg(feature = "lexers-installers")]
    &DEBCONTROL,
    #[cfg(feature = "lexers-installers")]
    &DEBIAN_SOURCES,
    #[cfg(feature = "lexers-installers")]
    &DEBSOURCES,
    #[cfg(feature = "lexers-configs")]
    &DESKTOP,
    #[cfg(feature = "lexers-devicetree")]
    &DEVICETREE,
    #[cfg(feature = "diff")]
    &DIFF,
    #[cfg(feature = "django")]
    &DJANGO,
    #[cfg(feature = "docker")]
    &DOCKER,
    #[cfg(feature = "lexers-html")]
    &DTD,
    #[cfg(feature = "lexers-parsers")]
    &EBNF,
    #[cfg(feature = "lexers-eiffel")]
    &EIFFEL,
    #[cfg(feature = "lexers-elm")]
    &ELM,
    #[cfg(feature = "lexers-erlang")]
    &ERLANG,
    #[cfg(feature = "lexers-factor")]
    &FACTOR,
    #[cfg(feature = "lexers-lisp")]
    &FENNEL,
    #[cfg(feature = "lexers-shell")]
    &FISH,
    #[cfg(feature = "lexers-forth")]
    &FORTH,
    #[cfg(feature = "lexers-fortran")]
    &FORTRAN,
    #[cfg(feature = "lexers-foxpro")]
    &FOXPRO,
    #[cfg(feature = "lexers-dotnet")]
    &FSHARP,
    #[cfg(feature = "lexers-asm")]
    &GAS,
    #[cfg(feature = "lexers-gcodelexer")]
    &GCODE,
    #[cfg(feature = "lexers-gdscript")]
    &GDSCRIPT,
    #[cfg(feature = "lexers-testing")]
    &GHERKIN,
    #[cfg(feature = "lexers-gleam")]
    &GLEAM,
    #[cfg(feature = "lexers-graphics")]
    &GLSL,
    #[cfg(feature = "lexers-graphics")]
    &GNUPLOT,
    #[cfg(feature = "go")]
    &GO,
    #[cfg(feature = "lexers-sql")]
    &GOOGLESQL,
    #[cfg(feature = "lexers-graphql")]
    &GRAPHQL,
    #[cfg(feature = "lexers-graphviz")]
    &GRAPHVIZ,
    #[cfg(feature = "lexers-markup")]
    &GROFF,
    #[cfg(feature = "groovy")]
    &GROOVY,
    #[cfg(feature = "handlebars")]
    &HANDLEBARS,
    #[cfg(feature = "lexers-haskell")]
    &HASKELL,
    #[cfg(feature = "lexers-hexdump")]
    &HEXDUMP,
    #[cfg(feature = "lexers-graphics")]
    &HLSL,
    #[cfg(feature = "html")]
    &HTML,
    #[cfg(feature = "html+django")]
    &HTML_DJANGO,
    #[cfg(feature = "html+handlebars")]
    &HTML_HANDLEBARS,
    #[cfg(feature = "lexers-templates")]
    &HTML_MAKO,
    #[cfg(feature = "lexers-templates")]
    &HTML_NG2,
    #[cfg(feature = "lexers-templates")]
    &HTML_PHP,
    #[cfg(feature = "lexers-templates")]
    &HTML_TWIG,
    #[cfg(feature = "lexers-templates")]
    &HTML_VELOCITY,
    #[cfg(feature = "lexers-lisp")]
    &HYLANG,
    #[cfg(feature = "lexers-haskell")]
    &IDRIS,
    #[cfg(feature = "ini")]
    &INI,
    #[cfg(feature = "lexers-textfmts")]
    &IRC,
    #[cfg(feature = "lexers-theorem")]
    &ISABELLE,
    #[cfg(feature = "lexers-lisp")]
    &JANET,
    #[cfg(feature = "java")]
    &JAVA,
    #[cfg(feature = "javascript")]
    &JAVASCRIPT,
    #[cfg(feature = "javascript+django")]
    &JAVASCRIPT_DJANGO,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_MAKO,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_PHP,
    #[cfg(feature = "lexers-jmespath")]
    &JMESPATH,
    #[cfg(feature = "json")]
    &JSON,
    #[cfg(feature = "lexers-json5")]
    &JSON5,
    #[cfg(feature = "lexers-jsonnet")]
    &JSONNET,
    #[cfg(feature = "jsx")]
    &JSX,
    #[cfg(feature = "lexers-julia")]
    &JULIA,
    #[cfg(feature = "lexers-q")]
    &K,
    #[cfg(feature = "lexers-configs")]
    &KCONFIG,
    #[cfg(feature = "lexers-textfmts")]
    &KMSG,
    #[cfg(feature = "kotlin")]
    &KOTLIN,
    #[cfg(feature = "lexers-kusto")]
    &KQL,
    #[cfg(feature = "lexers-ldap")]
    &LDIF,
    #[cfg(feature = "lexers-lean")]
    &LEAN,
    #[cfg(feature = "lexers-lean")]
    &LEAN4,
    #[cfg(feature = "lexers-css")]
    &LESS,
    #[cfg(feature = "lexers-configs")]
    &LIGHTTPD,
    #[cfg(feature = "lexers-templates")]
    &LIQUID,
    #[cfg(feature = "lexers-javascript")]
    &LIVESCRIPT,
    #[cfg(feature = "lexers-asm")]
    &LLVM,
    #[cfg(feature = "lua")]
    &LUA,
    #[cfg(feature = "make")]
    &MAKE,
    #[cfg(feature = "lexers-templates")]
    &MAKO,
    #[cfg(feature = "markdown")]
    &MARKDOWN,
    #[cfg(feature = "lexers-algebra")]
    &MATHEMATICA,
    #[cfg(feature = "lexers-maxima")]
    &MAXIMA,
    #[cfg(feature = "lexers-minecraft")]
    &MCFUNCTION,
    #[cfg(feature = "lexers-meson")]
    &MESON,
    #[cfg(feature = "lexers-mips")]
    &MIPS,
    #[cfg(feature = "lexers-modeling")]
    &MODELICA,
    #[cfg(feature = "lexers-mojo")]
    &MOJO,
    #[cfg(feature = "lexers-actionscript")]
    &MXML,
    #[cfg(feature = "lexers-sql")]
    &MYSQL,
    #[cfg(feature = "lexers-asm")]
    &NASM,
    #[cfg(feature = "lexers-templates")]
    &NG2,
    #[cfg(feature = "lexers-configs")]
    &NGINX,
    #[cfg(feature = "lexers-nimrod")]
    &NIMROD,
    #[cfg(feature = "lexers-nix")]
    &NIXOS,
    #[cfg(feature = "lexers-installers")]
    &NSIS,
    #[cfg(feature = "lexers-asm")]
    &OBJDUMP,
    #[cfg(feature = "lexers-asm")]
    &OBJDUMP_NASM,
    #[cfg(feature = "lexers-ml")]
    &OCAML,
    #[cfg(feature = "lexers-matlab")]
    &OCTAVE,
    #[cfg(feature = "lexers-business")]
    &OPENEDGE,
    #[cfg(feature = "lexers-openscad")]
    &OPENSCAD,
    #[cfg(feature = "lexers-markup")]
    &ORG,
    #[cfg(feature = "lexers-configs")]
    &PACMANCONF,
    #[cfg(feature = "lexers-grammar_notation")]
    &PEG,
    #[cfg(feature = "lexers-perl")]
    &PERL,
    #[cfg(feature = "php")]
    &PHP,
    #[cfg(feature = "lexers-configs")]
    &PKGCONFIG,
    #[cfg(feature = "lexers-graphics")]
    &POSTSCRIPT,
    #[cfg(feature = "pot")]
    &POT,
    #[cfg(feature = "lexers-shell")]
    &POWERSHELL,
    #[cfg(feature = "lexers-procfile")]
    &PROCFILE,
    #[cfg(feature = "lexers-prolog")]
    &PROLOG,
    #[cfg(feature = "lexers-promql")]
    &PROMQL,
    #[cfg(feature = "lexers-configs")]
    &PROPERTIES,
    #[cfg(feature = "lexers-dsls")]
    &PROTOBUF,
    #[cfg(feature = "lexers-prql")]
    &PRQL,
    #[cfg(feature = "lexers-ptx")]
    &PTX,
    #[cfg(feature = "lexers-dsls")]
    &PUPPET,
    #[cfg(feature = "lexers-purescript")]
    &PURESCRIPT,
    #[cfg(feature = "lexers-python")]
    &PY2TB,
    #[cfg(feature = "pycon")]
    &PYCON,
    #[cfg(feature = "pytb")]
    &PYTB,
    #[cfg(feature = "python")]
    &PYTHON,
    #[cfg(feature = "lexers-python")]
    &PYTHON2,
    #[cfg(feature = "lexers-q")]
    &Q,
    #[cfg(feature = "lexers-basic")]
    &QBASIC,
    #[cfg(feature = "lexers-lisp")]
    &RACKET,
    #[cfg(feature = "lexers-r")]
    &RD,
    #[cfg(feature = "lexers-ml")]
    &REASONML,
    #[cfg(feature = "lexers-configs")]
    &REGISTRY,
    #[cfg(feature = "lexers-rego")]
    &REGO,
    #[cfg(feature = "restructuredtext")]
    &RESTRUCTUREDTEXT,
    #[cfg(feature = "ruby")]
    &RUBY,
    #[cfg(feature = "rust")]
    &RUST,
    #[cfg(feature = "lexers-sas")]
    &SAS,
    #[cfg(feature = "lexers-jvm")]
    &SCALA,
    #[cfg(feature = "lexers-matlab")]
    &SCILAB,
    #[cfg(feature = "lexers-css")]
    &SCSS,
    #[cfg(feature = "lexers-textedit")]
    &SED,
    #[cfg(feature = "lexers-sieve")]
    &SIEVE,
    #[cfg(feature = "lexers-dalvik")]
    &SMALI,
    #[cfg(feature = "lexers-smalltalk")]
    &SMALLTALK,
    #[cfg(feature = "lexers-smithy")]
    &SMITHY,
    #[cfg(feature = "lexers-solidity")]
    &SOLIDITY,
    #[cfg(feature = "lexers-rdf")]
    &SPARQL,
    #[cfg(feature = "lexers-installers")]
    &SPEC,
    #[cfg(feature = "lexers-r")]
    &SPLUS,
    #[cfg(feature = "sql")]
    &SQL,
    #[cfg(feature = "sql+jinja")]
    &SQL_JINJA,
    #[cfg(feature = "lexers-configs")]
    &SQUIDCONF,
    #[cfg(feature = "lexers-srcinfo")]
    &SRCINFO,
    #[cfg(feature = "lexers-modeling")]
    &STAN,
    #[cfg(feature = "lexers-stata")]
    &STATA,
    #[cfg(feature = "lexers-supercollider")]
    &SUPERCOLLIDER,
    #[cfg(feature = "swift")]
    &SWIFT,
    #[cfg(feature = "lexers-configs")]
    &SYSTEMD,
    #[cfg(feature = "lexers-hdl")]
    &SYSTEMVERILOG,
    #[cfg(feature = "lexers-tablegen")]
    &TABLEGEN,
    #[cfg(feature = "lexers-testing")]
    &TAP,
    #[cfg(feature = "lexers-asm")]
    &TASM,
    #[cfg(feature = "lexers-tcl")]
    &TCL,
    #[cfg(feature = "lexers-shell")]
    &TCSH,
    #[cfg(feature = "tex")]
    &TEX,
    #[cfg(feature = "lexers-dsls")]
    &THRIFT,
    #[cfg(feature = "lexers-textfmts")]
    &TODOTXT,
    #[cfg(feature = "toml")]
    &TOML,
    #[cfg(feature = "lexers-markup")]
    &TRAC_WIKI,
    #[cfg(feature = "lexers-sql")]
    &TSQL,
    #[cfg(feature = "lexers-jsx")]
    &TSX,
    #[cfg(feature = "lexers-templates")]
    &TWIG,
    #[cfg(feature = "typescript")]
    &TYPESCRIPT,
    #[cfg(feature = "lexers-configs")]
    &UNIXCONFIG,
    #[cfg(feature = "lexers-html")]
    &URLENCODED,
    #[cfg(feature = "lexers-usd")]
    &USD,
    #[cfg(feature = "lexers-c_like")]
    &VALA,
    #[cfg(feature = "lexers-dotnet")]
    &VB_NET,
    #[cfg(feature = "lexers-basic")]
    &VBSCRIPT,
    #[cfg(feature = "lexers-templates")]
    &VELOCITY,
    #[cfg(feature = "lexers-hdl")]
    &VERILOG,
    #[cfg(feature = "lexers-hdl")]
    &VHDL,
    #[cfg(feature = "lexers-html")]
    &VUE,
    #[cfg(feature = "lexers-vyper")]
    &VYPER,
    #[cfg(feature = "lexers-webassembly")]
    &WAST,
    #[cfg(feature = "lexers-diff")]
    &WDIFF,
    #[cfg(feature = "lexers-webidl")]
    &WEBIDL,
    #[cfg(feature = "lexers-wgsl")]
    &WGSL,
    #[cfg(feature = "xml")]
    &XML,
    #[cfg(feature = "xml+django")]
    &XML_DJANGO,
    #[cfg(feature = "lexers-templates")]
    &XML_PHP,
    #[cfg(feature = "lexers-xorg")]
    &XORG_CONF,
    #[cfg(feature = "yaml")]
    &YAML,
    #[cfg(feature = "yaml+jinja")]
    &YAML_JINJA,
    #[cfg(feature = "lexers-yang")]
    &YANG,
    #[cfg(feature = "lexers-yara")]
    &YARA,
    #[cfg(feature = "lexers-dsls")]
    &ZEEK,
    #[cfg(feature = "zig")]
    &ZIG,
    #[cfg(feature = "lexers-dns")]
    &ZONE,
];

/// The data of the lexers, by grammar.
#[allow(dead_code)]
pub(crate) static DATA: &[(&str, &Data)] = &[
    #[cfg(feature = "lexers-business")]
    ("abap", &ABAP_DATA),
    #[cfg(feature = "lexers-grammar_notation")]
    ("abnf", &ABNF_DATA),
    #[cfg(feature = "lexers-actionscript")]
    ("actionscript", &ACTIONSCRIPT_DATA),
    #[cfg(feature = "lexers-actionscript")]
    ("actionscript3", &ACTIONSCRIPT3_DATA),
    #[cfg(feature = "lexers-ada")]
    ("ada", &ADA_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("agda", &AGDA_DATA),
    #[cfg(feature = "lexers-parsers")]
    ("antlr", &ANTLR_DATA),
    #[cfg(feature = "lexers-configs")]
    ("apacheconf", &APACHECONF_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("applescript", &APPLESCRIPT_DATA),
    #[cfg(feature = "lexers-asc")]
    ("asc", &ASC_DATA),
    #[cfg(feature = "lexers-asn1")]
    ("asn1", &ASN1_DATA),
    #[cfg(feature = "lexers-automation")]
    ("autohotkey", &AUTOHOTKEY_DATA),
    #[cfg(feature = "lexers-automation")]
    ("autoit", &AUTOIT_DATA),
    #[cfg(feature = "lexers-textedit")]
    ("awk", &AWK_DATA),
    #[cfg(feature = "basemake")]
    ("basemake", &BASEMAKE_DATA),
    #[cfg(feature = "bash")]
    ("bash", &BASH_DATA),
    #[cfg(feature = "lexers-shell")]
    ("batch", &BATCH_DATA),
    #[cfg(feature = "lexers-markup")]
    ("bbcode", &BBCODE_DATA),
    #[cfg(feature = "lexers-bitbake")]
    ("bitbake", &BITBAKE_DATA),
    #[cfg(feature = "lexers-grammar_notation")]
    ("bnf", &BNF_DATA),
    #[cfg(feature = "c")]
    ("c", &C_DATA),
    #[cfg(feature = "lexers-configs")]
    ("caddyfile", &CADDYFILE_DATA),
    #[cfg(feature = "lexers-capnproto")]
    ("capnp", &CAPNP_DATA),
    #[cfg(feature = "lexers-configs")]
    ("cfengine3", &CFENGINE3_DATA),
    #[cfg(feature = "lexers-chapel")]
    ("chapel", &CHAPEL_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("clojure", &CLOJURE_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("clojurescript", &CLOJURESCRIPT_DATA),
    #[cfg(feature = "cmake")]
    ("cmake", &CMAKE_DATA),
    #[cfg(feature = "lexers-business")]
    ("cobol", &COBOL_DATA),
    #[cfg(feature = "lexers-business")]
    ("cobolfree", &COBOLFREE_DATA),
    #[cfg(feature = "lexers-codeql")]
    ("codeql", &CODEQL_DATA),
    #[cfg(feature = "lexers-javascript")]
    ("coffeescript", &COFFEESCRIPT_DATA),
    #[cfg(feature = "console")]
    ("console", &CONSOLE_DATA),
    #[cfg(feature = "lexers-theorem")]
    ("coq", &COQ_DATA),
    #[cfg(feature = "cpp")]
    ("cpp", &CPP_DATA),
    #[cfg(feature = "csharp")]
    ("csharp", &CSHARP_DATA),
    #[cfg(feature = "css")]
    ("css", &CSS_DATA),
    #[cfg(feature = "lexers-graph")]
    ("cypher", &CYPHER_DATA),
    #[cfg(feature = "lexers-python")]
    ("cython", &CYTHON_DATA),
    #[cfg(feature = "lexers-d")]
    ("d", &D_DATA),
    #[cfg(feature = "lexers-javascript")]
    ("dart", &DART_DATA),
    #[cfg(feature = "lexers-dax")]
    ("dax", &DAX_DATA),
    #[cfg(feature = "lexers-installers")]
    ("debcontrol", &DEBCONTROL_DATA),
    #[cfg(feature = "lexers-installers")]
    ("debian.sources", &DEBIAN_SOURCES_DATA),
    #[cfg(feature = "lexers-installers")]
    ("debsources", &DEBSOURCES_DATA),
    #[cfg(feature = "lexers-configs")]
    ("desktop", &DESKTOP_DATA),
    #[cfg(feature = "lexers-devicetree")]
    ("devicetree", &DEVICETREE_DATA),
    #[cfg(feature = "diff")]
    ("diff", &DIFF_DATA),
    #[cfg(feature = "django")]
    ("django", &DJANGO_DATA),
    #[cfg(feature = "docker")]
    ("docker", &DOCKER_DATA),
    #[cfg(feature = "lexers-html")]
    ("dtd", &DTD_DATA),
    #[cfg(feature = "lexers-parsers")]
    ("ebnf", &EBNF_DATA),
    #[cfg(feature = "lexers-eiffel")]
    ("eiffel", &EIFFEL_DATA),
    #[cfg(feature = "lexers-elm")]
    ("elm", &ELM_DATA),
    #[cfg(feature = "lexers-erlang")]
    ("erlang", &ERLANG_DATA),
    #[cfg(feature = "lexers-factor")]
    ("factor", &FACTOR_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("fennel", &FENNEL_DATA),
    #[cfg(feature = "lexers-shell")]
    ("fish", &FISH_DATA),
    #[cfg(feature = "lexers-forth")]
    ("forth", &FORTH_DATA),
    #[cfg(feature = "lexers-fortran")]
    ("fortran", &FORTRAN_DATA),
    #[cfg(feature = "lexers-foxpro")]
    ("foxpro", &FOXPRO_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("fsharp", &FSHARP_DATA),
    #[cfg(feature = "lexers-asm")]
    ("gas", &GAS_DATA),
    #[cfg(feature = "lexers-gcodelexer")]
    ("gcode", &GCODE_DATA),
    #[cfg(feature = "lexers-gdscript")]
    ("gdscript", &GDSCRIPT_DATA),
    #[cfg(feature = "lexers-testing")]
    ("gherkin", &GHERKIN_DATA),
    #[cfg(feature = "lexers-gleam")]
    ("gleam", &GLEAM_DATA),
    #[cfg(feature = "lexers-graphics")]
    ("glsl", &GLSL_DATA),
    #[cfg(feature = "lexers-graphics")]
    ("gnuplot", &GNUPLOT_DATA),
    #[cfg(feature = "go")]
    ("go", &GO_DATA),
    #[cfg(feature = "lexers-sql")]
    ("googlesql", &GOOGLESQL_DATA),
    #[cfg(feature = "lexers-graphql")]
    ("graphql", &GRAPHQL_DATA),
    #[cfg(feature = "lexers-graphviz")]
    ("graphviz", &GRAPHVIZ_DATA),
    #[cfg(feature = "lexers-markup")]
    ("groff", &GROFF_DATA),
    #[cfg(feature = "groovy")]
    ("groovy", &GROOVY_DATA),
    #[cfg(feature = "handlebars")]
    ("handlebars", &HANDLEBARS_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("haskell", &HASKELL_DATA),
    #[cfg(feature = "lexers-hexdump")]
    ("hexdump", &HEXDUMP_DATA),
    #[cfg(feature = "lexers-graphics")]
    ("hlsl", &HLSL_DATA),
    #[cfg(feature = "html")]
    ("html", &HTML_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("hylang", &HYLANG_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("idris", &IDRIS_DATA),
    #[cfg(feature = "ini")]
    ("ini", &INI_DATA),
    #[cfg(feature = "lexers-textfmts")]
    ("irc", &IRC_DATA),
    #[cfg(feature = "lexers-theorem")]
    ("isabelle", &ISABELLE_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("janet", &JANET_DATA),
    #[cfg(feature = "java")]
    ("java", &JAVA_DATA),
    #[cfg(feature = "javascript")]
    ("javascript", &JAVASCRIPT_DATA),
    #[cfg(feature = "lexers-jmespath")]
    ("jmespath", &JMESPATH_DATA),
    #[cfg(feature = "lexers-json5")]
    ("json5", &JSON5_DATA),
    #[cfg(feature = "lexers-jsonnet")]
    ("jsonnet", &JSONNET_DATA),
    #[cfg(feature = "jsx")]
    ("jsx", &JSX_DATA),
    #[cfg(feature = "lexers-julia")]
    ("julia", &JULIA_DATA),
    #[cfg(feature = "lexers-q")]
    ("k", &K_DATA),
    #[cfg(feature = "lexers-configs")]
    ("kconfig", &KCONFIG_DATA),
    #[cfg(feature = "lexers-textfmts")]
    ("kmsg", &KMSG_DATA),
    #[cfg(feature = "kotlin")]
    ("kotlin", &KOTLIN_DATA),
    #[cfg(feature = "lexers-kusto")]
    ("kql", &KQL_DATA),
    #[cfg(feature = "lexers-ldap")]
    ("ldif", &LDIF_DATA),
    #[cfg(feature = "lexers-lean")]
    ("lean", &LEAN_DATA),
    #[cfg(feature = "lexers-lean")]
    ("lean4", &LEAN4_DATA),
    #[cfg(feature = "lexers-css")]
    ("less", &LESS_DATA),
    #[cfg(feature = "lexers-configs")]
    ("lighttpd", &LIGHTTPD_DATA),
    #[cfg(feature = "lexers-templates")]
    ("liquid", &LIQUID_DATA),
    #[cfg(feature = "lexers-javascript")]
    ("livescript", &LIVESCRIPT_DATA),
    #[cfg(feature = "lexers-asm")]
    ("llvm", &LLVM_DATA),
    #[cfg(feature = "lua")]
    ("lua", &LUA_DATA),
    #[cfg(feature = "make")]
    ("make", &MAKE_DATA),
    #[cfg(feature = "lexers-templates")]
    ("mako", &MAKO_DATA),
    #[cfg(feature = "markdown")]
    ("markdown", &MARKDOWN_DATA),
    #[cfg(feature = "lexers-algebra")]
    ("mathematica", &MATHEMATICA_DATA),
    #[cfg(feature = "lexers-maxima")]
    ("maxima", &MAXIMA_DATA),
    #[cfg(feature = "lexers-minecraft")]
    ("mcfunction", &MCFUNCTION_DATA),
    #[cfg(feature = "lexers-meson")]
    ("meson", &MESON_DATA),
    #[cfg(feature = "lexers-mips")]
    ("mips", &MIPS_DATA),
    #[cfg(feature = "lexers-modeling")]
    ("modelica", &MODELICA_DATA),
    #[cfg(feature = "lexers-mojo")]
    ("mojo", &MOJO_DATA),
    #[cfg(feature = "lexers-actionscript")]
    ("mxml", &MXML_DATA),
    #[cfg(feature = "lexers-sql")]
    ("mysql", &MYSQL_DATA),
    #[cfg(feature = "lexers-asm")]
    ("nasm", &NASM_DATA),
    #[cfg(feature = "lexers-templates")]
    ("ng2", &NG2_DATA),
    #[cfg(feature = "lexers-configs")]
    ("nginx", &NGINX_DATA),
    #[cfg(feature = "lexers-nimrod")]
    ("nimrod", &NIMROD_DATA),
    #[cfg(feature = "lexers-nix")]
    ("nixos", &NIXOS_DATA),
    #[cfg(feature = "lexers-installers")]
    ("nsis", &NSIS_DATA),
    #[cfg(feature = "lexers-asm")]
    ("objdump", &OBJDUMP_DATA),
    #[cfg(feature = "lexers-asm")]
    ("objdump-nasm", &OBJDUMP_NASM_DATA),
    #[cfg(feature = "lexers-ml")]
    ("ocaml", &OCAML_DATA),
    #[cfg(feature = "lexers-matlab")]
    ("octave", &OCTAVE_DATA),
    #[cfg(feature = "lexers-business")]
    ("openedge", &OPENEDGE_DATA),
    #[cfg(feature = "lexers-openscad")]
    ("openscad", &OPENSCAD_DATA),
    #[cfg(feature = "lexers-markup")]
    ("org", &ORG_DATA),
    #[cfg(feature = "lexers-configs")]
    ("pacmanconf", &PACMANCONF_DATA),
    #[cfg(feature = "lexers-grammar_notation")]
    ("peg", &PEG_DATA),
    #[cfg(feature = "lexers-perl")]
    ("perl", &PERL_DATA),
    #[cfg(feature = "php")]
    ("php", &PHP_DATA),
    #[cfg(feature = "lexers-configs")]
    ("pkgconfig", &PKGCONFIG_DATA),
    #[cfg(feature = "lexers-graphics")]
    ("postscript", &POSTSCRIPT_DATA),
    #[cfg(feature = "pot")]
    ("pot", &POT_DATA),
    #[cfg(feature = "lexers-shell")]
    ("powershell", &POWERSHELL_DATA),
    #[cfg(feature = "lexers-procfile")]
    ("procfile", &PROCFILE_DATA),
    #[cfg(feature = "lexers-prolog")]
    ("prolog", &PROLOG_DATA),
    #[cfg(feature = "lexers-promql")]
    ("promql", &PROMQL_DATA),
    #[cfg(feature = "lexers-configs")]
    ("properties", &PROPERTIES_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("protobuf", &PROTOBUF_DATA),
    #[cfg(feature = "lexers-prql")]
    ("prql", &PRQL_DATA),
    #[cfg(feature = "lexers-ptx")]
    ("ptx", &PTX_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("puppet", &PUPPET_DATA),
    #[cfg(feature = "lexers-purescript")]
    ("purescript", &PURESCRIPT_DATA),
    #[cfg(feature = "lexers-python")]
    ("py2tb", &PY2TB_DATA),
    #[cfg(feature = "pycon")]
    ("pycon-base", &PYCON_BASE_DATA),
    #[cfg(feature = "pytb")]
    ("pytb", &PYTB_DATA),
    #[cfg(feature = "python")]
    ("python", &PYTHON_DATA),
    #[cfg(feature = "lexers-python")]
    ("python2", &PYTHON2_DATA),
    #[cfg(feature = "lexers-q")]
    ("q", &Q_DATA),
    #[cfg(feature = "lexers-basic")]
    ("qbasic", &QBASIC_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("racket", &RACKET_DATA),
    #[cfg(feature = "lexers-r")]
    ("rd", &RD_DATA),
    #[cfg(feature = "lexers-ml")]
    ("reasonml", &REASONML_DATA),
    #[cfg(feature = "lexers-configs")]
    ("registry", &REGISTRY_DATA),
    #[cfg(feature = "lexers-rego")]
    ("rego", &REGO_DATA),
    #[cfg(feature = "restructuredtext")]
    ("restructuredtext", &RESTRUCTUREDTEXT_DATA),
    #[cfg(feature = "ruby")]
    ("ruby", &RUBY_DATA),
    #[cfg(feature = "rust")]
    ("rust", &RUST_DATA),
    #[cfg(feature = "lexers-sas")]
    ("sas", &SAS_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("scala", &SCALA_DATA),
    #[cfg(feature = "lexers-matlab")]
    ("scilab", &SCILAB_DATA),
    #[cfg(feature = "lexers-css")]
    ("scss", &SCSS_DATA),
    #[cfg(feature = "lexers-textedit")]
    ("sed", &SED_DATA),
    #[cfg(feature = "lexers-sieve")]
    ("sieve", &SIEVE_DATA),
    #[cfg(feature = "lexers-dalvik")]
    ("smali", &SMALI_DATA),
    #[cfg(feature = "lexers-smalltalk")]
    ("smalltalk", &SMALLTALK_DATA),
    #[cfg(feature = "lexers-smithy")]
    ("smithy", &SMITHY_DATA),
    #[cfg(feature = "lexers-solidity")]
    ("solidity", &SOLIDITY_DATA),
    #[cfg(feature = "lexers-rdf")]
    ("sparql", &SPARQL_DATA),
    #[cfg(feature = "lexers-installers")]
    ("spec", &SPEC_DATA),
    #[cfg(feature = "lexers-r")]
    ("splus", &SPLUS_DATA),
    #[cfg(feature = "sql")]
    ("sql", &SQL_DATA),
    #[cfg(feature = "lexers-configs")]
    ("squidconf", &SQUIDCONF_DATA),
    #[cfg(feature = "lexers-srcinfo")]
    ("srcinfo", &SRCINFO_DATA),
    #[cfg(feature = "lexers-modeling")]
    ("stan", &STAN_DATA),
    #[cfg(feature = "lexers-stata")]
    ("stata", &STATA_DATA),
    #[cfg(feature = "lexers-supercollider")]
    ("supercollider", &SUPERCOLLIDER_DATA),
    #[cfg(feature = "swift")]
    ("swift", &SWIFT_DATA),
    #[cfg(feature = "lexers-configs")]
    ("systemd", &SYSTEMD_DATA),
    #[cfg(feature = "lexers-hdl")]
    ("systemverilog", &SYSTEMVERILOG_DATA),
    #[cfg(feature = "lexers-tablegen")]
    ("tablegen", &TABLEGEN_DATA),
    #[cfg(feature = "lexers-testing")]
    ("tap", &TAP_DATA),
    #[cfg(feature = "lexers-asm")]
    ("tasm", &TASM_DATA),
    #[cfg(feature = "lexers-tcl")]
    ("tcl", &TCL_DATA),
    #[cfg(feature = "lexers-shell")]
    ("tcsh", &TCSH_DATA),
    #[cfg(feature = "tex")]
    ("tex", &TEX_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("thrift", &THRIFT_DATA),
    #[cfg(feature = "lexers-textfmts")]
    ("todotxt", &TODOTXT_DATA),
    #[cfg(feature = "toml")]
    ("toml", &TOML_DATA),
    #[cfg(feature = "lexers-markup")]
    ("trac-wiki", &TRAC_WIKI_DATA),
    #[cfg(feature = "lexers-sql")]
    ("tsql", &TSQL_DATA),
    #[cfg(feature = "lexers-jsx")]
    ("tsx", &TSX_DATA),
    #[cfg(feature = "lexers-templates")]
    ("twig", &TWIG_DATA),
    #[cfg(feature = "typescript")]
    ("typescript", &TYPESCRIPT_DATA),
    #[cfg(feature = "lexers-configs")]
    ("unixconfig", &UNIXCONFIG_DATA),
    #[cfg(feature = "lexers-html")]
    ("urlencoded", &URLENCODED_DATA),
    #[cfg(feature = "lexers-usd")]
    ("usd", &USD_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("vala", &VALA_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("vb.net", &VB_NET_DATA),
    #[cfg(feature = "lexers-basic")]
    ("vbscript", &VBSCRIPT_DATA),
    #[cfg(feature = "lexers-templates")]
    ("velocity", &VELOCITY_DATA),
    #[cfg(feature = "lexers-hdl")]
    ("verilog", &VERILOG_DATA),
    #[cfg(feature = "lexers-hdl")]
    ("vhdl", &VHDL_DATA),
    #[cfg(feature = "lexers-html")]
    ("vue", &VUE_DATA),
    #[cfg(feature = "lexers-vyper")]
    ("vyper", &VYPER_DATA),
    #[cfg(feature = "lexers-webassembly")]
    ("wast", &WAST_DATA),
    #[cfg(feature = "lexers-diff")]
    ("wdiff", &WDIFF_DATA),
    #[cfg(feature = "lexers-webidl")]
    ("webidl", &WEBIDL_DATA),
    #[cfg(feature = "lexers-wgsl")]
    ("wgsl", &WGSL_DATA),
    #[cfg(feature = "xml")]
    ("xml", &XML_DATA),
    #[cfg(feature = "lexers-xorg")]
    ("xorg.conf", &XORG_CONF_DATA),
    #[cfg(feature = "yaml")]
    ("yaml", &YAML_DATA),
    #[cfg(feature = "lexers-yang")]
    ("yang", &YANG_DATA),
    #[cfg(feature = "lexers-yara")]
    ("yara", &YARA_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("zeek", &ZEEK_DATA),
    #[cfg(feature = "zig")]
    ("zig", &ZIG_DATA),
    #[cfg(feature = "lexers-dns")]
    ("zone", &ZONE_DATA),
];

/// The lexer of an alias (in lowercase).
pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {
    match alias {
        "text" => Some(&TEXT),
        #[cfg(feature = "lexers-business")]
        "abap" => Some(&ABAP),
        #[cfg(feature = "lexers-grammar_notation")]
        "abnf" => Some(&ABNF),
        #[cfg(feature = "lexers-actionscript")]
        "actionscript" | "as" => Some(&ACTIONSCRIPT),
        #[cfg(feature = "lexers-actionscript")]
        "actionscript3" | "as3" => Some(&ACTIONSCRIPT3),
        #[cfg(feature = "lexers-ada")]
        "ada" | "ada95" | "ada2005" => Some(&ADA),
        #[cfg(feature = "lexers-haskell")]
        "agda" => Some(&AGDA),
        #[cfg(feature = "lexers-parsers")]
        "antlr" => Some(&ANTLR),
        #[cfg(feature = "lexers-parsers")]
        "antlr-cpp" => Some(&ANTLR_CPP),
        #[cfg(feature = "lexers-parsers")]
        "antlr-csharp" | "antlr-c#" => Some(&ANTLR_CSHARP),
        #[cfg(feature = "lexers-parsers")]
        "antlr-java" => Some(&ANTLR_JAVA),
        #[cfg(feature = "lexers-parsers")]
        "antlr-python" => Some(&ANTLR_PYTHON),
        #[cfg(feature = "lexers-configs")]
        "apacheconf" | "aconf" | "apache" => Some(&APACHECONF),
        #[cfg(feature = "lexers-scripting")]
        "applescript" => Some(&APPLESCRIPT),
        #[cfg(feature = "lexers-asc")]
        "asc" | "pem" => Some(&ASC),
        #[cfg(feature = "lexers-asn1")]
        "asn1" => Some(&ASN1),
        #[cfg(feature = "lexers-automation")]
        "autohotkey" | "ahk" => Some(&AUTOHOTKEY),
        #[cfg(feature = "lexers-automation")]
        "autoit" => Some(&AUTOIT),
        #[cfg(feature = "lexers-textedit")]
        "awk" | "gawk" | "mawk" | "nawk" => Some(&AWK),
        #[cfg(feature = "basemake")]
        "basemake" => Some(&BASEMAKE),
        #[cfg(feature = "bash")]
        "bash" | "sh" | "ksh" | "zsh" | "shell" | "openrc" => Some(&BASH),
        #[cfg(feature = "lexers-shell")]
        "batch" | "bat" | "dosbatch" | "winbatch" => Some(&BATCH),
        #[cfg(feature = "lexers-markup")]
        "bbcode" => Some(&BBCODE),
        #[cfg(feature = "lexers-bitbake")]
        "bitbake" => Some(&BITBAKE),
        #[cfg(feature = "lexers-grammar_notation")]
        "bnf" => Some(&BNF),
        #[cfg(feature = "c")]
        "c" => Some(&C),
        #[cfg(feature = "lexers-asm")]
        "c-objdump" => Some(&C_OBJDUMP),
        #[cfg(feature = "lexers-configs")]
        "caddyfile" | "caddy" => Some(&CADDYFILE),
        #[cfg(feature = "lexers-capnproto")]
        "capnp" => Some(&CAPNP),
        #[cfg(feature = "lexers-configs")]
        "cfengine3" | "cf3" => Some(&CFENGINE3),
        #[cfg(feature = "lexers-chapel")]
        "chapel" | "chpl" => Some(&CHAPEL),
        #[cfg(feature = "lexers-jvm")]
        "clojure" | "clj" => Some(&CLOJURE),
        #[cfg(feature = "lexers-jvm")]
        "clojurescript" | "cljs" => Some(&CLOJURESCRIPT),
        #[cfg(feature = "cmake")]
        "cmake" => Some(&CMAKE),
        #[cfg(feature = "lexers-business")]
        "cobol" => Some(&COBOL),
        #[cfg(feature = "lexers-business")]
        "cobolfree" => Some(&COBOLFREE),
        #[cfg(feature = "lexers-codeql")]
        "codeql" | "ql" => Some(&CODEQL),
        #[cfg(feature = "lexers-javascript")]
        "coffeescript" | "coffee-script" | "coffee" => Some(&COFFEESCRIPT),
        #[cfg(feature = "console")]
        "console" | "shell-session" => Some(&CONSOLE),
        #[cfg(feature = "lexers-theorem")]
        "coq" | "rocq" | "rocq-prover" => Some(&COQ),
        #[cfg(feature = "cpp")]
        "cpp" | "c++" => Some(&CPP),
        #[cfg(feature = "lexers-asm")]
        "cpp-objdump" | "c++-objdumb" | "cxx-objdump" => Some(&CPP_OBJDUMP),
        #[cfg(feature = "csharp")]
        "csharp" | "c#" | "cs" => Some(&CSHARP),
        #[cfg(feature = "css")]
        "css" => Some(&CSS),
        #[cfg(feature = "css+django")]
        "css+django" | "css+jinja" => Some(&CSS_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "css+mako" => Some(&CSS_MAKO),
        #[cfg(feature = "lexers-templates")]
        "css+php" => Some(&CSS_PHP),
        #[cfg(feature = "lexers-graph")]
        "cypher" => Some(&CYPHER),
        #[cfg(feature = "lexers-python")]
        "cython" | "pyx" | "pyrex" => Some(&CYTHON),
        #[cfg(feature = "lexers-d")]
        "d" => Some(&D),
        #[cfg(feature = "lexers-javascript")]
        "dart" => Some(&DART),
        #[cfg(feature = "lexers-dax")]
        "dax" => Some(&DAX),
        #[cfg(feature = "lexers-installers")]
        "debcontrol" | "control" => Some(&DEBCONTROL),
        #[cfg(feature = "lexers-installers")]
        "debian.sources" => Some(&DEBIAN_SOURCES),
        #[cfg(feature = "lexers-installers")]
        "debsources" | "sourceslist" | "sources.list" => Some(&DEBSOURCES),
        #[cfg(feature = "lexers-configs")]
        "desktop" => Some(&DESKTOP),
        #[cfg(feature = "lexers-devicetree")]
        "devicetree" | "dts" => Some(&DEVICETREE),
        #[cfg(feature = "diff")]
        "diff" | "udiff" => Some(&DIFF),
        #[cfg(feature = "django")]
        "django" | "jinja" => Some(&DJANGO),
        #[cfg(feature = "docker")]
        "docker" | "dockerfile" => Some(&DOCKER),
        #[cfg(feature = "lexers-html")]
        "dtd" => Some(&DTD),
        #[cfg(feature = "lexers-parsers")]
        "ebnf" => Some(&EBNF),
        #[cfg(feature = "lexers-eiffel")]
        "eiffel" => Some(&EIFFEL),
        #[cfg(feature = "lexers-elm")]
        "elm" => Some(&ELM),
        #[cfg(feature = "lexers-erlang")]
        "erlang" => Some(&ERLANG),
        #[cfg(feature = "lexers-factor")]
        "factor" => Some(&FACTOR),
        #[cfg(feature = "lexers-lisp")]
        "fennel" | "fnl" => Some(&FENNEL),
        #[cfg(feature = "lexers-shell")]
        "fish" | "fishshell" => Some(&FISH),
        #[cfg(feature = "lexers-forth")]
        "forth" => Some(&FORTH),
        #[cfg(feature = "lexers-fortran")]
        "fortran" | "f90" => Some(&FORTRAN),
        #[cfg(feature = "lexers-foxpro")]
        "foxpro" | "vfp" | "clipper" | "xbase" => Some(&FOXPRO),
        #[cfg(feature = "lexers-dotnet")]
        "fsharp" | "f#" => Some(&FSHARP),
        #[cfg(feature = "lexers-asm")]
        "gas" | "asm" => Some(&GAS),
        #[cfg(feature = "lexers-gcodelexer")]
        "gcode" => Some(&GCODE),
        #[cfg(feature = "lexers-gdscript")]
        "gdscript" | "gd" => Some(&GDSCRIPT),
        #[cfg(feature = "lexers-testing")]
        "gherkin" | "cucumber" => Some(&GHERKIN),
        #[cfg(feature = "lexers-gleam")]
        "gleam" => Some(&GLEAM),
        #[cfg(feature = "lexers-graphics")]
        "glsl" => Some(&GLSL),
        #[cfg(feature = "lexers-graphics")]
        "gnuplot" => Some(&GNUPLOT),
        #[cfg(feature = "go")]
        "go" | "golang" => Some(&GO),
        #[cfg(feature = "lexers-sql")]
        "googlesql" | "zetasql" => Some(&GOOGLESQL),
        #[cfg(feature = "lexers-graphql")]
        "graphql" => Some(&GRAPHQL),
        #[cfg(feature = "lexers-graphviz")]
        "graphviz" | "dot" => Some(&GRAPHVIZ),
        #[cfg(feature = "lexers-markup")]
        "groff" | "nroff" | "man" => Some(&GROFF),
        #[cfg(feature = "groovy")]
        "groovy" => Some(&GROOVY),
        #[cfg(feature = "handlebars")]
        "handlebars" => Some(&HANDLEBARS),
        #[cfg(feature = "lexers-haskell")]
        "haskell" | "hs" => Some(&HASKELL),
        #[cfg(feature = "lexers-hexdump")]
        "hexdump" => Some(&HEXDUMP),
        #[cfg(feature = "lexers-graphics")]
        "hlsl" => Some(&HLSL),
        #[cfg(feature = "html")]
        "html" => Some(&HTML),
        #[cfg(feature = "html+django")]
        "html+django" | "html+jinja" | "htmldjango" => Some(&HTML_DJANGO),
        #[cfg(feature = "html+handlebars")]
        "html+handlebars" => Some(&HTML_HANDLEBARS),
        #[cfg(feature = "lexers-templates")]
        "html+mako" => Some(&HTML_MAKO),
        #[cfg(feature = "lexers-templates")]
        "html+ng2" => Some(&HTML_NG2),
        #[cfg(feature = "lexers-templates")]
        "html+php" => Some(&HTML_PHP),
        #[cfg(feature = "lexers-templates")]
        "html+twig" => Some(&HTML_TWIG),
        #[cfg(feature = "lexers-templates")]
        "html+velocity" => Some(&HTML_VELOCITY),
        #[cfg(feature = "lexers-lisp")]
        "hylang" | "hy" => Some(&HYLANG),
        #[cfg(feature = "lexers-haskell")]
        "idris" | "idr" => Some(&IDRIS),
        #[cfg(feature = "ini")]
        "ini" | "cfg" | "dosini" => Some(&INI),
        #[cfg(feature = "lexers-textfmts")]
        "irc" => Some(&IRC),
        #[cfg(feature = "lexers-theorem")]
        "isabelle" => Some(&ISABELLE),
        #[cfg(feature = "lexers-lisp")]
        "janet" => Some(&JANET),
        #[cfg(feature = "java")]
        "java" => Some(&JAVA),
        #[cfg(feature = "javascript")]
        "javascript" | "js" => Some(&JAVASCRIPT),
        #[cfg(feature = "javascript+django")]
        "javascript+django" | "js+django" | "javascript+jinja" | "js+jinja" => Some(&JAVASCRIPT_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "javascript+mako" | "js+mako" => Some(&JAVASCRIPT_MAKO),
        #[cfg(feature = "lexers-templates")]
        "javascript+php" | "js+php" => Some(&JAVASCRIPT_PHP),
        #[cfg(feature = "lexers-jmespath")]
        "jmespath" | "jp" => Some(&JMESPATH),
        #[cfg(feature = "json")]
        "json" | "json-object" => Some(&JSON),
        #[cfg(feature = "lexers-json5")]
        "json5" => Some(&JSON5),
        #[cfg(feature = "lexers-jsonnet")]
        "jsonnet" => Some(&JSONNET),
        #[cfg(feature = "jsx")]
        "jsx" | "react" => Some(&JSX),
        #[cfg(feature = "lexers-julia")]
        "julia" | "jl" => Some(&JULIA),
        #[cfg(feature = "lexers-q")]
        "k" => Some(&K),
        #[cfg(feature = "lexers-configs")]
        "kconfig" | "menuconfig" | "linux-config" | "kernel-config" => Some(&KCONFIG),
        #[cfg(feature = "lexers-textfmts")]
        "kmsg" | "dmesg" => Some(&KMSG),
        #[cfg(feature = "kotlin")]
        "kotlin" => Some(&KOTLIN),
        #[cfg(feature = "lexers-kusto")]
        "kql" | "kusto" => Some(&KQL),
        #[cfg(feature = "lexers-ldap")]
        "ldif" => Some(&LDIF),
        #[cfg(feature = "lexers-lean")]
        "lean" | "lean3" => Some(&LEAN),
        #[cfg(feature = "lexers-lean")]
        "lean4" => Some(&LEAN4),
        #[cfg(feature = "lexers-css")]
        "less" => Some(&LESS),
        #[cfg(feature = "lexers-configs")]
        "lighttpd" | "lighty" => Some(&LIGHTTPD),
        #[cfg(feature = "lexers-templates")]
        "liquid" => Some(&LIQUID),
        #[cfg(feature = "lexers-javascript")]
        "livescript" | "live-script" => Some(&LIVESCRIPT),
        #[cfg(feature = "lexers-asm")]
        "llvm" => Some(&LLVM),
        #[cfg(feature = "lua")]
        "lua" => Some(&LUA),
        #[cfg(feature = "make")]
        "make" | "makefile" | "mf" | "bsdmake" => Some(&MAKE),
        #[cfg(feature = "lexers-templates")]
        "mako" => Some(&MAKO),
        #[cfg(feature = "markdown")]
        "markdown" | "md" => Some(&MARKDOWN),
        #[cfg(feature = "lexers-algebra")]
        "mathematica" | "mma" | "nb" | "wl" | "wolfram" => Some(&MATHEMATICA),
        #[cfg(feature = "lexers-maxima")]
        "maxima" | "macsyma" => Some(&MAXIMA),
        #[cfg(feature = "lexers-minecraft")]
        "mcfunction" | "mcf" => Some(&MCFUNCTION),
        #[cfg(feature = "lexers-meson")]
        "meson" | "meson.build" => Some(&MESON),
        #[cfg(feature = "lexers-mips")]
        "mips" => Some(&MIPS),
        #[cfg(feature = "lexers-modeling")]
        "modelica" => Some(&MODELICA),
        #[cfg(feature = "lexers-mojo")]
        "mojo" | "🔥" => Some(&MOJO),
        #[cfg(feature = "lexers-actionscript")]
        "mxml" => Some(&MXML),
        #[cfg(feature = "lexers-sql")]
        "mysql" => Some(&MYSQL),
        #[cfg(feature = "lexers-asm")]
        "nasm" => Some(&NASM),
        #[cfg(feature = "lexers-templates")]
        "ng2" => Some(&NG2),
        #[cfg(feature = "lexers-configs")]
        "nginx" => Some(&NGINX),
        #[cfg(feature = "lexers-nimrod")]
        "nimrod" | "nim" => Some(&NIMROD),
        #[cfg(feature = "lexers-nix")]
        "nixos" | "nix" => Some(&NIXOS),
        #[cfg(feature = "lexers-installers")]
        "nsis" | "nsi" | "nsh" => Some(&NSIS),
        #[cfg(feature = "lexers-asm")]
        "objdump" => Some(&OBJDUMP),
        #[cfg(feature = "lexers-asm")]
        "objdump-nasm" => Some(&OBJDUMP_NASM),
        #[cfg(feature = "lexers-ml")]
        "ocaml" => Some(&OCAML),
        #[cfg(feature = "lexers-matlab")]
        "octave" => Some(&OCTAVE),
        #[cfg(feature = "lexers-business")]
        "openedge" | "abl" | "progress" => Some(&OPENEDGE),
        #[cfg(feature = "lexers-openscad")]
        "openscad" => Some(&OPENSCAD),
        #[cfg(feature = "lexers-markup")]
        "org" | "orgmode" | "org-mode" => Some(&ORG),
        #[cfg(feature = "lexers-configs")]
        "pacmanconf" => Some(&PACMANCONF),
        #[cfg(feature = "lexers-grammar_notation")]
        "peg" => Some(&PEG),
        #[cfg(feature = "lexers-perl")]
        "perl" | "pl" => Some(&PERL),
        #[cfg(feature = "php")]
        "php" | "php3" | "php4" | "php5" => Some(&PHP),
        #[cfg(feature = "lexers-configs")]
        "pkgconfig" => Some(&PKGCONFIG),
        #[cfg(feature = "lexers-graphics")]
        "postscript" | "postscr" => Some(&POSTSCRIPT),
        #[cfg(feature = "pot")]
        "pot" | "po" => Some(&POT),
        #[cfg(feature = "lexers-shell")]
        "powershell" | "pwsh" | "posh" | "ps1" | "psm1" => Some(&POWERSHELL),
        #[cfg(feature = "lexers-procfile")]
        "procfile" => Some(&PROCFILE),
        #[cfg(feature = "lexers-prolog")]
        "prolog" => Some(&PROLOG),
        #[cfg(feature = "lexers-promql")]
        "promql" => Some(&PROMQL),
        #[cfg(feature = "lexers-configs")]
        "properties" | "jproperties" => Some(&PROPERTIES),
        #[cfg(feature = "lexers-dsls")]
        "protobuf" | "proto" => Some(&PROTOBUF),
        #[cfg(feature = "lexers-prql")]
        "prql" => Some(&PRQL),
        #[cfg(feature = "lexers-ptx")]
        "ptx" => Some(&PTX),
        #[cfg(feature = "lexers-dsls")]
        "puppet" => Some(&PUPPET),
        #[cfg(feature = "lexers-purescript")]
        "purescript" | "purs" => Some(&PURESCRIPT),
        #[cfg(feature = "lexers-python")]
        "py2tb" => Some(&PY2TB),
        #[cfg(feature = "pycon")]
        "pycon" | "python-console" => Some(&PYCON),
        #[cfg(feature = "pytb")]
        "pytb" | "py3tb" => Some(&PYTB),
        #[cfg(feature = "python")]
        "python" | "py" | "sage" | "python3" | "py3" | "bazel" | "starlark" | "pyi" => Some(&PYTHON),
        #[cfg(feature = "lexers-python")]
        "python2" | "py2" => Some(&PYTHON2),
        #[cfg(feature = "lexers-q")]
        "q" => Some(&Q),
        #[cfg(feature = "lexers-basic")]
        "qbasic" | "basic" => Some(&QBASIC),
        #[cfg(feature = "lexers-lisp")]
        "racket" | "rkt" => Some(&RACKET),
        #[cfg(feature = "lexers-r")]
        "rd" => Some(&RD),
        #[cfg(feature = "lexers-ml")]
        "reasonml" | "reason" => Some(&REASONML),
        #[cfg(feature = "lexers-configs")]
        "registry" => Some(&REGISTRY),
        #[cfg(feature = "lexers-rego")]
        "rego" => Some(&REGO),
        #[cfg(feature = "restructuredtext")]
        "restructuredtext" | "rst" | "rest" => Some(&RESTRUCTUREDTEXT),
        #[cfg(feature = "ruby")]
        "ruby" | "rb" | "duby" => Some(&RUBY),
        #[cfg(feature = "rust")]
        "rust" | "rs" => Some(&RUST),
        #[cfg(feature = "lexers-sas")]
        "sas" => Some(&SAS),
        #[cfg(feature = "lexers-jvm")]
        "scala" => Some(&SCALA),
        #[cfg(feature = "lexers-matlab")]
        "scilab" => Some(&SCILAB),
        #[cfg(feature = "lexers-css")]
        "scss" => Some(&SCSS),
        #[cfg(feature = "lexers-textedit")]
        "sed" | "gsed" | "ssed" => Some(&SED),
        #[cfg(feature = "lexers-sieve")]
        "sieve" => Some(&SIEVE),
        #[cfg(feature = "lexers-dalvik")]
        "smali" => Some(&SMALI),
        #[cfg(feature = "lexers-smalltalk")]
        "smalltalk" | "squeak" | "st" => Some(&SMALLTALK),
        #[cfg(feature = "lexers-smithy")]
        "smithy" => Some(&SMITHY),
        #[cfg(feature = "lexers-solidity")]
        "solidity" => Some(&SOLIDITY),
        #[cfg(feature = "lexers-rdf")]
        "sparql" => Some(&SPARQL),
        #[cfg(feature = "lexers-installers")]
        "spec" => Some(&SPEC),
        #[cfg(feature = "lexers-r")]
        "splus" | "s" | "r" => Some(&SPLUS),
        #[cfg(feature = "sql")]
        "sql" => Some(&SQL),
        #[cfg(feature = "sql+jinja")]
        "sql+jinja" => Some(&SQL_JINJA),
        #[cfg(feature = "lexers-configs")]
        "squidconf" | "squid.conf" | "squid" => Some(&SQUIDCONF),
        #[cfg(feature = "lexers-srcinfo")]
        "srcinfo" => Some(&SRCINFO),
        #[cfg(feature = "lexers-modeling")]
        "stan" => Some(&STAN),
        #[cfg(feature = "lexers-stata")]
        "stata" | "do" => Some(&STATA),
        #[cfg(feature = "lexers-supercollider")]
        "supercollider" | "sc" => Some(&SUPERCOLLIDER),
        #[cfg(feature = "swift")]
        "swift" => Some(&SWIFT),
        #[cfg(feature = "lexers-configs")]
        "systemd" => Some(&SYSTEMD),
        #[cfg(feature = "lexers-hdl")]
        "systemverilog" | "sv" => Some(&SYSTEMVERILOG),
        #[cfg(feature = "lexers-tablegen")]
        "tablegen" | "td" => Some(&TABLEGEN),
        #[cfg(feature = "lexers-testing")]
        "tap" => Some(&TAP),
        #[cfg(feature = "lexers-asm")]
        "tasm" => Some(&TASM),
        #[cfg(feature = "lexers-tcl")]
        "tcl" => Some(&TCL),
        #[cfg(feature = "lexers-shell")]
        "tcsh" | "csh" => Some(&TCSH),
        #[cfg(feature = "tex")]
        "tex" | "latex" => Some(&TEX),
        #[cfg(feature = "lexers-dsls")]
        "thrift" => Some(&THRIFT),
        #[cfg(feature = "lexers-textfmts")]
        "todotxt" => Some(&TODOTXT),
        #[cfg(feature = "toml")]
        "toml" => Some(&TOML),
        #[cfg(feature = "lexers-markup")]
        "trac-wiki" | "moin" => Some(&TRAC_WIKI),
        #[cfg(feature = "lexers-sql")]
        "tsql" | "t-sql" => Some(&TSQL),
        #[cfg(feature = "lexers-jsx")]
        "tsx" => Some(&TSX),
        #[cfg(feature = "lexers-templates")]
        "twig" => Some(&TWIG),
        #[cfg(feature = "typescript")]
        "typescript" | "ts" => Some(&TYPESCRIPT),
        #[cfg(feature = "lexers-configs")]
        "unixconfig" | "linuxconfig" => Some(&UNIXCONFIG),
        #[cfg(feature = "lexers-html")]
        "urlencoded" => Some(&URLENCODED),
        #[cfg(feature = "lexers-usd")]
        "usd" | "usda" => Some(&USD),
        #[cfg(feature = "lexers-c_like")]
        "vala" | "vapi" => Some(&VALA),
        #[cfg(feature = "lexers-dotnet")]
        "vb.net" | "vbnet" | "lobas" | "oobas" | "sobas" | "visual-basic" | "visualbasic" => Some(&VB_NET),
        #[cfg(feature = "lexers-basic")]
        "vbscript" => Some(&VBSCRIPT),
        #[cfg(feature = "lexers-templates")]
        "velocity" => Some(&VELOCITY),
        #[cfg(feature = "lexers-hdl")]
        "verilog" | "v" => Some(&VERILOG),
        #[cfg(feature = "lexers-hdl")]
        "vhdl" => Some(&VHDL),
        #[cfg(feature = "lexers-html")]
        "vue" => Some(&VUE),
        #[cfg(feature = "lexers-vyper")]
        "vyper" => Some(&VYPER),
        #[cfg(feature = "lexers-webassembly")]
        "wast" | "wat" => Some(&WAST),
        #[cfg(feature = "lexers-diff")]
        "wdiff" => Some(&WDIFF),
        #[cfg(feature = "lexers-webidl")]
        "webidl" => Some(&WEBIDL),
        #[cfg(feature = "lexers-wgsl")]
        "wgsl" => Some(&WGSL),
        #[cfg(feature = "xml")]
        "xml" => Some(&XML),
        #[cfg(feature = "xml+django")]
        "xml+django" | "xml+jinja" => Some(&XML_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "xml+php" => Some(&XML_PHP),
        #[cfg(feature = "lexers-xorg")]
        "xorg.conf" => Some(&XORG_CONF),
        #[cfg(feature = "yaml")]
        "yaml" | "yml" => Some(&YAML),
        #[cfg(feature = "yaml+jinja")]
        "yaml+jinja" | "salt" | "sls" => Some(&YAML_JINJA),
        #[cfg(feature = "lexers-yang")]
        "yang" => Some(&YANG),
        #[cfg(feature = "lexers-yara")]
        "yara" | "yar" => Some(&YARA),
        #[cfg(feature = "lexers-dsls")]
        "zeek" | "bro" => Some(&ZEEK),
        #[cfg(feature = "zig")]
        "zig" => Some(&ZIG),
        #[cfg(feature = "lexers-dns")]
        "zone" => Some(&ZONE),
        _ => None,
    }
}

/// The lexer of a grammar (`grammars/NAME.toml`), also those that
/// other lexers use only.
pub(crate) fn by_grammar(name: &str) -> Option<&'static Info> {
    match name {
        #[cfg(feature = "lexers-business")]
        "abap" => Some(&ABAP),
        #[cfg(feature = "lexers-grammar_notation")]
        "abnf" => Some(&ABNF),
        #[cfg(feature = "lexers-actionscript")]
        "actionscript" => Some(&ACTIONSCRIPT),
        #[cfg(feature = "lexers-actionscript")]
        "actionscript3" => Some(&ACTIONSCRIPT3),
        #[cfg(feature = "lexers-ada")]
        "ada" => Some(&ADA),
        #[cfg(feature = "lexers-haskell")]
        "agda" => Some(&AGDA),
        #[cfg(feature = "lexers-parsers")]
        "antlr" => Some(&ANTLR),
        #[cfg(feature = "lexers-parsers")]
        "antlr-cpp" => Some(&ANTLR_CPP),
        #[cfg(feature = "lexers-parsers")]
        "antlr-csharp" => Some(&ANTLR_CSHARP),
        #[cfg(feature = "lexers-parsers")]
        "antlr-java" => Some(&ANTLR_JAVA),
        #[cfg(feature = "lexers-parsers")]
        "antlr-python" => Some(&ANTLR_PYTHON),
        #[cfg(feature = "lexers-configs")]
        "apacheconf" => Some(&APACHECONF),
        #[cfg(feature = "lexers-scripting")]
        "applescript" => Some(&APPLESCRIPT),
        #[cfg(feature = "lexers-asc")]
        "asc" => Some(&ASC),
        #[cfg(feature = "lexers-asn1")]
        "asn1" => Some(&ASN1),
        #[cfg(feature = "lexers-automation")]
        "autohotkey" => Some(&AUTOHOTKEY),
        #[cfg(feature = "lexers-automation")]
        "autoit" => Some(&AUTOIT),
        #[cfg(feature = "lexers-textedit")]
        "awk" => Some(&AWK),
        #[cfg(feature = "basemake")]
        "basemake" => Some(&BASEMAKE),
        #[cfg(feature = "bash")]
        "bash" => Some(&BASH),
        #[cfg(feature = "lexers-shell")]
        "batch" => Some(&BATCH),
        #[cfg(feature = "lexers-markup")]
        "bbcode" => Some(&BBCODE),
        #[cfg(feature = "lexers-bitbake")]
        "bitbake" => Some(&BITBAKE),
        #[cfg(feature = "lexers-grammar_notation")]
        "bnf" => Some(&BNF),
        #[cfg(feature = "c")]
        "c" => Some(&C),
        #[cfg(feature = "lexers-asm")]
        "c-objdump" => Some(&C_OBJDUMP),
        #[cfg(feature = "lexers-configs")]
        "caddyfile" => Some(&CADDYFILE),
        #[cfg(feature = "lexers-capnproto")]
        "capnp" => Some(&CAPNP),
        #[cfg(feature = "lexers-configs")]
        "cfengine3" => Some(&CFENGINE3),
        #[cfg(feature = "lexers-chapel")]
        "chapel" => Some(&CHAPEL),
        #[cfg(feature = "lexers-jvm")]
        "clojure" => Some(&CLOJURE),
        #[cfg(feature = "lexers-jvm")]
        "clojurescript" => Some(&CLOJURESCRIPT),
        #[cfg(feature = "cmake")]
        "cmake" => Some(&CMAKE),
        #[cfg(feature = "lexers-business")]
        "cobol" => Some(&COBOL),
        #[cfg(feature = "lexers-business")]
        "cobolfree" => Some(&COBOLFREE),
        #[cfg(feature = "lexers-codeql")]
        "codeql" => Some(&CODEQL),
        #[cfg(feature = "lexers-javascript")]
        "coffeescript" => Some(&COFFEESCRIPT),
        #[cfg(feature = "console")]
        "console" => Some(&CONSOLE),
        #[cfg(feature = "lexers-theorem")]
        "coq" => Some(&COQ),
        #[cfg(feature = "cpp")]
        "cpp" => Some(&CPP),
        #[cfg(feature = "lexers-asm")]
        "cpp-objdump" => Some(&CPP_OBJDUMP),
        #[cfg(feature = "csharp")]
        "csharp" => Some(&CSHARP),
        #[cfg(feature = "css")]
        "css" => Some(&CSS),
        #[cfg(feature = "css+django")]
        "css+django" => Some(&CSS_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "css+mako" => Some(&CSS_MAKO),
        #[cfg(feature = "lexers-templates")]
        "css+php" => Some(&CSS_PHP),
        #[cfg(feature = "lexers-graph")]
        "cypher" => Some(&CYPHER),
        #[cfg(feature = "lexers-python")]
        "cython" => Some(&CYTHON),
        #[cfg(feature = "lexers-d")]
        "d" => Some(&D),
        #[cfg(feature = "lexers-javascript")]
        "dart" => Some(&DART),
        #[cfg(feature = "lexers-dax")]
        "dax" => Some(&DAX),
        #[cfg(feature = "lexers-installers")]
        "debcontrol" => Some(&DEBCONTROL),
        #[cfg(feature = "lexers-installers")]
        "debian.sources" => Some(&DEBIAN_SOURCES),
        #[cfg(feature = "lexers-installers")]
        "debsources" => Some(&DEBSOURCES),
        #[cfg(feature = "lexers-configs")]
        "desktop" => Some(&DESKTOP),
        #[cfg(feature = "lexers-devicetree")]
        "devicetree" => Some(&DEVICETREE),
        #[cfg(feature = "diff")]
        "diff" => Some(&DIFF),
        #[cfg(feature = "django")]
        "django" => Some(&DJANGO),
        #[cfg(feature = "docker")]
        "docker" => Some(&DOCKER),
        #[cfg(feature = "lexers-html")]
        "dtd" => Some(&DTD),
        #[cfg(feature = "lexers-parsers")]
        "ebnf" => Some(&EBNF),
        #[cfg(feature = "lexers-eiffel")]
        "eiffel" => Some(&EIFFEL),
        #[cfg(feature = "lexers-elm")]
        "elm" => Some(&ELM),
        #[cfg(feature = "lexers-erlang")]
        "erlang" => Some(&ERLANG),
        #[cfg(feature = "lexers-factor")]
        "factor" => Some(&FACTOR),
        #[cfg(feature = "lexers-lisp")]
        "fennel" => Some(&FENNEL),
        #[cfg(feature = "lexers-shell")]
        "fish" => Some(&FISH),
        #[cfg(feature = "lexers-forth")]
        "forth" => Some(&FORTH),
        #[cfg(feature = "lexers-fortran")]
        "fortran" => Some(&FORTRAN),
        #[cfg(feature = "lexers-foxpro")]
        "foxpro" => Some(&FOXPRO),
        #[cfg(feature = "lexers-dotnet")]
        "fsharp" => Some(&FSHARP),
        #[cfg(feature = "lexers-asm")]
        "gas" => Some(&GAS),
        #[cfg(feature = "lexers-gcodelexer")]
        "gcode" => Some(&GCODE),
        #[cfg(feature = "lexers-gdscript")]
        "gdscript" => Some(&GDSCRIPT),
        #[cfg(feature = "lexers-testing")]
        "gherkin" => Some(&GHERKIN),
        #[cfg(feature = "lexers-gleam")]
        "gleam" => Some(&GLEAM),
        #[cfg(feature = "lexers-graphics")]
        "glsl" => Some(&GLSL),
        #[cfg(feature = "lexers-graphics")]
        "gnuplot" => Some(&GNUPLOT),
        #[cfg(feature = "go")]
        "go" => Some(&GO),
        #[cfg(feature = "lexers-sql")]
        "googlesql" => Some(&GOOGLESQL),
        #[cfg(feature = "lexers-graphql")]
        "graphql" => Some(&GRAPHQL),
        #[cfg(feature = "lexers-graphviz")]
        "graphviz" => Some(&GRAPHVIZ),
        #[cfg(feature = "lexers-markup")]
        "groff" => Some(&GROFF),
        #[cfg(feature = "groovy")]
        "groovy" => Some(&GROOVY),
        #[cfg(feature = "handlebars")]
        "handlebars" => Some(&HANDLEBARS),
        #[cfg(feature = "lexers-haskell")]
        "haskell" => Some(&HASKELL),
        #[cfg(feature = "lexers-hexdump")]
        "hexdump" => Some(&HEXDUMP),
        #[cfg(feature = "lexers-graphics")]
        "hlsl" => Some(&HLSL),
        #[cfg(feature = "html")]
        "html" => Some(&HTML),
        #[cfg(feature = "html+django")]
        "html+django" => Some(&HTML_DJANGO),
        #[cfg(feature = "html+handlebars")]
        "html+handlebars" => Some(&HTML_HANDLEBARS),
        #[cfg(feature = "lexers-templates")]
        "html+mako" => Some(&HTML_MAKO),
        #[cfg(feature = "lexers-templates")]
        "html+ng2" => Some(&HTML_NG2),
        #[cfg(feature = "lexers-templates")]
        "html+php" => Some(&HTML_PHP),
        #[cfg(feature = "lexers-templates")]
        "html+twig" => Some(&HTML_TWIG),
        #[cfg(feature = "lexers-templates")]
        "html+velocity" => Some(&HTML_VELOCITY),
        #[cfg(feature = "lexers-lisp")]
        "hylang" => Some(&HYLANG),
        #[cfg(feature = "lexers-haskell")]
        "idris" => Some(&IDRIS),
        #[cfg(feature = "ini")]
        "ini" => Some(&INI),
        #[cfg(feature = "lexers-textfmts")]
        "irc" => Some(&IRC),
        #[cfg(feature = "lexers-theorem")]
        "isabelle" => Some(&ISABELLE),
        #[cfg(feature = "lexers-lisp")]
        "janet" => Some(&JANET),
        #[cfg(feature = "java")]
        "java" => Some(&JAVA),
        #[cfg(feature = "javascript")]
        "javascript" => Some(&JAVASCRIPT),
        #[cfg(feature = "javascript+django")]
        "javascript+django" => Some(&JAVASCRIPT_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "javascript+mako" => Some(&JAVASCRIPT_MAKO),
        #[cfg(feature = "lexers-templates")]
        "javascript+php" => Some(&JAVASCRIPT_PHP),
        #[cfg(feature = "lexers-jmespath")]
        "jmespath" => Some(&JMESPATH),
        #[cfg(feature = "json")]
        "json" => Some(&JSON),
        #[cfg(feature = "lexers-json5")]
        "json5" => Some(&JSON5),
        #[cfg(feature = "lexers-jsonnet")]
        "jsonnet" => Some(&JSONNET),
        #[cfg(feature = "jsx")]
        "jsx" => Some(&JSX),
        #[cfg(feature = "lexers-julia")]
        "julia" => Some(&JULIA),
        #[cfg(feature = "lexers-q")]
        "k" => Some(&K),
        #[cfg(feature = "lexers-configs")]
        "kconfig" => Some(&KCONFIG),
        #[cfg(feature = "lexers-textfmts")]
        "kmsg" => Some(&KMSG),
        #[cfg(feature = "kotlin")]
        "kotlin" => Some(&KOTLIN),
        #[cfg(feature = "lexers-kusto")]
        "kql" => Some(&KQL),
        #[cfg(feature = "lexers-ldap")]
        "ldif" => Some(&LDIF),
        #[cfg(feature = "lexers-lean")]
        "lean" => Some(&LEAN),
        #[cfg(feature = "lexers-lean")]
        "lean4" => Some(&LEAN4),
        #[cfg(feature = "lexers-css")]
        "less" => Some(&LESS),
        #[cfg(feature = "lexers-configs")]
        "lighttpd" => Some(&LIGHTTPD),
        #[cfg(feature = "lexers-templates")]
        "liquid" => Some(&LIQUID),
        #[cfg(feature = "lexers-javascript")]
        "livescript" => Some(&LIVESCRIPT),
        #[cfg(feature = "lexers-asm")]
        "llvm" => Some(&LLVM),
        #[cfg(feature = "lua")]
        "lua" => Some(&LUA),
        #[cfg(feature = "make")]
        "make" => Some(&MAKE),
        #[cfg(feature = "lexers-templates")]
        "mako" => Some(&MAKO),
        #[cfg(feature = "markdown")]
        "markdown" => Some(&MARKDOWN),
        #[cfg(feature = "lexers-algebra")]
        "mathematica" => Some(&MATHEMATICA),
        #[cfg(feature = "lexers-maxima")]
        "maxima" => Some(&MAXIMA),
        #[cfg(feature = "lexers-minecraft")]
        "mcfunction" => Some(&MCFUNCTION),
        #[cfg(feature = "lexers-meson")]
        "meson" => Some(&MESON),
        #[cfg(feature = "lexers-mips")]
        "mips" => Some(&MIPS),
        #[cfg(feature = "lexers-modeling")]
        "modelica" => Some(&MODELICA),
        #[cfg(feature = "lexers-mojo")]
        "mojo" => Some(&MOJO),
        #[cfg(feature = "lexers-actionscript")]
        "mxml" => Some(&MXML),
        #[cfg(feature = "lexers-sql")]
        "mysql" => Some(&MYSQL),
        #[cfg(feature = "lexers-asm")]
        "nasm" => Some(&NASM),
        #[cfg(feature = "lexers-templates")]
        "ng2" => Some(&NG2),
        #[cfg(feature = "lexers-configs")]
        "nginx" => Some(&NGINX),
        #[cfg(feature = "lexers-nimrod")]
        "nimrod" => Some(&NIMROD),
        #[cfg(feature = "lexers-nix")]
        "nixos" => Some(&NIXOS),
        #[cfg(feature = "lexers-installers")]
        "nsis" => Some(&NSIS),
        #[cfg(feature = "lexers-asm")]
        "objdump" => Some(&OBJDUMP),
        #[cfg(feature = "lexers-asm")]
        "objdump-nasm" => Some(&OBJDUMP_NASM),
        #[cfg(feature = "lexers-ml")]
        "ocaml" => Some(&OCAML),
        #[cfg(feature = "lexers-matlab")]
        "octave" => Some(&OCTAVE),
        #[cfg(feature = "lexers-business")]
        "openedge" => Some(&OPENEDGE),
        #[cfg(feature = "lexers-openscad")]
        "openscad" => Some(&OPENSCAD),
        #[cfg(feature = "lexers-markup")]
        "org" => Some(&ORG),
        #[cfg(feature = "lexers-configs")]
        "pacmanconf" => Some(&PACMANCONF),
        #[cfg(feature = "lexers-grammar_notation")]
        "peg" => Some(&PEG),
        #[cfg(feature = "lexers-perl")]
        "perl" => Some(&PERL),
        #[cfg(feature = "php")]
        "php" => Some(&PHP),
        #[cfg(feature = "lexers-configs")]
        "pkgconfig" => Some(&PKGCONFIG),
        #[cfg(feature = "lexers-graphics")]
        "postscript" => Some(&POSTSCRIPT),
        #[cfg(feature = "pot")]
        "pot" => Some(&POT),
        #[cfg(feature = "lexers-shell")]
        "powershell" => Some(&POWERSHELL),
        #[cfg(feature = "lexers-procfile")]
        "procfile" => Some(&PROCFILE),
        #[cfg(feature = "lexers-prolog")]
        "prolog" => Some(&PROLOG),
        #[cfg(feature = "lexers-promql")]
        "promql" => Some(&PROMQL),
        #[cfg(feature = "lexers-configs")]
        "properties" => Some(&PROPERTIES),
        #[cfg(feature = "lexers-dsls")]
        "protobuf" => Some(&PROTOBUF),
        #[cfg(feature = "lexers-prql")]
        "prql" => Some(&PRQL),
        #[cfg(feature = "lexers-ptx")]
        "ptx" => Some(&PTX),
        #[cfg(feature = "lexers-dsls")]
        "puppet" => Some(&PUPPET),
        #[cfg(feature = "lexers-purescript")]
        "purescript" => Some(&PURESCRIPT),
        #[cfg(feature = "lexers-python")]
        "py2tb" => Some(&PY2TB),
        #[cfg(feature = "pycon")]
        "pycon" => Some(&PYCON),
        #[cfg(feature = "pycon")]
        "pycon-base" => Some(&PYCON_BASE),
        #[cfg(feature = "pytb")]
        "pytb" => Some(&PYTB),
        #[cfg(feature = "python")]
        "python" => Some(&PYTHON),
        #[cfg(feature = "lexers-python")]
        "python2" => Some(&PYTHON2),
        #[cfg(feature = "lexers-q")]
        "q" => Some(&Q),
        #[cfg(feature = "lexers-basic")]
        "qbasic" => Some(&QBASIC),
        #[cfg(feature = "lexers-lisp")]
        "racket" => Some(&RACKET),
        #[cfg(feature = "lexers-r")]
        "rd" => Some(&RD),
        #[cfg(feature = "lexers-ml")]
        "reasonml" => Some(&REASONML),
        #[cfg(feature = "lexers-configs")]
        "registry" => Some(&REGISTRY),
        #[cfg(feature = "lexers-rego")]
        "rego" => Some(&REGO),
        #[cfg(feature = "restructuredtext")]
        "restructuredtext" => Some(&RESTRUCTUREDTEXT),
        #[cfg(feature = "ruby")]
        "ruby" => Some(&RUBY),
        #[cfg(feature = "rust")]
        "rust" => Some(&RUST),
        #[cfg(feature = "lexers-sas")]
        "sas" => Some(&SAS),
        #[cfg(feature = "lexers-jvm")]
        "scala" => Some(&SCALA),
        #[cfg(feature = "lexers-matlab")]
        "scilab" => Some(&SCILAB),
        #[cfg(feature = "lexers-css")]
        "scss" => Some(&SCSS),
        #[cfg(feature = "lexers-textedit")]
        "sed" => Some(&SED),
        #[cfg(feature = "lexers-sieve")]
        "sieve" => Some(&SIEVE),
        #[cfg(feature = "lexers-dalvik")]
        "smali" => Some(&SMALI),
        #[cfg(feature = "lexers-smalltalk")]
        "smalltalk" => Some(&SMALLTALK),
        #[cfg(feature = "lexers-smithy")]
        "smithy" => Some(&SMITHY),
        #[cfg(feature = "lexers-solidity")]
        "solidity" => Some(&SOLIDITY),
        #[cfg(feature = "lexers-rdf")]
        "sparql" => Some(&SPARQL),
        #[cfg(feature = "lexers-installers")]
        "spec" => Some(&SPEC),
        #[cfg(feature = "lexers-r")]
        "splus" => Some(&SPLUS),
        #[cfg(feature = "sql")]
        "sql" => Some(&SQL),
        #[cfg(feature = "sql+jinja")]
        "sql+jinja" => Some(&SQL_JINJA),
        #[cfg(feature = "lexers-configs")]
        "squidconf" => Some(&SQUIDCONF),
        #[cfg(feature = "lexers-srcinfo")]
        "srcinfo" => Some(&SRCINFO),
        #[cfg(feature = "lexers-modeling")]
        "stan" => Some(&STAN),
        #[cfg(feature = "lexers-stata")]
        "stata" => Some(&STATA),
        #[cfg(feature = "lexers-supercollider")]
        "supercollider" => Some(&SUPERCOLLIDER),
        #[cfg(feature = "swift")]
        "swift" => Some(&SWIFT),
        #[cfg(feature = "lexers-configs")]
        "systemd" => Some(&SYSTEMD),
        #[cfg(feature = "lexers-hdl")]
        "systemverilog" => Some(&SYSTEMVERILOG),
        #[cfg(feature = "lexers-tablegen")]
        "tablegen" => Some(&TABLEGEN),
        #[cfg(feature = "lexers-testing")]
        "tap" => Some(&TAP),
        #[cfg(feature = "lexers-asm")]
        "tasm" => Some(&TASM),
        #[cfg(feature = "lexers-tcl")]
        "tcl" => Some(&TCL),
        #[cfg(feature = "lexers-shell")]
        "tcsh" => Some(&TCSH),
        #[cfg(feature = "tex")]
        "tex" => Some(&TEX),
        #[cfg(feature = "lexers-dsls")]
        "thrift" => Some(&THRIFT),
        #[cfg(feature = "lexers-textfmts")]
        "todotxt" => Some(&TODOTXT),
        #[cfg(feature = "toml")]
        "toml" => Some(&TOML),
        #[cfg(feature = "lexers-markup")]
        "trac-wiki" => Some(&TRAC_WIKI),
        #[cfg(feature = "lexers-sql")]
        "tsql" => Some(&TSQL),
        #[cfg(feature = "lexers-jsx")]
        "tsx" => Some(&TSX),
        #[cfg(feature = "lexers-templates")]
        "twig" => Some(&TWIG),
        #[cfg(feature = "typescript")]
        "typescript" => Some(&TYPESCRIPT),
        #[cfg(feature = "lexers-configs")]
        "unixconfig" => Some(&UNIXCONFIG),
        #[cfg(feature = "lexers-html")]
        "urlencoded" => Some(&URLENCODED),
        #[cfg(feature = "lexers-usd")]
        "usd" => Some(&USD),
        #[cfg(feature = "lexers-c_like")]
        "vala" => Some(&VALA),
        #[cfg(feature = "lexers-dotnet")]
        "vb.net" => Some(&VB_NET),
        #[cfg(feature = "lexers-basic")]
        "vbscript" => Some(&VBSCRIPT),
        #[cfg(feature = "lexers-templates")]
        "velocity" => Some(&VELOCITY),
        #[cfg(feature = "lexers-hdl")]
        "verilog" => Some(&VERILOG),
        #[cfg(feature = "lexers-hdl")]
        "vhdl" => Some(&VHDL),
        #[cfg(feature = "lexers-html")]
        "vue" => Some(&VUE),
        #[cfg(feature = "lexers-vyper")]
        "vyper" => Some(&VYPER),
        #[cfg(feature = "lexers-webassembly")]
        "wast" => Some(&WAST),
        #[cfg(feature = "lexers-diff")]
        "wdiff" => Some(&WDIFF),
        #[cfg(feature = "lexers-webidl")]
        "webidl" => Some(&WEBIDL),
        #[cfg(feature = "lexers-wgsl")]
        "wgsl" => Some(&WGSL),
        #[cfg(feature = "xml")]
        "xml" => Some(&XML),
        #[cfg(feature = "xml+django")]
        "xml+django" => Some(&XML_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "xml+php" => Some(&XML_PHP),
        #[cfg(feature = "lexers-xorg")]
        "xorg.conf" => Some(&XORG_CONF),
        #[cfg(feature = "yaml")]
        "yaml" => Some(&YAML),
        #[cfg(feature = "yaml+jinja")]
        "yaml+jinja" => Some(&YAML_JINJA),
        #[cfg(feature = "lexers-yang")]
        "yang" => Some(&YANG),
        #[cfg(feature = "lexers-yara")]
        "yara" => Some(&YARA),
        #[cfg(feature = "lexers-dsls")]
        "zeek" => Some(&ZEEK),
        #[cfg(feature = "zig")]
        "zig" => Some(&ZIG),
        #[cfg(feature = "lexers-dns")]
        "zone" => Some(&ZONE),
        _ => None,
    }
}
