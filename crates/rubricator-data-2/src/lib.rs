// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The data of lexers of [rubricator](https://crates.io/crates/rubricator):
//! those that are not on by default, of Pygments' modules from d to j.
//! rubricator depends on this crate for the features of these modules
//! (`lexers-*`), so that builds download only the data they need. It is
//! not meant to be used otherwise: its items change with every version.
//! Written by `rubricator-gen`; do not edit.

#![no_std]

/// The data of Pygments' `AbnfLexer`.
pub static ABNF: &[u8] = include_bytes!("abnf.bin");

/// The data of Pygments' `AgdaLexer`.
pub static AGDA: &[u8] = include_bytes!("agda.bin");

/// The data of Pygments' `AheuiLexer`.
pub static AHEUI: &[u8] = include_bytes!("aheui.bin");

/// The data of Pygments' `AlloyLexer`.
pub static ALLOY: &[u8] = include_bytes!("alloy.bin");

/// The data of Pygments' `AspectJLexer`.
pub static ASPECTJ: &[u8] = include_bytes!("aspectj.bin");

/// The data of Pygments' `GenericAspxLexer`.
pub static ASPX_GENERIC: &[u8] = include_bytes!("aspx_generic.bin");

/// The data of Pygments' `AsymptoteLexer`.
pub static ASYMPTOTE: &[u8] = include_bytes!("asymptote.bin");

/// The data of Pygments' `BefungeLexer`.
pub static BEFUNGE: &[u8] = include_bytes!("befunge.bin");

/// The data of Pygments' `BnfLexer`.
pub static BNF: &[u8] = include_bytes!("bnf.bin");

/// The data of Pygments' `BooLexer`.
pub static BOO: &[u8] = include_bytes!("boo.bin");

/// The data of Pygments' `BrainfuckLexer`.
pub static BRAINFUCK: &[u8] = include_bytes!("brainfuck.bin");

/// The data of Pygments' `CAmkESLexer`.
pub static CAMKES: &[u8] = include_bytes!("camkes.bin");

/// The data of Pygments' `CapDLLexer`.
pub static CAPDL: &[u8] = include_bytes!("capdl.bin");

/// The data of Pygments' `CeylonLexer`.
pub static CEYLON: &[u8] = include_bytes!("ceylon.bin");

/// The data of Pygments' `ClojureLexer`.
pub static CLOJURE: &[u8] = include_bytes!("clojure.bin");

/// The data of Pygments' `ClojureScriptLexer`.
pub static CLOJURESCRIPT: &[u8] = include_bytes!("clojurescript.bin");

/// The data of Pygments' `CoffeeScriptLexer`.
pub static COFFEESCRIPT: &[u8] = include_bytes!("coffeescript.bin");

/// The data of Pygments' `CrmshLexer`.
pub static CRMSH: &[u8] = include_bytes!("crmsh.bin");

/// The data of Pygments' `CrocLexer`.
pub static CROC: &[u8] = include_bytes!("croc.bin");

/// The data of Pygments' `CryptolLexer`.
pub static CRYPTOL: &[u8] = include_bytes!("cryptol.bin");

/// The data of Pygments' `CSharpLexer`.
pub static CSHARP_UNICODELEVEL_FULL: &[u8] = include_bytes!("csharp_unicodelevel_full.bin");

/// The data of Pygments' `CSharpLexer`.
pub static CSHARP_UNICODELEVEL_NONE: &[u8] = include_bytes!("csharp_unicodelevel_none.bin");

/// The data of Pygments' `CypherLexer`.
pub static CYPHER: &[u8] = include_bytes!("cypher.bin");

/// The data of Pygments' `DLexer`.
pub static D: &[u8] = include_bytes!("d.bin");

/// The data of Pygments' `DaxLexer`.
pub static DAX: &[u8] = include_bytes!("dax.bin");

/// The data of Pygments' `DebianControlLexer`.
pub static DEBCONTROL: &[u8] = include_bytes!("debcontrol.bin");

/// The data of Pygments' `DebianSourcesLexer`.
pub static DEBIAN_SOURCES: &[u8] = include_bytes!("debian_sources.bin");

/// The data of Pygments' `SourcesListLexer`.
pub static DEBSOURCES: &[u8] = include_bytes!("debsources.bin");

/// The data of Pygments' `DevicetreeLexer`.
pub static DEVICETREE: &[u8] = include_bytes!("devicetree.bin");

/// The data of Pygments' `DarcsPatchLexer`.
pub static DPATCH: &[u8] = include_bytes!("dpatch.bin");

/// The data of Pygments' `DtdLexer`.
pub static DTD: &[u8] = include_bytes!("dtd.bin");

