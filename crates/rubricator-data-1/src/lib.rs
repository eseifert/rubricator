// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The data of lexers of [rubricator](https://crates.io/crates/rubricator):
//! those that are not on by default, of Pygments' modules from a to c.
//! rubricator depends on this crate for the features of these modules
//! (`lexers-*`), so that builds download only the data they need. It is
//! not meant to be used otherwise: its items change with every version.
//! Written by `rubricator-gen`; do not edit.

#![no_std]

/// The data of Pygments' `ABAPLexer`.
pub static ABAP: &[u8] = include_bytes!("abap.bin");

/// The data of Pygments' `ActionScriptLexer`.
pub static ACTIONSCRIPT: &[u8] = include_bytes!("actionscript.bin");

/// The data of Pygments' `ActionScript3Lexer`.
pub static ACTIONSCRIPT3: &[u8] = include_bytes!("actionscript3.bin");

/// The data of Pygments' `AdaLexer`.
pub static ADA: &[u8] = include_bytes!("ada.bin");

/// The data of Pygments' `AdlLexer`.
pub static ADL: &[u8] = include_bytes!("adl.bin");

/// The data of Pygments' `AmbientTalkLexer`.
pub static AMBIENTTALK: &[u8] = include_bytes!("ambienttalk.bin");

/// The data of Pygments' `AMDGPULexer`.
pub static AMDGPU: &[u8] = include_bytes!("amdgpu.bin");

/// The data of Pygments' `AmplLexer`.
pub static AMPL: &[u8] = include_bytes!("ampl.bin");

/// The data of Pygments' `apdlexer`.
pub static ANSYS: &[u8] = include_bytes!("ansys.bin");

/// The data of Pygments' `ApacheConfLexer`.
pub static APACHECONF: &[u8] = include_bytes!("apacheconf.bin");

/// The data of Pygments' `APLLexer`.
pub static APL: &[u8] = include_bytes!("apl.bin");

/// The data of Pygments' `ArduinoLexer`.
pub static ARDUINO: &[u8] = include_bytes!("arduino.bin");

/// The data of Pygments' `ArrowLexer`.
pub static ARROW: &[u8] = include_bytes!("arrow.bin");

/// The data of Pygments' `ArturoLexer`.
pub static ARTURO: &[u8] = include_bytes!("arturo.bin");

/// The data of Pygments' `AscLexer`.
pub static ASC: &[u8] = include_bytes!("asc.bin");

/// The data of Pygments' `Asn1Lexer`.
pub static ASN1: &[u8] = include_bytes!("asn1.bin");

/// The data of Pygments' `AugeasLexer`.
pub static AUGEAS: &[u8] = include_bytes!("augeas.bin");

/// The data of Pygments' `AutohotkeyLexer`.
pub static AUTOHOTKEY: &[u8] = include_bytes!("autohotkey.bin");

/// The data of Pygments' `AutoItLexer`.
pub static AUTOIT: &[u8] = include_bytes!("autoit.bin");

/// The data of Pygments' `BareLexer`.
pub static BARE: &[u8] = include_bytes!("bare.bin");

/// The data of Pygments' `BBCBasicLexer`.
pub static BBCBASIC: &[u8] = include_bytes!("bbcbasic.bin");

/// The data of Pygments' `BCLexer`.
pub static BC: &[u8] = include_bytes!("bc.bin");

/// The data of Pygments' `BddLexer`.
pub static BDD: &[u8] = include_bytes!("bdd.bin");

/// The data of Pygments' `BerryLexer`.
pub static BERRY: &[u8] = include_bytes!("berry.bin");

/// The data of Pygments' `BibTeXLexer`.
pub static BIBTEX: &[u8] = include_bytes!("bibtex.bin");

/// The data of Pygments' `BitBakeLexer`.
pub static BITBAKE: &[u8] = include_bytes!("bitbake.bin");

/// The data of Pygments' `BlitzBasicLexer`.
pub static BLITZBASIC: &[u8] = include_bytes!("blitzbasic.bin");

/// The data of Pygments' `BlitzMaxLexer`.
pub static BLITZMAX: &[u8] = include_bytes!("blitzmax.bin");

/// The data of Pygments' `BlueprintLexer`.
pub static BLUEPRINT: &[u8] = include_bytes!("blueprint.bin");

/// The data of Pygments' `BoaLexer`.
pub static BOA: &[u8] = include_bytes!("boa.bin");

/// The data of Pygments' `BQNLexer`.
pub static BQN: &[u8] = include_bytes!("bqn.bin");

/// The data of Pygments' `BSTLexer`.
pub static BST: &[u8] = include_bytes!("bst.bin");

/// The data of Pygments' `Ca65Lexer`.
pub static CA65: &[u8] = include_bytes!("ca65.bin");

