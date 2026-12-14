// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The data of lexers of [rubricator](https://crates.io/crates/rubricator):
//! those that are not on by default, of Pygments' modules from p to z.
//! rubricator depends on this crate for the features of these modules
//! (`lexers-*`), so that builds download only the data they need. It is
//! not meant to be used otherwise: its items change with every version.
//! Written by `rubricator-gen`; do not edit.

#![no_std]

/// The data of Pygments' `SoongLexer`.
pub static ANDROIDBP: &[u8] = include_bytes!("androidbp.bin");

/// The data of Pygments' `AntlrLexer`.
pub static ANTLR: &[u8] = include_bytes!("antlr.bin");

/// The data of Pygments' `AppleScriptLexer`.
pub static APPLESCRIPT: &[u8] = include_bytes!("applescript.bin");

/// The data of Pygments' `AwkLexer`.
pub static AWK: &[u8] = include_bytes!("awk.bin");

/// The data of Pygments' `BatchLexer`.
pub static BATCH: &[u8] = include_bytes!("batch.bin");

/// The data of Pygments' `BoogieLexer`.
pub static BOOGIE: &[u8] = include_bytes!("boogie.bin");

/// The data of Pygments' `ColdfusionMarkupLexer`.
pub static CF: &[u8] = include_bytes!("cf.bin");

/// The data of Pygments' `ColdfusionLexer`.
pub static CFS: &[u8] = include_bytes!("cfs.bin");

/// The data of Pygments' `ChaiscriptLexer`.
pub static CHAISCRIPT: &[u8] = include_bytes!("chaiscript.bin");

/// The data of Pygments' `CheetahLexer`.
pub static CHEETAH: &[u8] = include_bytes!("cheetah.bin");

/// The data of Pygments' `CheetahPythonLexer`.
pub static CHEETAH_PYTHON: &[u8] = include_bytes!("cheetah_python.bin");

/// The data of Pygments' `CirruLexer`.
pub static CIRRU: &[u8] = include_bytes!("cirru.bin");

/// The data of Pygments' `RocqLexer`.
pub static COQ: &[u8] = include_bytes!("coq.bin");

/// The data of Pygments' `CythonLexer`.
pub static CYTHON: &[u8] = include_bytes!("cython.bin");

/// The data of Pygments' `DelphiLexer`.
pub static DELPHI: &[u8] = include_bytes!("delphi.bin");

/// The data of Pygments' `DgLexer`.
pub static DG: &[u8] = include_bytes!("dg.bin");

/// The data of Pygments' `MSDOSSessionLexer`.
pub static DOSCON: &[u8] = include_bytes!("doscon.bin");

/// The data of Pygments' `DuelLexer`.
pub static DUEL: &[u8] = include_bytes!("duel.bin");

/// The data of Pygments' `EasytrieveLexer`.
pub static EASYTRIEVE: &[u8] = include_bytes!("easytrieve.bin");

/// The data of Pygments' `EbnfLexer`.
pub static EBNF: &[u8] = include_bytes!("ebnf.bin");

/// The data of Pygments' `EvoqueLexer`.
pub static EVOQUE: &[u8] = include_bytes!("evoque.bin");

/// The data of Pygments' `ExeclineLexer`.
pub static EXECLINE: &[u8] = include_bytes!("execline.bin");

/// The data of Pygments' `FancyLexer`.
pub static FANCY: &[u8] = include_bytes!("fancy.bin");

/// The data of Pygments' `FishShellLexer`.
pub static FISH: &[u8] = include_bytes!("fish.bin");

/// The data of Pygments' `GenshiMarkupLexer`.
pub static GENSHI_MARKUP: &[u8] = include_bytes!("genshi_markup.bin");

/// The data of Pygments' `GenshiTextLexer`.
pub static GENSHITEXT: &[u8] = include_bytes!("genshitext.bin");

/// The data of Pygments' `GherkinLexer`.
pub static GHERKIN: &[u8] = include_bytes!("gherkin.bin");

/// The data of Pygments' `GoogleSqlLexer`.
pub static GOOGLESQL: &[u8] = include_bytes!("googlesql.bin");

/// The data of Pygments' `HttpLexer`.
pub static HTTP: &[u8] = include_bytes!("http.bin");

/// The data of Pygments' `HybrisLexer`.
pub static HYBRIS: &[u8] = include_bytes!("hybris.bin");

/// The data of Pygments' `IconLexer`.
pub static ICON: &[u8] = include_bytes!("icon.bin");