/// The data of Pygments' `DylanLexer`.
pub static DYLAN: &[u8] = include_bytes!("dylan.bin");

/// The data of Pygments' `DylanConsoleLexer`.
pub static DYLAN_CONSOLE: &[u8] = include_bytes!("dylan_console.bin");

/// The data of Pygments' `DylanLidLexer`.
pub static DYLAN_LID: &[u8] = include_bytes!("dylan_lid.bin");

/// The data of Pygments' `EarlGreyLexer`.
pub static EARL_GREY: &[u8] = include_bytes!("earl_grey.bin");

/// The data of Pygments' `ECLLexer`.
pub static ECL: &[u8] = include_bytes!("ecl.bin");

/// The data of Pygments' `EiffelLexer`.
pub static EIFFEL: &[u8] = include_bytes!("eiffel.bin");

/// The data of Pygments' `ElixirLexer`.
pub static ELIXIR: &[u8] = include_bytes!("elixir.bin");

/// The data of Pygments' `ElmLexer`.
pub static ELM: &[u8] = include_bytes!("elm.bin");

/// The data of Pygments' `ElpiLexer`.
pub static ELPI: &[u8] = include_bytes!("elpi.bin");

/// The data of Pygments' `EmailHeaderLexer`.
pub static EMAIL_HEADER: &[u8] = include_bytes!("email_header.bin");

/// The data of Pygments' `ErlangShellLexer`.
pub static ERL: &[u8] = include_bytes!("erl.bin");

/// The data of Pygments' `ErlangLexer`.
pub static ERLANG: &[u8] = include_bytes!("erlang.bin");

/// The data of Pygments' `EzhilLexer`.
pub static EZHIL: &[u8] = include_bytes!("ezhil.bin");

/// The data of Pygments' `FactorLexer`.
pub static FACTOR: &[u8] = include_bytes!("factor.bin");

/// The data of Pygments' `FantomLexer`.
pub static FAN: &[u8] = include_bytes!("fan.bin");

/// The data of Pygments' `FelixLexer`.
pub static FELIX: &[u8] = include_bytes!("felix.bin");

/// The data of Pygments' `FiftLexer`.
pub static FIFT: &[u8] = include_bytes!("fift.bin");

/// The data of Pygments' `FlatlineLexer`.
pub static FLATLINE: &[u8] = include_bytes!("flatline.bin");

/// The data of Pygments' `FloScriptLexer`.
pub static FLOSCRIPT: &[u8] = include_bytes!("floscript.bin");

/// The data of Pygments' `ForthLexer`.
pub static FORTH: &[u8] = include_bytes!("forth.bin");

/// The data of Pygments' `FortranLexer`.
pub static FORTRAN: &[u8] = include_bytes!("fortran.bin");

/// The data of Pygments' `FortranFixedLexer`.
pub static FORTRANFIXED: &[u8] = include_bytes!("fortranfixed.bin");

/// The data of Pygments' `FoxProLexer`.
pub static FOXPRO: &[u8] = include_bytes!("foxpro.bin");

/// The data of Pygments' `FreeFemLexer`.
pub static FREEFEM: &[u8] = include_bytes!("freefem.bin");

/// The data of Pygments' `FSharpLexer`.
pub static FSHARP: &[u8] = include_bytes!("fsharp.bin");

/// The data of Pygments' `FuncLexer`.
pub static FUNC: &[u8] = include_bytes!("func.bin");

/// The data of Pygments' `FutharkLexer`.
pub static FUTHARK: &[u8] = include_bytes!("futhark.bin");

/// The data of Pygments' `GcodeLexer`.
pub static GCODE: &[u8] = include_bytes!("gcode.bin");

/// The data of Pygments' `GleamLexer`.
pub static GLEAM: &[u8] = include_bytes!("gleam.bin");

/// The data of Pygments' `GLShaderLexer`.
pub static GLSL: &[u8] = include_bytes!("glsl.bin");

/// The data of Pygments' `GnuplotLexer`.
pub static GNUPLOT: &[u8] = include_bytes!("gnuplot.bin");

/// The data of Pygments' `GoloLexer`.
pub static GOLO: &[u8] = include_bytes!("golo.bin");

/// The data of Pygments' `GosuLexer`.
pub static GOSU: &[u8] = include_bytes!("gosu.bin");

/// The data of Pygments' `GraphQLLexer`.
pub static GRAPHQL: &[u8] = include_bytes!("graphql.bin");

/// The data of Pygments' `GraphvizLexer`.
pub static GRAPHVIZ: &[u8] = include_bytes!("graphviz.bin");

/// The data of Pygments' `GSQLLexer`.
pub static GSQL: &[u8] = include_bytes!("gsql.bin");