/// The data of Pygments' `CaddyfileLexer`.
pub static CADDYFILE: &[u8] = include_bytes!("caddyfile.bin");

/// The data of Pygments' `CadlLexer`.
pub static CADL: &[u8] = include_bytes!("cadl.bin");

/// The data of Pygments' `CapnProtoLexer`.
pub static CAPNP: &[u8] = include_bytes!("capnp.bin");

/// The data of Pygments' `CarbonLexer`.
pub static CARBON: &[u8] = include_bytes!("carbon.bin");

/// The data of Pygments' `CbmBasicV2Lexer`.
pub static CBMBAS: &[u8] = include_bytes!("cbmbas.bin");

/// The data of Pygments' `CddlLexer`.
pub static CDDL: &[u8] = include_bytes!("cddl.bin");

/// The data of Pygments' `CELLexer`.
pub static CEL: &[u8] = include_bytes!("cel.bin");

/// The data of Pygments' `Cfengine3Lexer`.
pub static CFENGINE3: &[u8] = include_bytes!("cfengine3.bin");

/// The data of Pygments' `ChapelLexer`.
pub static CHAPEL: &[u8] = include_bytes!("chapel.bin");

/// The data of Pygments' `CharmciLexer`.
pub static CHARMCI: &[u8] = include_bytes!("charmci.bin");

/// The data of Pygments' `ClayLexer`.
pub static CLAY: &[u8] = include_bytes!("clay.bin");

/// The data of Pygments' `CleanLexer`.
pub static CLEAN: &[u8] = include_bytes!("clean.bin");

/// The data of Pygments' `CobolLexer`.
pub static COBOL: &[u8] = include_bytes!("cobol.bin");

/// The data of Pygments' `CobolFreeformatLexer`.
pub static COBOLFREE: &[u8] = include_bytes!("cobolfree.bin");

/// The data of Pygments' `CodeQLLexer`.
pub static CODEQL: &[u8] = include_bytes!("codeql.bin");

/// The data of Pygments' `Comal80Lexer`.
pub static COMAL: &[u8] = include_bytes!("comal.bin");

/// The data of Pygments' `CplintLexer`.
pub static CPLINT: &[u8] = include_bytes!("cplint.bin");

/// The data of Pygments' `CrystalLexer`.
pub static CR: &[u8] = include_bytes!("cr.bin");

/// The data of Pygments' `CsoundOrchestraLexer`.
pub static CSOUND: &[u8] = include_bytes!("csound.bin");

/// The data of Pygments' `CsoundDocumentLexer`.
pub static CSOUND_DOCUMENT: &[u8] = include_bytes!("csound_document.bin");

/// The data of Pygments' `CsoundScoreLexer`.
pub static CSOUND_SCORE: &[u8] = include_bytes!("csound_score.bin");

/// The data of Pygments' `CudaLexer`.
pub static CUDA: &[u8] = include_bytes!("cuda.bin");

/// The data of Pygments' `Dasm16Lexer`.
pub static DASM16: &[u8] = include_bytes!("dasm16.bin");

/// The data of Pygments' `DesktopLexer`.
pub static DESKTOP: &[u8] = include_bytes!("desktop.bin");

/// The data of Pygments' `ECLexer`.
pub static EC: &[u8] = include_bytes!("ec.bin");

/// The data of Pygments' `GAPLexer`.
pub static GAP: &[u8] = include_bytes!("gap.bin");

/// The data of Pygments' `GasLexer`.
pub static GAS: &[u8] = include_bytes!("gas.bin");

/// The data of Pygments' `GoodDataCLLexer`.
pub static GOODDATA_CL: &[u8] = include_bytes!("gooddata_cl.bin");

/// The data of Pygments' `HsailLexer`.
pub static HSAIL: &[u8] = include_bytes!("hsail.bin");

/// The data of Pygments' `KconfigLexer`.
pub static KCONFIG: &[u8] = include_bytes!("kconfig.bin");

/// The data of Pygments' `LessCssLexer`.
pub static LESS: &[u8] = include_bytes!("less.bin");

/// The data of Pygments' `LighttpdConfLexer`.
pub static LIGHTTPD: &[u8] = include_bytes!("lighttpd.bin");

/// The data of Pygments' `LlvmLexer`.
pub static LLVM: &[u8] = include_bytes!("llvm.bin");

/// The data of Pygments' `LlvmMirLexer`.
pub static LLVM_MIR: &[u8] = include_bytes!("llvm_mir.bin");

/// The data of Pygments' `LlvmMirBodyLexer`.
pub static LLVM_MIR_BODY: &[u8] = include_bytes!("llvm_mir_body.bin");

/// The data of Pygments' `MaqlLexer`.
pub static MAQL: &[u8] = include_bytes!("maql.bin");