/// The data of Pygments' `IrcLogsLexer`.
pub static IRC: &[u8] = include_bytes!("irc.bin");

/// The data of Pygments' `IsabelleLexer`.
pub static ISABELLE: &[u8] = include_bytes!("isabelle.bin");

/// The data of Pygments' `JclLexer`.
pub static JCL: &[u8] = include_bytes!("jcl.bin");

/// The data of Pygments' `JspRootLexer`.
pub static JSP_ROOT: &[u8] = include_bytes!("jsp_root.bin");

/// The data of Pygments' `KLexer`.
pub static K: &[u8] = include_bytes!("k.bin");

/// The data of Pygments' `KernelLogLexer`.
pub static KMSG: &[u8] = include_bytes!("kmsg.bin");

/// The data of Pygments' `LiquidLexer`.
pub static LIQUID: &[u8] = include_bytes!("liquid.bin");

/// The data of Pygments' `LogtalkLexer`.
pub static LOGTALK: &[u8] = include_bytes!("logtalk.bin");

/// The data of Pygments' `LSLLexer`.
pub static LSL: &[u8] = include_bytes!("lsl.bin");

/// The data of Pygments' `LuauLexer`.
pub static LUAU: &[u8] = include_bytes!("luau.bin");

/// The data of Pygments' `MakoLexer`.
pub static MAKO: &[u8] = include_bytes!("mako.bin");

/// The data of Pygments' `MasonLexer`.
pub static MASON: &[u8] = include_bytes!("mason.bin");

/// The data of Pygments' `MiniScriptLexer`.
pub static MINISCRIPT: &[u8] = include_bytes!("miniscript.bin");

/// The data of Pygments' `MOOCodeLexer`.
pub static MOOCODE: &[u8] = include_bytes!("moocode.bin");

/// The data of Pygments' `MoonScriptLexer`.
pub static MOONSCRIPT: &[u8] = include_bytes!("moonscript.bin");

/// The data of Pygments' `MyghtyLexer`.
pub static MYGHTY: &[u8] = include_bytes!("myghty.bin");

/// The data of Pygments' `MySqlLexer`.
pub static MYSQL: &[u8] = include_bytes!("mysql.bin");

/// The data of Pygments' `NewspeakLexer`.
pub static NEWSPEAK: &[u8] = include_bytes!("newspeak.bin");

/// The data of Pygments' `Angular2Lexer`.
pub static NG2: &[u8] = include_bytes!("ng2.bin");

/// The data of Pygments' `NotmuchLexer`.
pub static NOTMUCH: &[u8] = include_bytes!("notmuch.bin");

/// The data of Pygments' `NumPyLexer`.
pub static NUMPY: &[u8] = include_bytes!("numpy.bin");

/// The data of Pygments' `NuSMVLexer`.
pub static NUSMV: &[u8] = include_bytes!("nusmv.bin");

/// The data of Pygments' `ParaSailLexer`.
pub static PARASAIL: &[u8] = include_bytes!("parasail.bin");

/// The data of Pygments' `PawnLexer`.
pub static PAWN: &[u8] = include_bytes!("pawn.bin");

/// The data of Pygments' `PddlLexer`.
pub static PDDL: &[u8] = include_bytes!("pddl.bin");

/// The data of Pygments' `Perl6Lexer`.
pub static PERL6: &[u8] = include_bytes!("perl6.bin");

/// The data of Pygments' `PhixLexer`.
pub static PHIX: &[u8] = include_bytes!("phix.bin");

/// The data of Pygments' `PlPgsqlLexer`.
pub static PLPGSQL: &[u8] = include_bytes!("plpgsql.bin");

/// The data of Pygments' `PointlessLexer`.
pub static POINTLESS: &[u8] = include_bytes!("pointless.bin");

/// The data of Pygments' `PonyLexer`.
pub static PONY: &[u8] = include_bytes!("pony.bin");

/// The data of Pygments' `PostgresExplainLexer`.
pub static POSTGRES_EXPLAIN: &[u8] = include_bytes!("postgres_explain.bin");

/// The data of Pygments' `PostgresLexer`.
pub static POSTGRESQL: &[u8] = include_bytes!("postgresql.bin");

/// The data of Pygments' `PraatLexer`.
pub static PRAAT: &[u8] = include_bytes!("praat.bin");

/// The data of Pygments' `ProcfileLexer`.
pub static PROCFILE: &[u8] = include_bytes!("procfile.bin");

/// The data of Pygments' `PrologLexer`.
pub static PROLOG: &[u8] = include_bytes!("prolog.bin");

