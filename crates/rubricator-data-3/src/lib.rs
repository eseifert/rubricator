// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The data of lexers of [rubricator](https://crates.io/crates/rubricator):
//! those that are not on by default, of Pygments' modules from k to o.
//! rubricator depends on this crate for the features of these modules
//! (`lexers-*`), so that builds download only the data they need. It is
//! not meant to be used otherwise: its items change with every version.
//! Written by `rubricator-gen`; do not edit.

#![no_std]

/// The data of Pygments' `BBCodeLexer`.
pub static BBCODE: &[u8] = include_bytes!("bbcode.bin");

/// The data of Pygments' `BugsLexer`.
pub static BUGS: &[u8] = include_bytes!("bugs.bin");

/// The data of Pygments' `CommonLispLexer`.
pub static COMMON_LISP: &[u8] = include_bytes!("common_lisp.bin");

/// The data of Pygments' `ComponentPascalLexer`.
pub static COMPONENTPASCAL: &[u8] = include_bytes!("componentpascal.bin");

/// The data of Pygments' `CPSALexer`.
pub static CPSA: &[u8] = include_bytes!("cpsa.bin");

/// The data of Pygments' `EmacsLispLexer`.
pub static EMACS_LISP: &[u8] = include_bytes!("emacs_lisp.bin");

/// The data of Pygments' `XtlangLexer`.
pub static EXTEMPORE: &[u8] = include_bytes!("extempore.bin");

/// The data of Pygments' `FennelLexer`.
pub static FENNEL: &[u8] = include_bytes!("fennel.bin");

/// The data of Pygments' `FStarLexer`.
pub static FSTAR: &[u8] = include_bytes!("fstar.bin");

/// The data of Pygments' `GroffLexer`.
pub static GROFF: &[u8] = include_bytes!("groff.bin");

/// The data of Pygments' `HyLexer`.
pub static HYLANG: &[u8] = include_bytes!("hylang.bin");

/// The data of Pygments' `JagsLexer`.
pub static JAGS: &[u8] = include_bytes!("jags.bin");

/// The data of Pygments' `JanetLexer`.
pub static JANET: &[u8] = include_bytes!("janet.bin");

/// The data of Pygments' `KustoLexer`.
pub static KQL: &[u8] = include_bytes!("kql.bin");

/// The data of Pygments' `KuinLexer`.
pub static KUIN: &[u8] = include_bytes!("kuin.bin");

/// The data of Pygments' `LdaprcLexer`.
pub static LDAPCONF: &[u8] = include_bytes!("ldapconf.bin");

/// The data of Pygments' `LdifLexer`.
pub static LDIF: &[u8] = include_bytes!("ldif.bin");

/// The data of Pygments' `Lean3Lexer`.
pub static LEAN: &[u8] = include_bytes!("lean.bin");

/// The data of Pygments' `Lean4Lexer`.
pub static LEAN4: &[u8] = include_bytes!("lean4.bin");

/// The data of Pygments' `LilyPondLexer`.
pub static LILYPOND: &[u8] = include_bytes!("lilypond.bin");

/// The data of Pygments' `LogosLexer`.
pub static LOGOS: &[u8] = include_bytes!("logos.bin");

/// The data of Pygments' `Macaulay2Lexer`.
pub static MACAULAY2: &[u8] = include_bytes!("macaulay2.bin");

/// The data of Pygments' `MapleLexer`.
pub static MAPLE: &[u8] = include_bytes!("maple.bin");

/// The data of Pygments' `MaximaLexer`.
pub static MAXIMA: &[u8] = include_bytes!("maxima.bin");

/// The data of Pygments' `MCFunctionLexer`.
pub static MCFUNCTION: &[u8] = include_bytes!("mcfunction.bin");

/// The data of Pygments' `MCSchemaLexer`.
pub static MCSCHEMA: &[u8] = include_bytes!("mcschema.bin");

/// The data of Pygments' `MesonLexer`.
pub static MESON: &[u8] = include_bytes!("meson.bin");

/// The data of Pygments' `MIMELexer`.
pub static MIME: &[u8] = include_bytes!("mime.bin");