/// The data of Pygments' `HamlLexer`.
pub static HAML: &[u8] = include_bytes!("haml.bin");

/// The data of Pygments' `HareLexer`.
pub static HARE: &[u8] = include_bytes!("hare.bin");

/// The data of Pygments' `HaskellLexer`.
pub static HASKELL: &[u8] = include_bytes!("haskell.bin");

/// The data of Pygments' `HaxeLexer`.
pub static HAXE: &[u8] = include_bytes!("haxe.bin");

/// The data of Pygments' `HxmlLexer`.
pub static HAXEML: &[u8] = include_bytes!("haxeml.bin");

/// The data of Pygments' `HexdumpLexer`.
pub static HEXDUMP: &[u8] = include_bytes!("hexdump.bin");

/// The data of Pygments' `HLSLShaderLexer`.
pub static HLSL: &[u8] = include_bytes!("hlsl.bin");

/// The data of Pygments' `HspecLexer`.
pub static HSPEC: &[u8] = include_bytes!("hspec.bin");

/// The data of Pygments' `Inform6TemplateLexer`.
pub static I6T: &[u8] = include_bytes!("i6t.bin");

/// The data of Pygments' `IDLLexer`.
pub static IDL: &[u8] = include_bytes!("idl.bin");

/// The data of Pygments' `IdrisLexer`.
pub static IDRIS: &[u8] = include_bytes!("idris.bin");

/// The data of Pygments' `ElixirConsoleLexer`.
pub static IEX: &[u8] = include_bytes!("iex.bin");

/// The data of Pygments' `IgorLexer`.
pub static IGOR: &[u8] = include_bytes!("igor.bin");

/// The data of Pygments' `Inform6Lexer`.
pub static INFORM6: &[u8] = include_bytes!("inform6.bin");

/// The data of Pygments' `Inform7Lexer`.
pub static INFORM7: &[u8] = include_bytes!("inform7.bin");

/// The data of Pygments' `Inform7Lexer`.
pub static INFORM7_I6T_INLINE: &[u8] = include_bytes!("inform7_i6t_inline.bin");

/// The data of Pygments' `Inform7Lexer`.
pub static INFORM7_I6T_USE_OPTION: &[u8] = include_bytes!("inform7_i6t_use_option.bin");

/// The data of Pygments' `IoLexer`.
pub static IO: &[u8] = include_bytes!("io.bin");

/// The data of Pygments' `IokeLexer`.
pub static IOKE: &[u8] = include_bytes!("ioke.bin");

/// The data of Pygments' `JLexer`.
pub static J: &[u8] = include_bytes!("j.bin");

/// The data of Pygments' `JasminLexer`.
pub static JASMIN: &[u8] = include_bytes!("jasmin.bin");

/// The data of Pygments' `JMESPathLexer`.
pub static JMESPATH: &[u8] = include_bytes!("jmespath.bin");

/// The data of Pygments' `JsgfLexer`.
pub static JSGF: &[u8] = include_bytes!("jsgf.bin");

/// The data of Pygments' `JSLTLexer`.
pub static JSLT: &[u8] = include_bytes!("jslt.bin");

/// The data of Pygments' `Json5Lexer`.
pub static JSON5: &[u8] = include_bytes!("json5.bin");

/// The data of Pygments' `JsonLdLexer`.
pub static JSONLD: &[u8] = include_bytes!("jsonld.bin");

/// The data of Pygments' `JsonnetLexer`.
pub static JSONNET: &[u8] = include_bytes!("jsonnet.bin");

/// The data of Pygments' `JuliaLexer`.
pub static JULIA: &[u8] = include_bytes!("julia.bin");

/// The data of Pygments' `JuttleLexer`.
pub static JUTTLE: &[u8] = include_bytes!("juttle.bin");

/// The data of Pygments' `KalLexer`.
pub static KAL: &[u8] = include_bytes!("kal.bin");

/// The data of Pygments' `KokaLexer`.
pub static KOKA: &[u8] = include_bytes!("koka.bin");

/// The data of Pygments' `LassoLexer`.
pub static LASSO: &[u8] = include_bytes!("lasso.bin");

/// The data of Pygments' `LimboLexer`.
pub static LIMBO: &[u8] = include_bytes!("limbo.bin");

/// The data of Pygments' `LiveScriptLexer`.
pub static LIVESCRIPT: &[u8] = include_bytes!("livescript.bin");

/// The data of Pygments' `MaskLexer`.
pub static MASK: &[u8] = include_bytes!("mask.bin");

/// The data of Pygments' `MiniDLexer`.
pub static MINID: &[u8] = include_bytes!("minid.bin");

/// The data of Pygments' `MscgenLexer`.
pub static MSCGEN: &[u8] = include_bytes!("mscgen.bin");