/// The data of Pygments' `PromQLLexer`.
pub static PROMQL: &[u8] = include_bytes!("promql.bin");

/// The data of Pygments' `PrqlLexer`.
pub static PRQL: &[u8] = include_bytes!("prql.bin");

/// The data of Pygments' `PsqlRegexLexer`.
pub static PSQL_REGEX: &[u8] = include_bytes!("psql_regex.bin");

/// The data of Pygments' `PtxLexer`.
pub static PTX: &[u8] = include_bytes!("ptx.bin");

/// The data of Pygments' `PureScriptLexer`.
pub static PURESCRIPT: &[u8] = include_bytes!("purescript.bin");

/// The data of Pygments' `PowerShellSessionLexer`.
pub static PWSH_SESSION: &[u8] = include_bytes!("pwsh_session.bin");

/// The data of Pygments' `Python2TracebackLexer`.
pub static PY2TB: &[u8] = include_bytes!("py2tb.bin");

/// The data of Pygments' `Python2Lexer`.
pub static PYTHON2: &[u8] = include_bytes!("python2.bin");

/// The data of Pygments' `QLexer`.
pub static Q: &[u8] = include_bytes!("q.bin");

/// The data of Pygments' `QlikLexer`.
pub static QLIK: &[u8] = include_bytes!("qlik.bin");

/// The data of Pygments' `QmlLexer`.
pub static QML: &[u8] = include_bytes!("qml.bin");

/// The data of Pygments' `QVToLexer`.
pub static QVTO: &[u8] = include_bytes!("qvto.bin");

/// The data of Pygments' `RagelLexer`.
pub static RAGEL: &[u8] = include_bytes!("ragel.bin");

/// The data of Pygments' `RagelEmbeddedLexer`.
pub static RAGEL_EM: &[u8] = include_bytes!("ragel_em.bin");

/// The data of Pygments' `RubyConsoleLexer`.
pub static RBCON: &[u8] = include_bytes!("rbcon.bin");

/// The data of Pygments' `RdLexer`.
pub static RD: &[u8] = include_bytes!("rd.bin");

/// The data of Pygments' `RebolLexer`.
pub static REBOL: &[u8] = include_bytes!("rebol.bin");

/// The data of Pygments' `RedLexer`.
pub static RED: &[u8] = include_bytes!("red.bin");

/// The data of Pygments' `RegoLexer`.
pub static REGO: &[u8] = include_bytes!("rego.bin");

/// The data of Pygments' `RellLexer`.
pub static RELL: &[u8] = include_bytes!("rell.bin");

/// The data of Pygments' `ResourceLexer`.
pub static RESOURCEBUNDLE: &[u8] = include_bytes!("resourcebundle.bin");

/// The data of Pygments' `RexxLexer`.
pub static REXX: &[u8] = include_bytes!("rexx.bin");

/// The data of Pygments' `RideLexer`.
pub static RIDE: &[u8] = include_bytes!("ride.bin");

/// The data of Pygments' `RitaLexer`.
pub static RITA: &[u8] = include_bytes!("rita.bin");

/// The data of Pygments' `RNCCompactLexer`.
pub static RNG_COMPACT: &[u8] = include_bytes!("rng_compact.bin");

/// The data of Pygments' `RoboconfGraphLexer`.
pub static ROBOCONF_GRAPH: &[u8] = include_bytes!("roboconf_graph.bin");

/// The data of Pygments' `RoboconfInstancesLexer`.
pub static ROBOCONF_INSTANCES: &[u8] = include_bytes!("roboconf_instances.bin");

/// The data of Pygments' `RqlLexer`.
pub static RQL: &[u8] = include_bytes!("rql.bin");

/// The data of Pygments' `SASLexer`.
pub static SAS: &[u8] = include_bytes!("sas.bin");

/// The data of Pygments' `SaviLexer`.
pub static SAVI: &[u8] = include_bytes!("savi.bin");

/// The data of Pygments' `ScdocLexer`.
pub static SCDOC: &[u8] = include_bytes!("scdoc.bin");

/// The data of Pygments' `SedLexer`.
pub static SED: &[u8] = include_bytes!("sed.bin");

/// The data of Pygments' `SmartGameFormatLexer`.
pub static SGF: &[u8] = include_bytes!("sgf.bin");

/// The data of Pygments' `ShExCLexer`.
pub static SHEXC: &[u8] = include_bytes!("shexc.bin");