/// The data of Pygments' `MathematicaLexer`.
pub static MATHEMATICA: &[u8] = include_bytes!("mathematica.bin");

/// The data of Pygments' `MonkeyLexer`.
pub static MONKEY: &[u8] = include_bytes!("monkey.bin");

/// The data of Pygments' `MqlLexer`.
pub static MQL: &[u8] = include_bytes!("mql.bin");

/// The data of Pygments' `MuPADLexer`.
pub static MUPAD: &[u8] = include_bytes!("mupad.bin");

/// The data of Pygments' `MxmlLexer`.
pub static MXML: &[u8] = include_bytes!("mxml.bin");

/// The data of Pygments' `NasmLexer`.
pub static NASM: &[u8] = include_bytes!("nasm.bin");

/// The data of Pygments' `NesCLexer`.
pub static NESC: &[u8] = include_bytes!("nesc.bin");

/// The data of Pygments' `NestedTextLexer`.
pub static NESTEDTEXT: &[u8] = include_bytes!("nestedtext.bin");

/// The data of Pygments' `NginxConfLexer`.
pub static NGINX: &[u8] = include_bytes!("nginx.bin");

/// The data of Pygments' `ObjdumpLexer`.
pub static OBJDUMP: &[u8] = include_bytes!("objdump.bin");

/// The data of Pygments' `NasmObjdumpLexer`.
pub static OBJDUMP_NASM: &[u8] = include_bytes!("objdump_nasm.bin");

/// The data of Pygments' `OdinLexer`.
pub static ODIN: &[u8] = include_bytes!("odin.bin");

/// The data of Pygments' `OmgIdlLexer`.
pub static OMG_IDL: &[u8] = include_bytes!("omg_idl.bin");

/// The data of Pygments' `OpenEdgeLexer`.
pub static OPENEDGE: &[u8] = include_bytes!("openedge.bin");

/// The data of Pygments' `PacmanConfLexer`.
pub static PACMANCONF: &[u8] = include_bytes!("pacmanconf.bin");

/// The data of Pygments' `PikeLexer`.
pub static PIKE: &[u8] = include_bytes!("pike.bin");

/// The data of Pygments' `PkgConfigLexer`.
pub static PKGCONFIG: &[u8] = include_bytes!("pkgconfig.bin");

/// The data of Pygments' `PromelaLexer`.
pub static PROMELA: &[u8] = include_bytes!("promela.bin");

/// The data of Pygments' `PropertiesLexer`.
pub static PROPERTIES: &[u8] = include_bytes!("properties.bin");

/// The data of Pygments' `PyPyLogLexer`.
pub static PYPYLOG: &[u8] = include_bytes!("pypylog.bin");

/// The data of Pygments' `QBasicLexer`.
pub static QBASIC: &[u8] = include_bytes!("qbasic.bin");

/// The data of Pygments' `RegeditLexer`.
pub static REGISTRY: &[u8] = include_bytes!("registry.bin");

/// The data of Pygments' `SassLexer`.
pub static SASS: &[u8] = include_bytes!("sass.bin");

/// The data of Pygments' `ScssLexer`.
pub static SCSS: &[u8] = include_bytes!("scss.bin");

/// The data of Pygments' `SingularityLexer`.
pub static SINGULARITY: &[u8] = include_bytes!("singularity.bin");

/// The data of Pygments' `SquidConfLexer`.
pub static SQUIDCONF: &[u8] = include_bytes!("squidconf.bin");

/// The data of Pygments' `SwigLexer`.
pub static SWIG: &[u8] = include_bytes!("swig.bin");

/// The data of Pygments' `SystemdLexer`.
pub static SYSTEMD: &[u8] = include_bytes!("systemd.bin");

/// The data of Pygments' `TasmLexer`.
pub static TASM: &[u8] = include_bytes!("tasm.bin");

/// The data of Pygments' `TermcapLexer`.
pub static TERMCAP: &[u8] = include_bytes!("termcap.bin");

/// The data of Pygments' `TerminfoLexer`.
pub static TERMINFO: &[u8] = include_bytes!("terminfo.bin");

/// The data of Pygments' `TerraformLexer`.
pub static TERRAFORM: &[u8] = include_bytes!("terraform.bin");

/// The data of Pygments' `UnixConfigLexer`.
pub static UNIXCONFIG: &[u8] = include_bytes!("unixconfig.bin");

/// The data of Pygments' `ValaLexer`.
pub static VALA: &[u8] = include_bytes!("vala.bin");

/// The data of Pygments' `VBScriptLexer`.
pub static VBSCRIPT: &[u8] = include_bytes!("vbscript.bin");

/// The data of Pygments' `VCTreeStatusLexer`.
pub static VCTREESTATUS: &[u8] = include_bytes!("vctreestatus.bin");