/// The data of Pygments' `NemerleLexer`.
pub static NEMERLE: &[u8] = include_bytes!("nemerle.bin");

/// The data of Pygments' `NemerleLexer`.
pub static NEMERLE_UNICODELEVEL_FULL: &[u8] = include_bytes!("nemerle_unicodelevel_full.bin");

/// The data of Pygments' `NemerleLexer`.
pub static NEMERLE_UNICODELEVEL_NONE: &[u8] = include_bytes!("nemerle_unicodelevel_none.bin");

/// The data of Pygments' `NSISLexer`.
pub static NSIS: &[u8] = include_bytes!("nsis.bin");

/// The data of Pygments' `ObjectiveJLexer`.
pub static OBJECTIVE_J: &[u8] = include_bytes!("objective_j.bin");

/// The data of Pygments' `PanLexer`.
pub static PAN: &[u8] = include_bytes!("pan.bin");

/// The data of Pygments' `PegLexer`.
pub static PEG: &[u8] = include_bytes!("peg.bin");

/// The data of Pygments' `PigLexer`.
pub static PIG: &[u8] = include_bytes!("pig.bin");

/// The data of Pygments' `PostScriptLexer`.
pub static POSTSCRIPT: &[u8] = include_bytes!("postscript.bin");

/// The data of Pygments' `PovrayLexer`.
pub static POV: &[u8] = include_bytes!("pov.bin");

/// The data of Pygments' `ProtoBufLexer`.
pub static PROTOBUF: &[u8] = include_bytes!("protobuf.bin");

/// The data of Pygments' `PugLexer`.
pub static PUG: &[u8] = include_bytes!("pug.bin");

/// The data of Pygments' `PuppetLexer`.
pub static PUPPET: &[u8] = include_bytes!("puppet.bin");

/// The data of Pygments' `RedcodeLexer`.
pub static REDCODE: &[u8] = include_bytes!("redcode.bin");

/// The data of Pygments' `RslLexer`.
pub static RSL: &[u8] = include_bytes!("rsl.bin");

/// The data of Pygments' `SarlLexer`.
pub static SARL: &[u8] = include_bytes!("sarl.bin");

/// The data of Pygments' `ScalaLexer`.
pub static SCALA: &[u8] = include_bytes!("scala.bin");

/// The data of Pygments' `ScamlLexer`.
pub static SCAML: &[u8] = include_bytes!("scaml.bin");

/// The data of Pygments' `SmaliLexer`.
pub static SMALI: &[u8] = include_bytes!("smali.bin");

/// The data of Pygments' `SnowballLexer`.
pub static SNOWBALL: &[u8] = include_bytes!("snowball.bin");

/// The data of Pygments' `RPMSpecLexer`.
pub static SPEC: &[u8] = include_bytes!("spec.bin");

/// The data of Pygments' `SystemVerilogLexer`.
pub static SYSTEMVERILOG: &[u8] = include_bytes!("systemverilog.bin");

/// The data of Pygments' `Tads3Lexer`.
pub static TADS3: &[u8] = include_bytes!("tads3.bin");

/// The data of Pygments' `ThriftLexer`.
pub static THRIFT: &[u8] = include_bytes!("thrift.bin");

/// The data of Pygments' `TsxLexer`.
pub static TSX: &[u8] = include_bytes!("tsx.bin");

/// The data of Pygments' `UrlEncodedLexer`.
pub static URLENCODED: &[u8] = include_bytes!("urlencoded.bin");

/// The data of Pygments' `VerilogLexer`.
pub static VERILOG: &[u8] = include_bytes!("verilog.bin");

/// The data of Pygments' `VGLLexer`.
pub static VGL: &[u8] = include_bytes!("vgl.bin");

/// The data of Pygments' `VhdlLexer`.
pub static VHDL: &[u8] = include_bytes!("vhdl.bin");

/// The data of Pygments' `VueLexer`.
pub static VUE: &[u8] = include_bytes!("vue.bin");

/// The data of Pygments' `WDiffLexer`.
pub static WDIFF: &[u8] = include_bytes!("wdiff.bin");

/// The data of Pygments' `XppLexer`.
pub static XPP: &[u8] = include_bytes!("xpp.bin");

/// The data of Pygments' `XsltLexer`.
pub static XSLT: &[u8] = include_bytes!("xslt.bin");

/// The data of Pygments' `XtendLexer`.
pub static XTEND: &[u8] = include_bytes!("xtend.bin");

/// The data of Pygments' `ZeekLexer`.
pub static ZEEK: &[u8] = include_bytes!("zeek.bin");

/// The data of Pygments' `DnsZoneLexer`.
pub static ZONE: &[u8] = include_bytes!("zone.bin");