/// The data of Pygments' `SieveLexer`.
pub static SIEVE: &[u8] = include_bytes!("sieve.bin");

/// The data of Pygments' `SilverLexer`.
pub static SILVER: &[u8] = include_bytes!("silver.bin");

/// The data of Pygments' `SlashLanguageLexer`.
pub static SLASH_LANGUAGE: &[u8] = include_bytes!("slash_language.bin");

/// The data of Pygments' `SlimLexer`.
pub static SLIM: &[u8] = include_bytes!("slim.bin");

/// The data of Pygments' `SlurmBashLexer`.
pub static SLURM: &[u8] = include_bytes!("slurm.bin");

/// The data of Pygments' `SmalltalkLexer`.
pub static SMALLTALK: &[u8] = include_bytes!("smalltalk.bin");

/// The data of Pygments' `SmartyLexer`.
pub static SMARTY: &[u8] = include_bytes!("smarty.bin");

/// The data of Pygments' `SmithyLexer`.
pub static SMITHY: &[u8] = include_bytes!("smithy.bin");

/// The data of Pygments' `SnobolLexer`.
pub static SNOBOL: &[u8] = include_bytes!("snobol.bin");

/// The data of Pygments' `SolidityLexer`.
pub static SOLIDITY: &[u8] = include_bytes!("solidity.bin");

/// The data of Pygments' `SophiaLexer`.
pub static SOPHIA: &[u8] = include_bytes!("sophia.bin");

/// The data of Pygments' `SourcePawnLexer`.
pub static SP: &[u8] = include_bytes!("sp.bin");

/// The data of Pygments' `SparqlLexer`.
pub static SPARQL: &[u8] = include_bytes!("sparql.bin");

/// The data of Pygments' `SpiceLexer`.
pub static SPICE: &[u8] = include_bytes!("spice.bin");

/// The data of Pygments' `SqliteConsoleLexer`.
pub static SQLITE3: &[u8] = include_bytes!("sqlite3.bin");

/// The data of Pygments' `SrcinfoLexer`.
pub static SRCINFO: &[u8] = include_bytes!("srcinfo.bin");

/// The data of Pygments' `StataLexer`.
pub static STATA: &[u8] = include_bytes!("stata.bin");

/// The data of Pygments' `SuperColliderLexer`.
pub static SUPERCOLLIDER: &[u8] = include_bytes!("supercollider.bin");

/// The data of Pygments' `TableGenLexer`.
pub static TABLEGEN: &[u8] = include_bytes!("tablegen.bin");

/// The data of Pygments' `TactLexer`.
pub static TACT: &[u8] = include_bytes!("tact.bin");

/// The data of Pygments' `TalLexer`.
pub static TAL: &[u8] = include_bytes!("tal.bin");

/// The data of Pygments' `TAPLexer`.
pub static TAP: &[u8] = include_bytes!("tap.bin");

/// The data of Pygments' `TclLexer`.
pub static TCL: &[u8] = include_bytes!("tcl.bin");

/// The data of Pygments' `TcshLexer`.
pub static TCSH: &[u8] = include_bytes!("tcsh.bin");

/// The data of Pygments' `TcshSessionLexer`.
pub static TCSHCON: &[u8] = include_bytes!("tcshcon.bin");

/// The data of Pygments' `TeaLangLexer`.
pub static TEA_LANG: &[u8] = include_bytes!("tea_lang.bin");

/// The data of Pygments' `TeaTemplateRootLexer`.
pub static TEA_ROOT: &[u8] = include_bytes!("tea_root.bin");

/// The data of Pygments' `TealLexer`.
pub static TEAL: &[u8] = include_bytes!("teal.bin");

/// The data of Pygments' `TeraTermLexer`.
pub static TERATERMMACRO: &[u8] = include_bytes!("teratermmacro.bin");

/// The data of Pygments' `ThingsDBLexer`.
pub static TI: &[u8] = include_bytes!("ti.bin");

/// The data of Pygments' `TlbLexer`.
pub static TLB: &[u8] = include_bytes!("tlb.bin");

/// The data of Pygments' `TlsLexer`.
pub static TLS: &[u8] = include_bytes!("tls.bin");

/// The data of Pygments' `TNTLexer`.
pub static TNT: &[u8] = include_bytes!("tnt.bin");

/// The data of Pygments' `TodotxtLexer`.
pub static TODOTXT: &[u8] = include_bytes!("todotxt.bin");

/// The data of Pygments' `RtsLexer`.
pub static TRAFFICSCRIPT: &[u8] = include_bytes!("trafficscript.bin");