/// The data of Pygments' `MIPSLexer`.
pub static MIPS: &[u8] = include_bytes!("mips.bin");

/// The data of Pygments' `ModelicaLexer`.
pub static MODELICA: &[u8] = include_bytes!("modelica.bin");

/// The data of Pygments' `Modula2Lexer`.
pub static MODULA2: &[u8] = include_bytes!("modula2.bin");

/// The data of Pygments' `MojoLexer`.
pub static MOJO: &[u8] = include_bytes!("mojo.bin");

/// The data of Pygments' `MonteLexer`.
pub static MONTE: &[u8] = include_bytes!("monte.bin");

/// The data of Pygments' `MoselLexer`.
pub static MOSEL: &[u8] = include_bytes!("mosel.bin");

/// The data of Pygments' `MozPreprocHashLexer`.
pub static MOZHASHPREPROC: &[u8] = include_bytes!("mozhashpreproc.bin");

/// The data of Pygments' `MozPreprocPercentLexer`.
pub static MOZPERCENTPREPROC: &[u8] = include_bytes!("mozpercentpreproc.bin");

/// The data of Pygments' `NCLLexer`.
pub static NCL: &[u8] = include_bytes!("ncl.bin");

/// The data of Pygments' `NewLispLexer`.
pub static NEWLISP: &[u8] = include_bytes!("newlisp.bin");

/// The data of Pygments' `NimrodLexer`.
pub static NIMROD: &[u8] = include_bytes!("nimrod.bin");

/// The data of Pygments' `NitLexer`.
pub static NIT: &[u8] = include_bytes!("nit.bin");

/// The data of Pygments' `NumbaIRLexer`.
pub static NUMBA_IR: &[u8] = include_bytes!("numba_ir.bin");

/// The data of Pygments' `ObjectiveCLexer`.
pub static OBJECTIVE_C: &[u8] = include_bytes!("objective_c.bin");

/// The data of Pygments' `ObjectiveCppLexer`.
pub static OBJECTIVE_C__: &[u8] = include_bytes!("objective_c__.bin");

/// The data of Pygments' `OcamlLexer`.
pub static OCAML: &[u8] = include_bytes!("ocaml.bin");

/// The data of Pygments' `OctaveLexer`.
pub static OCTAVE: &[u8] = include_bytes!("octave.bin");

/// The data of Pygments' `OocLexer`.
pub static OOC: &[u8] = include_bytes!("ooc.bin");

/// The data of Pygments' `OpaLexer`.
pub static OPA: &[u8] = include_bytes!("opa.bin");

/// The data of Pygments' `OpenScadLexer`.
pub static OPENSCAD: &[u8] = include_bytes!("openscad.bin");

/// The data of Pygments' `OrgLexer`.
pub static ORG: &[u8] = include_bytes!("org.bin");

/// The data of Pygments' `RacketLexer`.
pub static RACKET: &[u8] = include_bytes!("racket.bin");

/// The data of Pygments' `ReasonLexer`.
pub static REASONML: &[u8] = include_bytes!("reasonml.bin");

/// The data of Pygments' `SchemeLexer`.
pub static SCHEME: &[u8] = include_bytes!("scheme.bin");

/// The data of Pygments' `ScilabLexer`.
pub static SCILAB: &[u8] = include_bytes!("scilab.bin");

/// The data of Pygments' `ShenLexer`.
pub static SHEN: &[u8] = include_bytes!("shen.bin");

/// The data of Pygments' `SMLLexer`.
pub static SML: &[u8] = include_bytes!("sml.bin");

/// The data of Pygments' `SNBTLexer`.
pub static SNBT: &[u8] = include_bytes!("snbt.bin");

/// The data of Pygments' `StanLexer`.
pub static STAN: &[u8] = include_bytes!("stan.bin");

/// The data of Pygments' `TiddlyWiki5Lexer`.
pub static TID: &[u8] = include_bytes!("tid.bin");

/// The data of Pygments' `MoinWikiLexer`.
pub static TRAC_WIKI: &[u8] = include_bytes!("trac_wiki.bin");

/// The data of Pygments' `WikitextLexer`.
pub static WIKITEXT: &[u8] = include_bytes!("wikitext.bin");