/// The data of Pygments' `TreetopBaseLexer`.
pub static TREETOP_BASE: &[u8] = include_bytes!("treetop_base.bin");

/// The data of Pygments' `TransactSqlLexer`.
pub static TSQL: &[u8] = include_bytes!("tsql.bin");

/// The data of Pygments' `TurtleLexer`.
pub static TURTLE: &[u8] = include_bytes!("turtle.bin");

/// The data of Pygments' `TwigLexer`.
pub static TWIG: &[u8] = include_bytes!("twig.bin");

/// The data of Pygments' `TypoScriptLexer`.
pub static TYPOSCRIPT: &[u8] = include_bytes!("typoscript.bin");

/// The data of Pygments' `TypoScriptCssDataLexer`.
pub static TYPOSCRIPTCSSDATA: &[u8] = include_bytes!("typoscriptcssdata.bin");

/// The data of Pygments' `TypoScriptHtmlDataLexer`.
pub static TYPOSCRIPTHTMLDATA: &[u8] = include_bytes!("typoscripthtmldata.bin");

/// The data of Pygments' `TypstLexer`.
pub static TYPST: &[u8] = include_bytes!("typst.bin");

/// The data of Pygments' `UcodeLexer`.
pub static UCODE: &[u8] = include_bytes!("ucode.bin");

/// The data of Pygments' `UL4Lexer`.
pub static UL4: &[u8] = include_bytes!("ul4.bin");

/// The data of Pygments' `UniconLexer`.
pub static UNICON: &[u8] = include_bytes!("unicon.bin");

/// The data of Pygments' `UrbiscriptLexer`.
pub static URBISCRIPT: &[u8] = include_bytes!("urbiscript.bin");

/// The data of Pygments' `UsdLexer`.
pub static USD: &[u8] = include_bytes!("usd.bin");

/// The data of Pygments' `VCLLexer`.
pub static VCL: &[u8] = include_bytes!("vcl.bin");

/// The data of Pygments' `VCLSnippetLexer`.
pub static VCLSNIPPETS: &[u8] = include_bytes!("vclsnippets.bin");

/// The data of Pygments' `VelocityLexer`.
pub static VELOCITY: &[u8] = include_bytes!("velocity.bin");

/// The data of Pygments' `VerifpalLexer`.
pub static VERIFPAL: &[u8] = include_bytes!("verifpal.bin");

/// The data of Pygments' `VimLexer`.
pub static VIM: &[u8] = include_bytes!("vim.bin");

/// The data of Pygments' `VisualPrologLexer`.
pub static VISUALPROLOG: &[u8] = include_bytes!("visualprolog.bin");

/// The data of Pygments' `VisualPrologGrammarLexer`.
pub static VISUALPROLOGGRAMMAR: &[u8] = include_bytes!("visualprologgrammar.bin");

/// The data of Pygments' `VyperLexer`.
pub static VYPER: &[u8] = include_bytes!("vyper.bin");

/// The data of Pygments' `WatLexer`.
pub static WAST: &[u8] = include_bytes!("wast.bin");

/// The data of Pygments' `WebIDLLexer`.
pub static WEBIDL: &[u8] = include_bytes!("webidl.bin");

/// The data of Pygments' `WgslLexer`.
pub static WGSL: &[u8] = include_bytes!("wgsl.bin");

/// The data of Pygments' `WhileyLexer`.
pub static WHILEY: &[u8] = include_bytes!("whiley.bin");

/// The data of Pygments' `WoWTocLexer`.
pub static WOWTOC: &[u8] = include_bytes!("wowtoc.bin");

/// The data of Pygments' `WrenLexer`.
pub static WREN: &[u8] = include_bytes!("wren.bin");

/// The data of Pygments' `X10Lexer`.
pub static X10: &[u8] = include_bytes!("x10.bin");

/// The data of Pygments' `XorgLexer`.
pub static XORG_CONF: &[u8] = include_bytes!("xorg_conf.bin");

/// The data of Pygments' `XQueryLexer`.
pub static XQUERY: &[u8] = include_bytes!("xquery.bin");

/// The data of Pygments' `YangLexer`.
pub static YANG: &[u8] = include_bytes!("yang.bin");

/// The data of Pygments' `YaraLexer`.
pub static YARA: &[u8] = include_bytes!("yara.bin");

/// The data of Pygments' `ZephirLexer`.
pub static ZEPHIR: &[u8] = include_bytes!("zephir.bin");
