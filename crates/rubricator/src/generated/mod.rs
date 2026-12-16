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
    kind: Kind::Whole(crate::Token::Text),
};

/// Pygments' `OutputLexer`.
pub(crate) static OUTPUT: Info = Info {
    name: "Text output",
    aliases: &["output"],
    kind: Kind::Whole(crate::Token::GenericOutput),
};

/// The patterns of Pygments' analysers, which choose among lexers
/// (always built).
pub(crate) static ANALYSERS: Data = Data::new(include_bytes!("analysers.bin"));

#[cfg(feature = "lexers-business")]
pub(crate) static ABAP_DATA: Data = Data::new(rubricator_data_1::ABAP);
/// Pygments' `ABAPLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static ABAP: Info = Info {
    name: "ABAP",
    aliases: &["abap"],
    kind: Kind::Data(&ABAP_DATA),
};

#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static ABNF_DATA: Data = Data::new(rubricator_data_2::ABNF);
/// Pygments' `AbnfLexer`.
#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static ABNF: Info = Info {
    name: "ABNF",
    aliases: &["abnf"],
    kind: Kind::Data(&ABNF_DATA),
};

#[cfg(feature = "lexers-actionscript")]
pub(crate) static ACTIONSCRIPT_DATA: Data = Data::new(rubricator_data_1::ACTIONSCRIPT);
/// Pygments' `ActionScriptLexer`.
#[cfg(feature = "lexers-actionscript")]
pub(crate) static ACTIONSCRIPT: Info = Info {
    name: "ActionScript",
    aliases: &["actionscript", "as"],
    kind: Kind::Data(&ACTIONSCRIPT_DATA),
};

#[cfg(feature = "lexers-actionscript")]
pub(crate) static ACTIONSCRIPT3_DATA: Data = Data::new(rubricator_data_1::ACTIONSCRIPT3);
/// Pygments' `ActionScript3Lexer`.
#[cfg(feature = "lexers-actionscript")]
pub(crate) static ACTIONSCRIPT3: Info = Info {
    name: "ActionScript 3",
    aliases: &["actionscript3", "as3"],
    kind: Kind::Data(&ACTIONSCRIPT3_DATA),
};

#[cfg(feature = "lexers-ada")]
pub(crate) static ADA_DATA: Data = Data::new(rubricator_data_1::ADA);
/// Pygments' `AdaLexer`.
#[cfg(feature = "lexers-ada")]
pub(crate) static ADA: Info = Info {
    name: "Ada",
    aliases: &["ada", "ada95", "ada2005"],
    kind: Kind::Data(&ADA_DATA),
};

#[cfg(feature = "lexers-archetype")]
pub(crate) static ADL_DATA: Data = Data::new(rubricator_data_1::ADL);
/// Pygments' `AdlLexer`.
#[cfg(feature = "lexers-archetype")]
pub(crate) static ADL: Info = Info {
    name: "ADL",
    aliases: &["adl"],
    kind: Kind::Data(&ADL_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static AGDA_DATA: Data = Data::new(rubricator_data_2::AGDA);
/// Pygments' `AgdaLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static AGDA: Info = Info {
    name: "Agda",
    aliases: &["agda"],
    kind: Kind::Data(&AGDA_DATA),
};

#[cfg(feature = "lexers-esoteric")]
pub(crate) static AHEUI_DATA: Data = Data::new(rubricator_data_2::AHEUI);
/// Pygments' `AheuiLexer`.
#[cfg(feature = "lexers-esoteric")]
pub(crate) static AHEUI: Info = Info {
    name: "Aheui",
    aliases: &["aheui"],
    kind: Kind::Data(&AHEUI_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static ALLOY_DATA: Data = Data::new(rubricator_data_2::ALLOY);
/// Pygments' `AlloyLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static ALLOY: Info = Info {
    name: "Alloy",
    aliases: &["alloy"],
    kind: Kind::Data(&ALLOY_DATA),
};

#[cfg(feature = "lexers-ambient")]
pub(crate) static AMBIENTTALK_DATA: Data = Data::new(rubricator_data_1::AMBIENTTALK);
/// Pygments' `AmbientTalkLexer`.
#[cfg(feature = "lexers-ambient")]
pub(crate) static AMBIENTTALK: Info = Info {
    name: "AmbientTalk",
    aliases: &["ambienttalk", "ambienttalk/2", "at"],
    kind: Kind::Data(&AMBIENTTALK_DATA),
};

#[cfg(feature = "lexers-amdgpu")]
pub(crate) static AMDGPU_DATA: Data = Data::new(rubricator_data_1::AMDGPU);
/// Pygments' `AMDGPULexer`.
#[cfg(feature = "lexers-amdgpu")]
pub(crate) static AMDGPU: Info = Info {
    name: "AMDGPU",
    aliases: &["amdgpu"],
    kind: Kind::Data(&AMDGPU_DATA),
};

#[cfg(feature = "lexers-ampl")]
pub(crate) static AMPL_DATA: Data = Data::new(rubricator_data_1::AMPL);
/// Pygments' `AmplLexer`.
#[cfg(feature = "lexers-ampl")]
pub(crate) static AMPL: Info = Info {
    name: "Ampl",
    aliases: &["ampl"],
    kind: Kind::Data(&AMPL_DATA),
};

#[cfg(feature = "lexers-soong")]
pub(crate) static ANDROIDBP_DATA: Data = Data::new(rubricator_data_4::ANDROIDBP);
/// Pygments' `SoongLexer`.
#[cfg(feature = "lexers-soong")]
pub(crate) static ANDROIDBP: Info = Info {
    name: "Soong",
    aliases: &["androidbp", "bp", "soong"],
    kind: Kind::Data(&ANDROIDBP_DATA),
};

#[cfg(feature = "lexers-apdlexer")]
pub(crate) static ANSYS_DATA: Data = Data::new(rubricator_data_1::ANSYS);
/// Pygments' `apdlexer`.
#[cfg(feature = "lexers-apdlexer")]
pub(crate) static ANSYS: Info = Info {
    name: "ANSYS parametric design language",
    aliases: &["ansys", "apdl"],
    kind: Kind::Data(&ANSYS_DATA),
};

#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_DATA: Data = Data::new(rubricator_data_4::ANTLR);
/// Pygments' `AntlrLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR: Info = Info {
    name: "ANTLR",
    aliases: &["antlr"],
    kind: Kind::Data(&ANTLR_DATA),
};

/// Pygments' `AntlrActionScriptLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_ACTIONSCRIPT: Info = Info {
    name: "ANTLR With ActionScript Target",
    aliases: &["antlr-actionscript", "antlr-as"],
    kind: Kind::Delegate {
        root: &ACTIONSCRIPT,
        language: &ANTLR,
        needle: crate::Token::Other,
        stack: &[],
    },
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
        stack: &[],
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
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `AntlrObjectiveCLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_OBJC: Info = Info {
    name: "ANTLR With ObjectiveC Target",
    aliases: &["antlr-objc"],
    kind: Kind::Delegate {
        root: &OBJECTIVE_C,
        language: &ANTLR,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `AntlrPerlLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_PERL: Info = Info {
    name: "ANTLR With Perl Target",
    aliases: &["antlr-perl"],
    kind: Kind::Delegate {
        root: &PERL,
        language: &ANTLR,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `AntlrRubyLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static ANTLR_RUBY: Info = Info {
    name: "ANTLR With Ruby Target",
    aliases: &["antlr-ruby", "antlr-rb"],
    kind: Kind::Delegate {
        root: &RUBY,
        language: &ANTLR,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-configs")]
pub(crate) static APACHECONF_DATA: Data = Data::new(rubricator_data_1::APACHECONF);
/// Pygments' `ApacheConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static APACHECONF: Info = Info {
    name: "ApacheConf",
    aliases: &["apacheconf", "aconf", "apache"],
    kind: Kind::Data(&APACHECONF_DATA),
};

#[cfg(feature = "lexers-apl")]
pub(crate) static APL_DATA: Data = Data::new(rubricator_data_1::APL);
/// Pygments' `APLLexer`.
#[cfg(feature = "lexers-apl")]
pub(crate) static APL: Info = Info {
    name: "APL",
    aliases: &["apl"],
    kind: Kind::Data(&APL_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static APPLESCRIPT_DATA: Data = Data::new(rubricator_data_4::APPLESCRIPT);
/// Pygments' `AppleScriptLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static APPLESCRIPT: Info = Info {
    name: "AppleScript",
    aliases: &["applescript"],
    kind: Kind::Data(&APPLESCRIPT_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static ARDUINO_DATA: Data = Data::new(rubricator_data_1::ARDUINO);
/// Pygments' `ArduinoLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static ARDUINO: Info = Info {
    name: "Arduino",
    aliases: &["arduino"],
    kind: Kind::Data(&ARDUINO_DATA),
};

#[cfg(feature = "lexers-arrow")]
pub(crate) static ARROW_DATA: Data = Data::new(rubricator_data_1::ARROW);
/// Pygments' `ArrowLexer`.
#[cfg(feature = "lexers-arrow")]
pub(crate) static ARROW: Info = Info {
    name: "Arrow",
    aliases: &["arrow"],
    kind: Kind::Data(&ARROW_DATA),
};

#[cfg(feature = "lexers-arturo")]
pub(crate) static ARTURO_DATA: Data = Data::new(rubricator_data_1::ARTURO);
/// Pygments' `ArturoLexer`.
#[cfg(feature = "lexers-arturo")]
pub(crate) static ARTURO: Info = Info {
    name: "Arturo",
    aliases: &["arturo", "art"],
    kind: Kind::Data(&ARTURO_DATA),
};

#[cfg(feature = "lexers-asc")]
pub(crate) static ASC_DATA: Data = Data::new(rubricator_data_1::ASC);
/// Pygments' `AscLexer`.
#[cfg(feature = "lexers-asc")]
pub(crate) static ASC: Info = Info {
    name: "ASCII armored",
    aliases: &["asc", "pem"],
    kind: Kind::Data(&ASC_DATA),
};

#[cfg(feature = "lexers-asn1")]
pub(crate) static ASN1_DATA: Data = Data::new(rubricator_data_1::ASN1);
/// Pygments' `Asn1Lexer`.
#[cfg(feature = "lexers-asn1")]
pub(crate) static ASN1: Info = Info {
    name: "ASN.1",
    aliases: &["asn1"],
    kind: Kind::Data(&ASN1_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static ASPECTJ_DATA: Data = Data::new(rubricator_data_2::ASPECTJ);
/// Pygments' `AspectJLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static ASPECTJ: Info = Info {
    name: "AspectJ",
    aliases: &["aspectj"],
    kind: Kind::Data(&ASPECTJ_DATA),
};

/// Pygments' `CSharpAspxLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static ASPX_CS: Info = Info {
    name: "aspx-cs",
    aliases: &["aspx-cs"],
    kind: Kind::Delegate {
        root: &CSHARP,
        language: &ASPX_GENERIC,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static ASPX_GENERIC_DATA: Data = Data::new(rubricator_data_2::ASPX_GENERIC);
/// Pygments' `GenericAspxLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static ASPX_GENERIC: Info = Info {
    name: "aspx-gen",
    aliases: &[],
    kind: Kind::Data(&ASPX_GENERIC_DATA),
};

/// Pygments' `VbNetAspxLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static ASPX_VB: Info = Info {
    name: "aspx-vb",
    aliases: &["aspx-vb"],
    kind: Kind::Delegate {
        root: &VB_NET,
        language: &ASPX_GENERIC,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static ASYMPTOTE_DATA: Data = Data::new(rubricator_data_2::ASYMPTOTE);
/// Pygments' `AsymptoteLexer`.
#[cfg(feature = "lexers-graphics")]
pub(crate) static ASYMPTOTE: Info = Info {
    name: "Asymptote",
    aliases: &["asymptote", "asy"],
    kind: Kind::Data(&ASYMPTOTE_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static AUGEAS_DATA: Data = Data::new(rubricator_data_1::AUGEAS);
/// Pygments' `AugeasLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static AUGEAS: Info = Info {
    name: "Augeas",
    aliases: &["augeas"],
    kind: Kind::Data(&AUGEAS_DATA),
};

#[cfg(feature = "lexers-automation")]
pub(crate) static AUTOHOTKEY_DATA: Data = Data::new(rubricator_data_1::AUTOHOTKEY);
/// Pygments' `AutohotkeyLexer`.
#[cfg(feature = "lexers-automation")]
pub(crate) static AUTOHOTKEY: Info = Info {
    name: "autohotkey",
    aliases: &["autohotkey", "ahk"],
    kind: Kind::Data(&AUTOHOTKEY_DATA),
};

#[cfg(feature = "lexers-automation")]
pub(crate) static AUTOIT_DATA: Data = Data::new(rubricator_data_1::AUTOIT);
/// Pygments' `AutoItLexer`.
#[cfg(feature = "lexers-automation")]
pub(crate) static AUTOIT: Info = Info {
    name: "AutoIt",
    aliases: &["autoit"],
    kind: Kind::Data(&AUTOIT_DATA),
};

#[cfg(feature = "lexers-textedit")]
pub(crate) static AWK_DATA: Data = Data::new(rubricator_data_4::AWK);
/// Pygments' `AwkLexer`.
#[cfg(feature = "lexers-textedit")]
pub(crate) static AWK: Info = Info {
    name: "Awk",
    aliases: &["awk", "gawk", "mawk", "nawk"],
    kind: Kind::Data(&AWK_DATA),
};

#[cfg(feature = "lexers-bare")]
pub(crate) static BARE_DATA: Data = Data::new(rubricator_data_1::BARE);
/// Pygments' `BareLexer`.
#[cfg(feature = "lexers-bare")]
pub(crate) static BARE: Info = Info {
    name: "BARE",
    aliases: &["bare"],
    kind: Kind::Data(&BARE_DATA),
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

#[cfg(any(feature = "basemake", feature = "bash", feature = "docker", feature = "lexers-configs", feature = "lexers-shell"))]
pub(crate) static BASH_DATA: Data = Data::new(include_bytes!("bash.bin"));
/// Pygments' `BashLexer`.
#[cfg(feature = "bash")]
pub(crate) static BASH: Info = Info {
    name: "Bash",
    aliases: &["bash", "sh", "ksh", "zsh", "shell", "openrc"],
    kind: Kind::Data(&BASH_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static BATCH_DATA: Data = Data::new(rubricator_data_4::BATCH);
/// Pygments' `BatchLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static BATCH: Info = Info {
    name: "Batchfile",
    aliases: &["batch", "bat", "dosbatch", "winbatch"],
    kind: Kind::Data(&BATCH_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static BBCBASIC_DATA: Data = Data::new(rubricator_data_1::BBCBASIC);
/// Pygments' `BBCBasicLexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static BBCBASIC: Info = Info {
    name: "BBC Basic",
    aliases: &["bbcbasic"],
    kind: Kind::Data(&BBCBASIC_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static BBCODE_DATA: Data = Data::new(rubricator_data_3::BBCODE);
/// Pygments' `BBCodeLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static BBCODE: Info = Info {
    name: "BBCode",
    aliases: &["bbcode"],
    kind: Kind::Data(&BBCODE_DATA),
};

#[cfg(feature = "lexers-algebra")]
pub(crate) static BC_DATA: Data = Data::new(rubricator_data_1::BC);
/// Pygments' `BCLexer`.
#[cfg(feature = "lexers-algebra")]
pub(crate) static BC: Info = Info {
    name: "BC",
    aliases: &["bc"],
    kind: Kind::Data(&BC_DATA),
};

#[cfg(feature = "lexers-bdd")]
pub(crate) static BDD_DATA: Data = Data::new(rubricator_data_1::BDD);
/// Pygments' `BddLexer`.
#[cfg(feature = "lexers-bdd")]
pub(crate) static BDD: Info = Info {
    name: "Bdd",
    aliases: &["bdd"],
    kind: Kind::Data(&BDD_DATA),
};

#[cfg(feature = "lexers-esoteric")]
pub(crate) static BEFUNGE_DATA: Data = Data::new(rubricator_data_2::BEFUNGE);
/// Pygments' `BefungeLexer`.
#[cfg(feature = "lexers-esoteric")]
pub(crate) static BEFUNGE: Info = Info {
    name: "Befunge",
    aliases: &["befunge"],
    kind: Kind::Data(&BEFUNGE_DATA),
};

#[cfg(feature = "lexers-berry")]
pub(crate) static BERRY_DATA: Data = Data::new(rubricator_data_1::BERRY);
/// Pygments' `BerryLexer`.
#[cfg(feature = "lexers-berry")]
pub(crate) static BERRY: Info = Info {
    name: "Berry",
    aliases: &["berry", "be"],
    kind: Kind::Data(&BERRY_DATA),
};

#[cfg(feature = "bibtex")]
pub(crate) static BIBTEX_DATA: Data = Data::new(include_bytes!("bibtex.bin"));
/// Pygments' `BibTeXLexer`.
#[cfg(feature = "bibtex")]
pub(crate) static BIBTEX: Info = Info {
    name: "BibTeX",
    aliases: &["bibtex", "bib"],
    kind: Kind::Data(&BIBTEX_DATA),
};

#[cfg(feature = "lexers-bitbake")]
pub(crate) static BITBAKE_DATA: Data = Data::new(rubricator_data_1::BITBAKE);
/// Pygments' `BitBakeLexer`.
#[cfg(feature = "lexers-bitbake")]
pub(crate) static BITBAKE: Info = Info {
    name: "BitBake",
    aliases: &["bitbake"],
    kind: Kind::Data(&BITBAKE_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static BLITZBASIC_DATA: Data = Data::new(rubricator_data_1::BLITZBASIC);
/// Pygments' `BlitzBasicLexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static BLITZBASIC: Info = Info {
    name: "BlitzBasic",
    aliases: &["blitzbasic", "b3d", "bplus"],
    kind: Kind::Data(&BLITZBASIC_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static BLITZMAX_DATA: Data = Data::new(rubricator_data_1::BLITZMAX);
/// Pygments' `BlitzMaxLexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static BLITZMAX: Info = Info {
    name: "BlitzMax",
    aliases: &["blitzmax", "bmax"],
    kind: Kind::Data(&BLITZMAX_DATA),
};

#[cfg(feature = "lexers-blueprint")]
pub(crate) static BLUEPRINT_DATA: Data = Data::new(rubricator_data_1::BLUEPRINT);
/// Pygments' `BlueprintLexer`.
#[cfg(feature = "lexers-blueprint")]
pub(crate) static BLUEPRINT: Info = Info {
    name: "Blueprint",
    aliases: &["blueprint"],
    kind: Kind::Data(&BLUEPRINT_DATA),
};

#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static BNF_DATA: Data = Data::new(rubricator_data_2::BNF);
/// Pygments' `BnfLexer`.
#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static BNF: Info = Info {
    name: "BNF",
    aliases: &["bnf"],
    kind: Kind::Data(&BNF_DATA),
};

#[cfg(feature = "lexers-boa")]
pub(crate) static BOA_DATA: Data = Data::new(rubricator_data_1::BOA);
/// Pygments' `BoaLexer`.
#[cfg(feature = "lexers-boa")]
pub(crate) static BOA: Info = Info {
    name: "Boa",
    aliases: &["boa"],
    kind: Kind::Data(&BOA_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static BOO_DATA: Data = Data::new(rubricator_data_2::BOO);
/// Pygments' `BooLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static BOO: Info = Info {
    name: "Boo",
    aliases: &["boo"],
    kind: Kind::Data(&BOO_DATA),
};

#[cfg(feature = "lexers-verification")]
pub(crate) static BOOGIE_DATA: Data = Data::new(rubricator_data_4::BOOGIE);
/// Pygments' `BoogieLexer`.
#[cfg(feature = "lexers-verification")]
pub(crate) static BOOGIE: Info = Info {
    name: "Boogie",
    aliases: &["boogie"],
    kind: Kind::Data(&BOOGIE_DATA),
};

#[cfg(feature = "lexers-bqn")]
pub(crate) static BQN_DATA: Data = Data::new(rubricator_data_1::BQN);
/// Pygments' `BQNLexer`.
#[cfg(feature = "lexers-bqn")]
pub(crate) static BQN: Info = Info {
    name: "BQN",
    aliases: &["bqn"],
    kind: Kind::Data(&BQN_DATA),
};

#[cfg(feature = "lexers-esoteric")]
pub(crate) static BRAINFUCK_DATA: Data = Data::new(rubricator_data_2::BRAINFUCK);
/// Pygments' `BrainfuckLexer`.
#[cfg(feature = "lexers-esoteric")]
pub(crate) static BRAINFUCK: Info = Info {
    name: "Brainfuck",
    aliases: &["brainfuck", "bf"],
    kind: Kind::Data(&BRAINFUCK_DATA),
};

#[cfg(feature = "lexers-bibtex")]
pub(crate) static BST_DATA: Data = Data::new(rubricator_data_1::BST);
/// Pygments' `BSTLexer`.
#[cfg(feature = "lexers-bibtex")]
pub(crate) static BST: Info = Info {
    name: "BST",
    aliases: &["bst", "bst-pybtex"],
    kind: Kind::Data(&BST_DATA),
};

#[cfg(feature = "lexers-modeling")]
pub(crate) static BUGS_DATA: Data = Data::new(rubricator_data_3::BUGS);
/// Pygments' `BugsLexer`.
#[cfg(feature = "lexers-modeling")]
pub(crate) static BUGS: Info = Info {
    name: "BUGS",
    aliases: &["bugs", "winbugs", "openbugs"],
    kind: Kind::Data(&BUGS_DATA),
};

#[cfg(any(feature = "c", feature = "lexers-asm", feature = "lexers-c_like"))]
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
        stack: &[],
    },
};

#[cfg(feature = "lexers-asm")]
pub(crate) static CA65_DATA: Data = Data::new(rubricator_data_1::CA65);
/// Pygments' `Ca65Lexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static CA65: Info = Info {
    name: "ca65 assembler",
    aliases: &["ca65"],
    kind: Kind::Data(&CA65_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static CADDYFILE_DATA: Data = Data::new(rubricator_data_1::CADDYFILE);
/// Pygments' `CaddyfileLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static CADDYFILE: Info = Info {
    name: "Caddyfile",
    aliases: &["caddyfile", "caddy"],
    kind: Kind::Data(&CADDYFILE_DATA),
};

#[cfg(feature = "lexers-archetype")]
pub(crate) static CADL_DATA: Data = Data::new(rubricator_data_1::CADL);
/// Pygments' `CadlLexer`.
#[cfg(feature = "lexers-archetype")]
pub(crate) static CADL: Info = Info {
    name: "cADL",
    aliases: &["cadl"],
    kind: Kind::Data(&CADL_DATA),
};

#[cfg(feature = "lexers-esoteric")]
pub(crate) static CAMKES_DATA: Data = Data::new(rubricator_data_2::CAMKES);
/// Pygments' `CAmkESLexer`.
#[cfg(feature = "lexers-esoteric")]
pub(crate) static CAMKES: Info = Info {
    name: "CAmkES",
    aliases: &["camkes", "idl4"],
    kind: Kind::Data(&CAMKES_DATA),
};

#[cfg(feature = "lexers-esoteric")]
pub(crate) static CAPDL_DATA: Data = Data::new(rubricator_data_2::CAPDL);
/// Pygments' `CapDLLexer`.
#[cfg(feature = "lexers-esoteric")]
pub(crate) static CAPDL: Info = Info {
    name: "CapDL",
    aliases: &["capdl"],
    kind: Kind::Data(&CAPDL_DATA),
};

#[cfg(feature = "lexers-capnproto")]
pub(crate) static CAPNP_DATA: Data = Data::new(rubricator_data_1::CAPNP);
/// Pygments' `CapnProtoLexer`.
#[cfg(feature = "lexers-capnproto")]
pub(crate) static CAPNP: Info = Info {
    name: "Cap'n Proto",
    aliases: &["capnp"],
    kind: Kind::Data(&CAPNP_DATA),
};

#[cfg(feature = "lexers-carbon")]
pub(crate) static CARBON_DATA: Data = Data::new(rubricator_data_1::CARBON);
/// Pygments' `CarbonLexer`.
#[cfg(feature = "lexers-carbon")]
pub(crate) static CARBON: Info = Info {
    name: "Carbon",
    aliases: &["carbon"],
    kind: Kind::Data(&CARBON_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static CBMBAS_DATA: Data = Data::new(rubricator_data_1::CBMBAS);
/// Pygments' `CbmBasicV2Lexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static CBMBAS: Info = Info {
    name: "CBM BASIC V2",
    aliases: &["cbmbas"],
    kind: Kind::Data(&CBMBAS_DATA),
};

#[cfg(feature = "lexers-cddl")]
pub(crate) static CDDL_DATA: Data = Data::new(rubricator_data_1::CDDL);
/// Pygments' `CddlLexer`.
#[cfg(feature = "lexers-cddl")]
pub(crate) static CDDL: Info = Info {
    name: "CDDL",
    aliases: &["cddl"],
    kind: Kind::Data(&CDDL_DATA),
};

#[cfg(feature = "lexers-cel")]
pub(crate) static CEL_DATA: Data = Data::new(rubricator_data_1::CEL);
/// Pygments' `CELLexer`.
#[cfg(feature = "lexers-cel")]
pub(crate) static CEL: Info = Info {
    name: "CEL",
    aliases: &["cel"],
    kind: Kind::Data(&CEL_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static CEYLON_DATA: Data = Data::new(rubricator_data_2::CEYLON);
/// Pygments' `CeylonLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static CEYLON: Info = Info {
    name: "Ceylon",
    aliases: &["ceylon"],
    kind: Kind::Data(&CEYLON_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static CF_DATA: Data = Data::new(rubricator_data_4::CF);
/// Pygments' `ColdfusionMarkupLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CF: Info = Info {
    name: "Coldfusion",
    aliases: &["cf"],
    kind: Kind::Data(&CF_DATA),
};

/// Pygments' `ColdfusionCFCLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CFC: Info = Info {
    name: "Coldfusion CFC",
    aliases: &["cfc"],
    kind: Kind::Delegate {
        root: &CFM,
        language: &CFS,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-configs")]
pub(crate) static CFENGINE3_DATA: Data = Data::new(rubricator_data_1::CFENGINE3);
/// Pygments' `Cfengine3Lexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static CFENGINE3: Info = Info {
    name: "CFEngine3",
    aliases: &["cfengine3", "cf3"],
    kind: Kind::Data(&CFENGINE3_DATA),
};

/// Pygments' `ColdfusionHtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CFM: Info = Info {
    name: "Coldfusion HTML",
    aliases: &["cfm"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &CF,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-templates")]
pub(crate) static CFS_DATA: Data = Data::new(rubricator_data_4::CFS);
/// Pygments' `ColdfusionLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CFS: Info = Info {
    name: "cfstatement",
    aliases: &["cfs"],
    kind: Kind::Data(&CFS_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static CHAISCRIPT_DATA: Data = Data::new(rubricator_data_4::CHAISCRIPT);
/// Pygments' `ChaiscriptLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static CHAISCRIPT: Info = Info {
    name: "ChaiScript",
    aliases: &["chaiscript", "chai"],
    kind: Kind::Data(&CHAISCRIPT_DATA),
};

#[cfg(feature = "lexers-chapel")]
pub(crate) static CHAPEL_DATA: Data = Data::new(rubricator_data_1::CHAPEL);
/// Pygments' `ChapelLexer`.
#[cfg(feature = "lexers-chapel")]
pub(crate) static CHAPEL: Info = Info {
    name: "Chapel",
    aliases: &["chapel", "chpl"],
    kind: Kind::Data(&CHAPEL_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static CHARMCI_DATA: Data = Data::new(rubricator_data_1::CHARMCI);
/// Pygments' `CharmciLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static CHARMCI: Info = Info {
    name: "Charmci",
    aliases: &["charmci"],
    kind: Kind::Data(&CHARMCI_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static CHEETAH_DATA: Data = Data::new(rubricator_data_4::CHEETAH);
/// Pygments' `CheetahLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CHEETAH: Info = Info {
    name: "Cheetah",
    aliases: &["cheetah", "spitfire"],
    kind: Kind::Data(&CHEETAH_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static CHEETAH_PYTHON_DATA: Data = Data::new(rubricator_data_4::CHEETAH_PYTHON);
/// Pygments' `CheetahPythonLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CHEETAH_PYTHON: Info = Info {
    name: "CheetahPythonLexer",
    aliases: &[],
    kind: Kind::Remapped {
        lexer: &PYTHON,
        data: &CHEETAH_PYTHON_DATA,
    },
};

#[cfg(feature = "lexers-webmisc")]
pub(crate) static CIRRU_DATA: Data = Data::new(rubricator_data_4::CIRRU);
/// Pygments' `CirruLexer`.
#[cfg(feature = "lexers-webmisc")]
pub(crate) static CIRRU: Info = Info {
    name: "Cirru",
    aliases: &["cirru"],
    kind: Kind::Data(&CIRRU_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static CLAY_DATA: Data = Data::new(rubricator_data_1::CLAY);
/// Pygments' `ClayLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static CLAY: Info = Info {
    name: "Clay",
    aliases: &["clay"],
    kind: Kind::Data(&CLAY_DATA),
};

#[cfg(feature = "lexers-clean")]
pub(crate) static CLEAN_DATA: Data = Data::new(rubricator_data_1::CLEAN);
/// Pygments' `CleanLexer`.
#[cfg(feature = "lexers-clean")]
pub(crate) static CLEAN: Info = Info {
    name: "Clean",
    aliases: &["clean"],
    kind: Kind::Data(&CLEAN_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static CLOJURE_DATA: Data = Data::new(rubricator_data_2::CLOJURE);
/// Pygments' `ClojureLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static CLOJURE: Info = Info {
    name: "Clojure",
    aliases: &["clojure", "clj"],
    kind: Kind::Data(&CLOJURE_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static CLOJURESCRIPT_DATA: Data = Data::new(rubricator_data_2::CLOJURESCRIPT);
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
pub(crate) static COBOL_DATA: Data = Data::new(rubricator_data_1::COBOL);
/// Pygments' `CobolLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static COBOL: Info = Info {
    name: "COBOL",
    aliases: &["cobol"],
    kind: Kind::Data(&COBOL_DATA),
};

#[cfg(feature = "lexers-business")]
pub(crate) static COBOLFREE_DATA: Data = Data::new(rubricator_data_1::COBOLFREE);
/// Pygments' `CobolFreeformatLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static COBOLFREE: Info = Info {
    name: "COBOLFree",
    aliases: &["cobolfree"],
    kind: Kind::Data(&COBOLFREE_DATA),
};

#[cfg(feature = "lexers-codeql")]
pub(crate) static CODEQL_DATA: Data = Data::new(rubricator_data_1::CODEQL);
/// Pygments' `CodeQLLexer`.
#[cfg(feature = "lexers-codeql")]
pub(crate) static CODEQL: Info = Info {
    name: "CodeQL",
    aliases: &["codeql", "ql"],
    kind: Kind::Data(&CODEQL_DATA),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static COFFEESCRIPT_DATA: Data = Data::new(rubricator_data_2::COFFEESCRIPT);
/// Pygments' `CoffeeScriptLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static COFFEESCRIPT: Info = Info {
    name: "CoffeeScript",
    aliases: &["coffeescript", "coffee-script", "coffee"],
    kind: Kind::Data(&COFFEESCRIPT_DATA),
};

#[cfg(feature = "lexers-comal")]
pub(crate) static COMAL_DATA: Data = Data::new(rubricator_data_1::COMAL);
/// Pygments' `Comal80Lexer`.
#[cfg(feature = "lexers-comal")]
pub(crate) static COMAL: Info = Info {
    name: "COMAL-80",
    aliases: &["comal", "comal80"],
    kind: Kind::Data(&COMAL_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static COMMON_LISP_DATA: Data = Data::new(rubricator_data_3::COMMON_LISP);
/// Pygments' `CommonLispLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static COMMON_LISP: Info = Info {
    name: "Common Lisp",
    aliases: &["common-lisp", "cl", "lisp"],
    kind: Kind::Data(&COMMON_LISP_DATA),
};

#[cfg(feature = "lexers-oberon")]
pub(crate) static COMPONENTPASCAL_DATA: Data = Data::new(rubricator_data_3::COMPONENTPASCAL);
/// Pygments' `ComponentPascalLexer`.
#[cfg(feature = "lexers-oberon")]
pub(crate) static COMPONENTPASCAL: Info = Info {
    name: "Component Pascal",
    aliases: &["componentpascal", "cp"],
    kind: Kind::Data(&COMPONENTPASCAL_DATA),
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
pub(crate) static COQ_DATA: Data = Data::new(rubricator_data_4::COQ);
/// Pygments' `RocqLexer`.
#[cfg(feature = "lexers-theorem")]
pub(crate) static COQ: Info = Info {
    name: "Rocq Prover",
    aliases: &["coq", "rocq", "rocq-prover"],
    kind: Kind::Data(&COQ_DATA),
};

#[cfg(feature = "lexers-cplint")]
pub(crate) static CPLINT_DATA: Data = Data::new(rubricator_data_1::CPLINT);
/// Pygments' `CplintLexer`.
#[cfg(feature = "lexers-cplint")]
pub(crate) static CPLINT: Info = Info {
    name: "cplint",
    aliases: &["cplint"],
    kind: Kind::Data(&CPLINT_DATA),
};

#[cfg(any(feature = "cpp", feature = "lexers-asm", feature = "lexers-c_like", feature = "lexers-freefem", feature = "lexers-parsers"))]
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
        stack: &[],
    },
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static CPSA_DATA: Data = Data::new(rubricator_data_3::CPSA);
/// Pygments' `CPSALexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static CPSA: Info = Info {
    name: "CPSA",
    aliases: &["cpsa"],
    kind: Kind::Data(&CPSA_DATA),
};

#[cfg(feature = "lexers-crystal")]
pub(crate) static CR_DATA: Data = Data::new(rubricator_data_1::CR);
/// Pygments' `CrystalLexer`.
#[cfg(feature = "lexers-crystal")]
pub(crate) static CR: Info = Info {
    name: "Crystal",
    aliases: &["cr", "crystal"],
    kind: Kind::Data(&CR_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static CRMSH_DATA: Data = Data::new(rubricator_data_2::CRMSH);
/// Pygments' `CrmshLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static CRMSH: Info = Info {
    name: "Crmsh",
    aliases: &["crmsh", "pcmk"],
    kind: Kind::Data(&CRMSH_DATA),
};

#[cfg(feature = "lexers-d")]
pub(crate) static CROC_DATA: Data = Data::new(rubricator_data_2::CROC);
/// Pygments' `CrocLexer`.
#[cfg(feature = "lexers-d")]
pub(crate) static CROC: Info = Info {
    name: "Croc",
    aliases: &["croc"],
    kind: Kind::Data(&CROC_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static CRYPTOL_DATA: Data = Data::new(rubricator_data_2::CRYPTOL);
/// Pygments' `CryptolLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static CRYPTOL: Info = Info {
    name: "Cryptol",
    aliases: &["cryptol", "cry"],
    kind: Kind::Data(&CRYPTOL_DATA),
};

#[cfg(any(feature = "csharp", feature = "lexers-dotnet"))]
pub(crate) static CSHARP_DATA: Data = Data::new(include_bytes!("csharp.bin"));
/// Pygments' `CSharpLexer`.
#[cfg(feature = "csharp")]
pub(crate) static CSHARP: Info = Info {
    name: "C#",
    aliases: &["csharp", "c#", "cs"],
    kind: Kind::Data(&CSHARP_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static CSHARP_UNICODELEVEL_FULL_DATA: Data = Data::new(rubricator_data_2::CSHARP_UNICODELEVEL_FULL);
/// Pygments' `CSharpLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static CSHARP_UNICODELEVEL_FULL: Info = Info {
    name: "C#",
    aliases: &["csharp", "c#", "cs"],
    kind: Kind::Data(&CSHARP_UNICODELEVEL_FULL_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static CSHARP_UNICODELEVEL_NONE_DATA: Data = Data::new(rubricator_data_2::CSHARP_UNICODELEVEL_NONE);
/// Pygments' `CSharpLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static CSHARP_UNICODELEVEL_NONE: Info = Info {
    name: "C#",
    aliases: &["csharp", "c#", "cs"],
    kind: Kind::Data(&CSHARP_UNICODELEVEL_NONE_DATA),
};

#[cfg(feature = "lexers-csound")]
pub(crate) static CSOUND_DATA: Data = Data::new(rubricator_data_1::CSOUND);
/// Pygments' `CsoundOrchestraLexer`.
#[cfg(feature = "lexers-csound")]
pub(crate) static CSOUND: Info = Info {
    name: "Csound Orchestra",
    aliases: &["csound", "csound-orc"],
    kind: Kind::Data(&CSOUND_DATA),
};

#[cfg(feature = "lexers-csound")]
pub(crate) static CSOUND_DOCUMENT_DATA: Data = Data::new(rubricator_data_1::CSOUND_DOCUMENT);
/// Pygments' `CsoundDocumentLexer`.
#[cfg(feature = "lexers-csound")]
pub(crate) static CSOUND_DOCUMENT: Info = Info {
    name: "Csound Document",
    aliases: &["csound-document", "csound-csd"],
    kind: Kind::Data(&CSOUND_DOCUMENT_DATA),
};

#[cfg(feature = "lexers-csound")]
pub(crate) static CSOUND_SCORE_DATA: Data = Data::new(rubricator_data_1::CSOUND_SCORE);
/// Pygments' `CsoundScoreLexer`.
#[cfg(feature = "lexers-csound")]
pub(crate) static CSOUND_SCORE: Info = Info {
    name: "Csound Score",
    aliases: &["csound-score", "csound-sco"],
    kind: Kind::Data(&CSOUND_SCORE_DATA),
};

#[cfg(any(feature = "css", feature = "html", feature = "lexers-html", feature = "lexers-markup", feature = "lexers-modeling", feature = "lexers-webmisc"))]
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
        stack: &[],
    },
};

/// Pygments' `CssGenshiLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CSS_GENSHITEXT: Info = Info {
    name: "CSS+Genshi Text",
    aliases: &["css+genshitext", "css+genshi"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &GENSHITEXT,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `LassoCssLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CSS_LASSO: Info = Info {
    name: "CSS+Lasso",
    aliases: &["css+lasso"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &LASSO,
        needle: crate::Token::Other,
        stack: &["root", "delimiters"],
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
        stack: &[],
    },
};

/// Pygments' `MozPreprocCssLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static CSS_MOZPREPROC: Info = Info {
    name: "CSS+mozpreproc",
    aliases: &["css+mozpreproc"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &MOZPERCENTPREPROC,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `MyghtyCssLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CSS_MYGHTY: Info = Info {
    name: "CSS+Myghty",
    aliases: &["css+myghty"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &MYGHTY,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `CssErbLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CSS_RUBY: Info = Info {
    name: "CSS+Ruby",
    aliases: &["css+ruby", "css+erb"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &ERB,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `CssSmartyLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static CSS_SMARTY: Info = Info {
    name: "CSS+Smarty",
    aliases: &["css+smarty"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &SMARTY,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `CSSUL4Lexer`.
#[cfg(feature = "lexers-ul4")]
pub(crate) static CSS_UL4: Info = Info {
    name: "CSS+UL4",
    aliases: &["css+ul4"],
    kind: Kind::Delegate {
        root: &CSS,
        language: &UL4,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static CUDA_DATA: Data = Data::new(rubricator_data_1::CUDA);
/// Pygments' `CudaLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static CUDA: Info = Info {
    name: "CUDA",
    aliases: &["cuda", "cu"],
    kind: Kind::Data(&CUDA_DATA),
};

#[cfg(feature = "lexers-graph")]
pub(crate) static CYPHER_DATA: Data = Data::new(rubricator_data_2::CYPHER);
/// Pygments' `CypherLexer`.
#[cfg(feature = "lexers-graph")]
pub(crate) static CYPHER: Info = Info {
    name: "Cypher",
    aliases: &["cypher"],
    kind: Kind::Data(&CYPHER_DATA),
};

#[cfg(feature = "lexers-python")]
pub(crate) static CYTHON_DATA: Data = Data::new(rubricator_data_4::CYTHON);
/// Pygments' `CythonLexer`.
#[cfg(feature = "lexers-python")]
pub(crate) static CYTHON: Info = Info {
    name: "Cython",
    aliases: &["cython", "pyx", "pyrex"],
    kind: Kind::Data(&CYTHON_DATA),
};

#[cfg(any(feature = "lexers-d", feature = "lexers-parsers"))]
pub(crate) static D_DATA: Data = Data::new(rubricator_data_2::D);
/// Pygments' `DLexer`.
#[cfg(feature = "lexers-d")]
pub(crate) static D: Info = Info {
    name: "D",
    aliases: &["d"],
    kind: Kind::Data(&D_DATA),
};

/// Pygments' `DObjdumpLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static D_OBJDUMP: Info = Info {
    name: "d-objdump",
    aliases: &["d-objdump"],
    kind: Kind::Delegate {
        root: &D,
        language: &OBJDUMP,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "dart")]
pub(crate) static DART_DATA: Data = Data::new(include_bytes!("dart.bin"));
/// Pygments' `DartLexer`.
#[cfg(feature = "dart")]
pub(crate) static DART: Info = Info {
    name: "Dart",
    aliases: &["dart"],
    kind: Kind::Data(&DART_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static DASM16_DATA: Data = Data::new(rubricator_data_1::DASM16);
/// Pygments' `Dasm16Lexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static DASM16: Info = Info {
    name: "DASM16",
    aliases: &["dasm16"],
    kind: Kind::Data(&DASM16_DATA),
};

#[cfg(feature = "lexers-dax")]
pub(crate) static DAX_DATA: Data = Data::new(rubricator_data_2::DAX);
/// Pygments' `DaxLexer`.
#[cfg(feature = "lexers-dax")]
pub(crate) static DAX: Info = Info {
    name: "Dax",
    aliases: &["dax"],
    kind: Kind::Data(&DAX_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static DEBCONTROL_DATA: Data = Data::new(rubricator_data_2::DEBCONTROL);
/// Pygments' `DebianControlLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static DEBCONTROL: Info = Info {
    name: "Debian Control file",
    aliases: &["debcontrol", "control"],
    kind: Kind::Data(&DEBCONTROL_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static DEBIAN_SOURCES_DATA: Data = Data::new(rubricator_data_2::DEBIAN_SOURCES);
/// Pygments' `DebianSourcesLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static DEBIAN_SOURCES: Info = Info {
    name: "Debian Sources file",
    aliases: &["debian.sources"],
    kind: Kind::Data(&DEBIAN_SOURCES_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static DEBSOURCES_DATA: Data = Data::new(rubricator_data_2::DEBSOURCES);
/// Pygments' `SourcesListLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static DEBSOURCES: Info = Info {
    name: "Debian Sourcelist",
    aliases: &["debsources", "sourceslist", "sources.list"],
    kind: Kind::Data(&DEBSOURCES_DATA),
};

#[cfg(feature = "lexers-pascal")]
pub(crate) static DELPHI_DATA: Data = Data::new(rubricator_data_4::DELPHI);
/// Pygments' `DelphiLexer`.
#[cfg(feature = "lexers-pascal")]
pub(crate) static DELPHI: Info = Info {
    name: "Delphi",
    aliases: &["delphi", "pas", "pascal", "objectpascal"],
    kind: Kind::Native(crate::custom::pascal::delphi),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static DESKTOP_DATA: Data = Data::new(rubricator_data_1::DESKTOP);
/// Pygments' `DesktopLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static DESKTOP: Info = Info {
    name: "Desktop file",
    aliases: &["desktop"],
    kind: Kind::Data(&DESKTOP_DATA),
};

#[cfg(feature = "lexers-devicetree")]
pub(crate) static DEVICETREE_DATA: Data = Data::new(rubricator_data_2::DEVICETREE);
/// Pygments' `DevicetreeLexer`.
#[cfg(feature = "lexers-devicetree")]
pub(crate) static DEVICETREE: Info = Info {
    name: "Devicetree",
    aliases: &["devicetree", "dts"],
    kind: Kind::Data(&DEVICETREE_DATA),
};

#[cfg(feature = "lexers-python")]
pub(crate) static DG_DATA: Data = Data::new(rubricator_data_4::DG);
/// Pygments' `DgLexer`.
#[cfg(feature = "lexers-python")]
pub(crate) static DG: Info = Info {
    name: "dg",
    aliases: &["dg"],
    kind: Kind::Data(&DG_DATA),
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

#[cfg(any(feature = "docker", feature = "lexers-configs"))]
pub(crate) static DOCKER_DATA: Data = Data::new(include_bytes!("docker.bin"));
/// Pygments' `DockerLexer`.
#[cfg(feature = "docker")]
pub(crate) static DOCKER: Info = Info {
    name: "Docker",
    aliases: &["docker", "dockerfile"],
    kind: Kind::Data(&DOCKER_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static DOSCON_DATA: Data = Data::new(rubricator_data_4::DOSCON);
/// Pygments' `MSDOSSessionLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static DOSCON: Info = Info {
    name: "MSDOS Session",
    aliases: &["doscon"],
    kind: Kind::Native(crate::custom::sessions::doscon),
};

#[cfg(feature = "lexers-diff")]
pub(crate) static DPATCH_DATA: Data = Data::new(rubricator_data_2::DPATCH);
/// Pygments' `DarcsPatchLexer`.
#[cfg(feature = "lexers-diff")]
pub(crate) static DPATCH: Info = Info {
    name: "Darcs Patch",
    aliases: &["dpatch"],
    kind: Kind::Data(&DPATCH_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static DTD_DATA: Data = Data::new(rubricator_data_2::DTD);
/// Pygments' `DtdLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static DTD: Info = Info {
    name: "DTD",
    aliases: &["dtd"],
    kind: Kind::Data(&DTD_DATA),
};

#[cfg(feature = "lexers-webmisc")]
pub(crate) static DUEL_DATA: Data = Data::new(rubricator_data_4::DUEL);
/// Pygments' `DuelLexer`.
#[cfg(feature = "lexers-webmisc")]
pub(crate) static DUEL: Info = Info {
    name: "Duel",
    aliases: &["duel", "jbst", "jsonml+bst"],
    kind: Kind::Data(&DUEL_DATA),
};

#[cfg(feature = "lexers-dylan")]
pub(crate) static DYLAN_DATA: Data = Data::new(rubricator_data_2::DYLAN);
/// Pygments' `DylanLexer`.
#[cfg(feature = "lexers-dylan")]
pub(crate) static DYLAN: Info = Info {
    name: "Dylan",
    aliases: &["dylan"],
    kind: Kind::Data(&DYLAN_DATA),
};

#[cfg(feature = "lexers-dylan")]
pub(crate) static DYLAN_CONSOLE_DATA: Data = Data::new(rubricator_data_2::DYLAN_CONSOLE);
/// Pygments' `DylanConsoleLexer`.
#[cfg(feature = "lexers-dylan")]
pub(crate) static DYLAN_CONSOLE: Info = Info {
    name: "Dylan session",
    aliases: &["dylan-console", "dylan-repl"],
    kind: Kind::Native(crate::custom::sessions::dylan_console),
};

#[cfg(feature = "lexers-dylan")]
pub(crate) static DYLAN_LID_DATA: Data = Data::new(rubricator_data_2::DYLAN_LID);
/// Pygments' `DylanLidLexer`.
#[cfg(feature = "lexers-dylan")]
pub(crate) static DYLAN_LID: Info = Info {
    name: "DylanLID",
    aliases: &["dylan-lid", "lid"],
    kind: Kind::Data(&DYLAN_LID_DATA),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static EARL_GREY_DATA: Data = Data::new(rubricator_data_2::EARL_GREY);
/// Pygments' `EarlGreyLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static EARL_GREY: Info = Info {
    name: "Earl Grey",
    aliases: &["earl-grey", "earlgrey", "eg"],
    kind: Kind::Data(&EARL_GREY_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static EASYTRIEVE_DATA: Data = Data::new(rubricator_data_4::EASYTRIEVE);
/// Pygments' `EasytrieveLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static EASYTRIEVE: Info = Info {
    name: "Easytrieve",
    aliases: &["easytrieve"],
    kind: Kind::Data(&EASYTRIEVE_DATA),
};

#[cfg(feature = "lexers-parsers")]
pub(crate) static EBNF_DATA: Data = Data::new(rubricator_data_4::EBNF);
/// Pygments' `EbnfLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static EBNF: Info = Info {
    name: "EBNF",
    aliases: &["ebnf"],
    kind: Kind::Data(&EBNF_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static EC_DATA: Data = Data::new(rubricator_data_1::EC);
/// Pygments' `ECLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static EC: Info = Info {
    name: "eC",
    aliases: &["ec"],
    kind: Kind::Data(&EC_DATA),
};

#[cfg(feature = "lexers-ecl")]
pub(crate) static ECL_DATA: Data = Data::new(rubricator_data_2::ECL);
/// Pygments' `ECLLexer`.
#[cfg(feature = "lexers-ecl")]
pub(crate) static ECL: Info = Info {
    name: "ECL",
    aliases: &["ecl"],
    kind: Kind::Data(&ECL_DATA),
};

#[cfg(feature = "lexers-eiffel")]
pub(crate) static EIFFEL_DATA: Data = Data::new(rubricator_data_2::EIFFEL);
/// Pygments' `EiffelLexer`.
#[cfg(feature = "lexers-eiffel")]
pub(crate) static EIFFEL: Info = Info {
    name: "Eiffel",
    aliases: &["eiffel"],
    kind: Kind::Data(&EIFFEL_DATA),
};

#[cfg(feature = "lexers-erlang")]
pub(crate) static ELIXIR_DATA: Data = Data::new(rubricator_data_2::ELIXIR);
/// Pygments' `ElixirLexer`.
#[cfg(feature = "lexers-erlang")]
pub(crate) static ELIXIR: Info = Info {
    name: "Elixir",
    aliases: &["elixir", "ex", "exs"],
    kind: Kind::Data(&ELIXIR_DATA),
};

#[cfg(feature = "lexers-elm")]
pub(crate) static ELM_DATA: Data = Data::new(rubricator_data_2::ELM);
/// Pygments' `ElmLexer`.
#[cfg(feature = "lexers-elm")]
pub(crate) static ELM: Info = Info {
    name: "Elm",
    aliases: &["elm"],
    kind: Kind::Data(&ELM_DATA),
};

#[cfg(feature = "lexers-elpi")]
pub(crate) static ELPI_DATA: Data = Data::new(rubricator_data_2::ELPI);
/// Pygments' `ElpiLexer`.
#[cfg(feature = "lexers-elpi")]
pub(crate) static ELPI: Info = Info {
    name: "Elpi",
    aliases: &["elpi"],
    kind: Kind::Data(&ELPI_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static EMACS_LISP_DATA: Data = Data::new(rubricator_data_3::EMACS_LISP);
/// Pygments' `EmacsLispLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static EMACS_LISP: Info = Info {
    name: "EmacsLisp",
    aliases: &["emacs-lisp", "elisp", "emacs"],
    kind: Kind::Data(&EMACS_LISP_DATA),
};

/// Pygments' `EmailLexer`.
#[cfg(feature = "lexers-email")]
pub(crate) static EMAIL: Info = Info {
    name: "E-mail",
    aliases: &["email", "eml"],
    kind: Kind::Delegate {
        root: &EMAIL_HEADER,
        language: &MIME,
        needle: crate::Token::Comment,
        stack: &[],
    },
};

#[cfg(feature = "lexers-email")]
pub(crate) static EMAIL_HEADER_DATA: Data = Data::new(rubricator_data_2::EMAIL_HEADER);
/// Pygments' `EmailHeaderLexer`.
#[cfg(feature = "lexers-email")]
pub(crate) static EMAIL_HEADER: Info = Info {
    name: "EmailHeaderLexer",
    aliases: &[],
    kind: Kind::Data(&EMAIL_HEADER_DATA),
};

/// Pygments' `ErbLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static ERB: Info = Info {
    name: "ERB",
    aliases: &["erb"],
    kind: Kind::Native(crate::custom::templates::erb),
};

#[cfg(feature = "lexers-erlang")]
pub(crate) static ERL_DATA: Data = Data::new(rubricator_data_2::ERL);
/// Pygments' `ErlangShellLexer`.
#[cfg(feature = "lexers-erlang")]
pub(crate) static ERL: Info = Info {
    name: "Erlang erl session",
    aliases: &["erl"],
    kind: Kind::Native(crate::custom::sessions::erl),
};

#[cfg(feature = "lexers-erlang")]
pub(crate) static ERLANG_DATA: Data = Data::new(rubricator_data_2::ERLANG);
/// Pygments' `ErlangLexer`.
#[cfg(feature = "lexers-erlang")]
pub(crate) static ERLANG: Info = Info {
    name: "Erlang",
    aliases: &["erlang"],
    kind: Kind::Data(&ERLANG_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static EVOQUE_DATA: Data = Data::new(rubricator_data_4::EVOQUE);
/// Pygments' `EvoqueLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static EVOQUE: Info = Info {
    name: "Evoque",
    aliases: &["evoque"],
    kind: Kind::Data(&EVOQUE_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static EXECLINE_DATA: Data = Data::new(rubricator_data_4::EXECLINE);
/// Pygments' `ExeclineLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static EXECLINE: Info = Info {
    name: "execline",
    aliases: &["execline"],
    kind: Kind::Data(&EXECLINE_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static EXTEMPORE_DATA: Data = Data::new(rubricator_data_3::EXTEMPORE);
/// Pygments' `XtlangLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static EXTEMPORE: Info = Info {
    name: "xtlang",
    aliases: &["extempore"],
    kind: Kind::Data(&EXTEMPORE_DATA),
};

#[cfg(feature = "lexers-ezhil")]
pub(crate) static EZHIL_DATA: Data = Data::new(rubricator_data_2::EZHIL);
/// Pygments' `EzhilLexer`.
#[cfg(feature = "lexers-ezhil")]
pub(crate) static EZHIL: Info = Info {
    name: "Ezhil",
    aliases: &["ezhil"],
    kind: Kind::Data(&EZHIL_DATA),
};

#[cfg(feature = "lexers-factor")]
pub(crate) static FACTOR_DATA: Data = Data::new(rubricator_data_2::FACTOR);
/// Pygments' `FactorLexer`.
#[cfg(feature = "lexers-factor")]
pub(crate) static FACTOR: Info = Info {
    name: "Factor",
    aliases: &["factor"],
    kind: Kind::Data(&FACTOR_DATA),
};

#[cfg(feature = "lexers-fantom")]
pub(crate) static FAN_DATA: Data = Data::new(rubricator_data_2::FAN);
/// Pygments' `FantomLexer`.
#[cfg(feature = "lexers-fantom")]
pub(crate) static FAN: Info = Info {
    name: "Fantom",
    aliases: &["fan"],
    kind: Kind::Data(&FAN_DATA),
};

#[cfg(feature = "lexers-ruby")]
pub(crate) static FANCY_DATA: Data = Data::new(rubricator_data_4::FANCY);
/// Pygments' `FancyLexer`.
#[cfg(feature = "lexers-ruby")]
pub(crate) static FANCY: Info = Info {
    name: "Fancy",
    aliases: &["fancy", "fy"],
    kind: Kind::Data(&FANCY_DATA),
};

#[cfg(feature = "lexers-felix")]
pub(crate) static FELIX_DATA: Data = Data::new(rubricator_data_2::FELIX);
/// Pygments' `FelixLexer`.
#[cfg(feature = "lexers-felix")]
pub(crate) static FELIX: Info = Info {
    name: "Felix",
    aliases: &["felix", "flx"],
    kind: Kind::Data(&FELIX_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static FENNEL_DATA: Data = Data::new(rubricator_data_3::FENNEL);
/// Pygments' `FennelLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static FENNEL: Info = Info {
    name: "Fennel",
    aliases: &["fennel", "fnl"],
    kind: Kind::Data(&FENNEL_DATA),
};

#[cfg(feature = "lexers-fift")]
pub(crate) static FIFT_DATA: Data = Data::new(rubricator_data_2::FIFT);
/// Pygments' `FiftLexer`.
#[cfg(feature = "lexers-fift")]
pub(crate) static FIFT: Info = Info {
    name: "Fift",
    aliases: &["fift", "fif"],
    kind: Kind::Data(&FIFT_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static FISH_DATA: Data = Data::new(rubricator_data_4::FISH);
/// Pygments' `FishShellLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static FISH: Info = Info {
    name: "Fish",
    aliases: &["fish", "fishshell"],
    kind: Kind::Data(&FISH_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static FLATLINE_DATA: Data = Data::new(rubricator_data_2::FLATLINE);
/// Pygments' `FlatlineLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static FLATLINE: Info = Info {
    name: "Flatline",
    aliases: &["flatline"],
    kind: Kind::Data(&FLATLINE_DATA),
};

#[cfg(feature = "lexers-floscript")]
pub(crate) static FLOSCRIPT_DATA: Data = Data::new(rubricator_data_2::FLOSCRIPT);
/// Pygments' `FloScriptLexer`.
#[cfg(feature = "lexers-floscript")]
pub(crate) static FLOSCRIPT: Info = Info {
    name: "FloScript",
    aliases: &["floscript", "flo"],
    kind: Kind::Data(&FLOSCRIPT_DATA),
};

#[cfg(feature = "lexers-forth")]
pub(crate) static FORTH_DATA: Data = Data::new(rubricator_data_2::FORTH);
/// Pygments' `ForthLexer`.
#[cfg(feature = "lexers-forth")]
pub(crate) static FORTH: Info = Info {
    name: "Forth",
    aliases: &["forth"],
    kind: Kind::Data(&FORTH_DATA),
};

#[cfg(feature = "lexers-fortran")]
pub(crate) static FORTRAN_DATA: Data = Data::new(rubricator_data_2::FORTRAN);
/// Pygments' `FortranLexer`.
#[cfg(feature = "lexers-fortran")]
pub(crate) static FORTRAN: Info = Info {
    name: "Fortran",
    aliases: &["fortran", "f90"],
    kind: Kind::Data(&FORTRAN_DATA),
};

#[cfg(feature = "lexers-fortran")]
pub(crate) static FORTRANFIXED_DATA: Data = Data::new(rubricator_data_2::FORTRANFIXED);
/// Pygments' `FortranFixedLexer`.
#[cfg(feature = "lexers-fortran")]
pub(crate) static FORTRANFIXED: Info = Info {
    name: "FortranFixed",
    aliases: &["fortranfixed"],
    kind: Kind::Data(&FORTRANFIXED_DATA),
};

#[cfg(feature = "lexers-foxpro")]
pub(crate) static FOXPRO_DATA: Data = Data::new(rubricator_data_2::FOXPRO);
/// Pygments' `FoxProLexer`.
#[cfg(feature = "lexers-foxpro")]
pub(crate) static FOXPRO: Info = Info {
    name: "FoxPro",
    aliases: &["foxpro", "vfp", "clipper", "xbase"],
    kind: Kind::Data(&FOXPRO_DATA),
};

#[cfg(feature = "lexers-freefem")]
pub(crate) static FREEFEM_DATA: Data = Data::new(rubricator_data_2::FREEFEM);
/// Pygments' `FreeFemLexer`.
#[cfg(feature = "lexers-freefem")]
pub(crate) static FREEFEM: Info = Info {
    name: "Freefem",
    aliases: &["freefem"],
    kind: Kind::Data(&FREEFEM_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static FSHARP_DATA: Data = Data::new(rubricator_data_2::FSHARP);
/// Pygments' `FSharpLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static FSHARP: Info = Info {
    name: "F#",
    aliases: &["fsharp", "f#"],
    kind: Kind::Data(&FSHARP_DATA),
};

#[cfg(feature = "lexers-ml")]
pub(crate) static FSTAR_DATA: Data = Data::new(rubricator_data_3::FSTAR);
/// Pygments' `FStarLexer`.
#[cfg(feature = "lexers-ml")]
pub(crate) static FSTAR: Info = Info {
    name: "FStar",
    aliases: &["fstar"],
    kind: Kind::Data(&FSTAR_DATA),
};

#[cfg(feature = "lexers-func")]
pub(crate) static FUNC_DATA: Data = Data::new(rubricator_data_2::FUNC);
/// Pygments' `FuncLexer`.
#[cfg(feature = "lexers-func")]
pub(crate) static FUNC: Info = Info {
    name: "FunC",
    aliases: &["func", "fc"],
    kind: Kind::Data(&FUNC_DATA),
};

#[cfg(feature = "lexers-futhark")]
pub(crate) static FUTHARK_DATA: Data = Data::new(rubricator_data_2::FUTHARK);
/// Pygments' `FutharkLexer`.
#[cfg(feature = "lexers-futhark")]
pub(crate) static FUTHARK: Info = Info {
    name: "Futhark",
    aliases: &["futhark"],
    kind: Kind::Data(&FUTHARK_DATA),
};

#[cfg(feature = "lexers-algebra")]
pub(crate) static GAP_DATA: Data = Data::new(rubricator_data_1::GAP);
/// Pygments' `GAPLexer`.
#[cfg(feature = "lexers-algebra")]
pub(crate) static GAP: Info = Info {
    name: "GAP",
    aliases: &["gap"],
    kind: Kind::Data(&GAP_DATA),
};

/// Pygments' `GAPConsoleLexer`.
#[cfg(feature = "lexers-algebra")]
pub(crate) static GAP_CONSOLE: Info = Info {
    name: "GAP session",
    aliases: &["gap-console", "gap-repl"],
    kind: Kind::Native(crate::custom::sessions::gap_console),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static GAS_DATA: Data = Data::new(rubricator_data_1::GAS);
/// Pygments' `GasLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static GAS: Info = Info {
    name: "GAS",
    aliases: &["gas", "asm"],
    kind: Kind::Data(&GAS_DATA),
};

#[cfg(feature = "lexers-gcodelexer")]
pub(crate) static GCODE_DATA: Data = Data::new(rubricator_data_2::GCODE);
/// Pygments' `GcodeLexer`.
#[cfg(feature = "lexers-gcodelexer")]
pub(crate) static GCODE: Info = Info {
    name: "g-code",
    aliases: &["gcode"],
    kind: Kind::Data(&GCODE_DATA),
};

#[cfg(feature = "gdscript")]
pub(crate) static GDSCRIPT_DATA: Data = Data::new(include_bytes!("gdscript.bin"));
/// Pygments' `GDScriptLexer`.
#[cfg(feature = "gdscript")]
pub(crate) static GDSCRIPT: Info = Info {
    name: "GDScript",
    aliases: &["gdscript", "gd"],
    kind: Kind::Data(&GDSCRIPT_DATA),
};

/// Pygments' `GenshiLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static GENSHI: Info = Info {
    name: "Genshi",
    aliases: &["genshi", "kid", "xml+genshi", "xml+kid"],
    kind: Kind::Delegate {
        root: &XML,
        language: &GENSHI_MARKUP,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-templates")]
pub(crate) static GENSHI_MARKUP_DATA: Data = Data::new(rubricator_data_4::GENSHI_MARKUP);
/// Pygments' `GenshiMarkupLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static GENSHI_MARKUP: Info = Info {
    name: "GenshiMarkupLexer",
    aliases: &[],
    kind: Kind::Data(&GENSHI_MARKUP_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static GENSHITEXT_DATA: Data = Data::new(rubricator_data_4::GENSHITEXT);
/// Pygments' `GenshiTextLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static GENSHITEXT: Info = Info {
    name: "Genshi Text",
    aliases: &["genshitext"],
    kind: Kind::Data(&GENSHITEXT_DATA),
};

#[cfg(feature = "lexers-testing")]
pub(crate) static GHERKIN_DATA: Data = Data::new(rubricator_data_4::GHERKIN);
/// Pygments' `GherkinLexer`.
#[cfg(feature = "lexers-testing")]
pub(crate) static GHERKIN: Info = Info {
    name: "Gherkin",
    aliases: &["gherkin", "cucumber"],
    kind: Kind::Data(&GHERKIN_DATA),
};

#[cfg(feature = "lexers-gleam")]
pub(crate) static GLEAM_DATA: Data = Data::new(rubricator_data_2::GLEAM);
/// Pygments' `GleamLexer`.
#[cfg(feature = "lexers-gleam")]
pub(crate) static GLEAM: Info = Info {
    name: "Gleam",
    aliases: &["gleam"],
    kind: Kind::Data(&GLEAM_DATA),
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static GLSL_DATA: Data = Data::new(rubricator_data_2::GLSL);
/// Pygments' `GLShaderLexer`.
#[cfg(feature = "lexers-graphics")]
pub(crate) static GLSL: Info = Info {
    name: "GLSL",
    aliases: &["glsl"],
    kind: Kind::Data(&GLSL_DATA),
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static GNUPLOT_DATA: Data = Data::new(rubricator_data_2::GNUPLOT);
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

#[cfg(feature = "lexers-jvm")]
pub(crate) static GOLO_DATA: Data = Data::new(rubricator_data_2::GOLO);
/// Pygments' `GoloLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static GOLO: Info = Info {
    name: "Golo",
    aliases: &["golo"],
    kind: Kind::Data(&GOLO_DATA),
};

#[cfg(feature = "lexers-business")]
pub(crate) static GOODDATA_CL_DATA: Data = Data::new(rubricator_data_1::GOODDATA_CL);
/// Pygments' `GoodDataCLLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static GOODDATA_CL: Info = Info {
    name: "GoodData-CL",
    aliases: &["gooddata-cl"],
    kind: Kind::Data(&GOODDATA_CL_DATA),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static GOOGLESQL_DATA: Data = Data::new(rubricator_data_4::GOOGLESQL);
/// Pygments' `GoogleSqlLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static GOOGLESQL: Info = Info {
    name: "GoogleSQL",
    aliases: &["googlesql", "zetasql"],
    kind: Kind::Data(&GOOGLESQL_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static GOSU_DATA: Data = Data::new(rubricator_data_2::GOSU);
/// Pygments' `GosuLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static GOSU: Info = Info {
    name: "Gosu",
    aliases: &["gosu"],
    kind: Kind::Data(&GOSU_DATA),
};

#[cfg(feature = "lexers-graphql")]
pub(crate) static GRAPHQL_DATA: Data = Data::new(rubricator_data_2::GRAPHQL);
/// Pygments' `GraphQLLexer`.
#[cfg(feature = "lexers-graphql")]
pub(crate) static GRAPHQL: Info = Info {
    name: "GraphQL",
    aliases: &["graphql"],
    kind: Kind::Data(&GRAPHQL_DATA),
};

#[cfg(feature = "lexers-graphviz")]
pub(crate) static GRAPHVIZ_DATA: Data = Data::new(rubricator_data_2::GRAPHVIZ);
/// Pygments' `GraphvizLexer`.
#[cfg(feature = "lexers-graphviz")]
pub(crate) static GRAPHVIZ: Info = Info {
    name: "Graphviz",
    aliases: &["graphviz", "dot"],
    kind: Kind::Data(&GRAPHVIZ_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static GROFF_DATA: Data = Data::new(rubricator_data_3::GROFF);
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

#[cfg(feature = "lexers-gsql")]
pub(crate) static GSQL_DATA: Data = Data::new(rubricator_data_2::GSQL);
/// Pygments' `GSQLLexer`.
#[cfg(feature = "lexers-gsql")]
pub(crate) static GSQL: Info = Info {
    name: "GSQL",
    aliases: &["gsql"],
    kind: Kind::Data(&GSQL_DATA),
};

/// Pygments' `GosuTemplateLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static GST: Info = Info {
    name: "Gosu Template",
    aliases: &["gst"],
    kind: Kind::Native(crate::custom::jvm::gst),
};

#[cfg(feature = "lexers-html")]
pub(crate) static HAML_DATA: Data = Data::new(rubricator_data_2::HAML);
/// Pygments' `HamlLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static HAML: Info = Info {
    name: "Haml",
    aliases: &["haml"],
    kind: Kind::Data(&HAML_DATA),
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

#[cfg(feature = "lexers-hare")]
pub(crate) static HARE_DATA: Data = Data::new(rubricator_data_2::HARE);
/// Pygments' `HareLexer`.
#[cfg(feature = "lexers-hare")]
pub(crate) static HARE: Info = Info {
    name: "Hare",
    aliases: &["hare"],
    kind: Kind::Data(&HARE_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static HASKELL_DATA: Data = Data::new(rubricator_data_2::HASKELL);
/// Pygments' `HaskellLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static HASKELL: Info = Info {
    name: "Haskell",
    aliases: &["haskell", "hs"],
    kind: Kind::Data(&HASKELL_DATA),
};

#[cfg(feature = "lexers-haxe")]
pub(crate) static HAXE_DATA: Data = Data::new(rubricator_data_2::HAXE);
/// Pygments' `HaxeLexer`.
#[cfg(feature = "lexers-haxe")]
pub(crate) static HAXE: Info = Info {
    name: "Haxe",
    aliases: &["haxe", "hxsl", "hx"],
    kind: Kind::Data(&HAXE_DATA),
};

#[cfg(feature = "lexers-haxe")]
pub(crate) static HAXEML_DATA: Data = Data::new(rubricator_data_2::HAXEML);
/// Pygments' `HxmlLexer`.
#[cfg(feature = "lexers-haxe")]
pub(crate) static HAXEML: Info = Info {
    name: "Hxml",
    aliases: &["haxeml", "hxml"],
    kind: Kind::Data(&HAXEML_DATA),
};

#[cfg(feature = "lexers-hexdump")]
pub(crate) static HEXDUMP_DATA: Data = Data::new(rubricator_data_2::HEXDUMP);
/// Pygments' `HexdumpLexer`.
#[cfg(feature = "lexers-hexdump")]
pub(crate) static HEXDUMP: Info = Info {
    name: "Hexdump",
    aliases: &["hexdump"],
    kind: Kind::Data(&HEXDUMP_DATA),
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static HLSL_DATA: Data = Data::new(rubricator_data_2::HLSL);
/// Pygments' `HLSLShaderLexer`.
#[cfg(feature = "lexers-graphics")]
pub(crate) static HLSL: Info = Info {
    name: "HLSL",
    aliases: &["hlsl"],
    kind: Kind::Data(&HLSL_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static HSAIL_DATA: Data = Data::new(rubricator_data_1::HSAIL);
/// Pygments' `HsailLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static HSAIL: Info = Info {
    name: "HSAIL",
    aliases: &["hsail", "hsa"],
    kind: Kind::Data(&HSAIL_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static HSPEC_DATA: Data = Data::new(rubricator_data_2::HSPEC);
/// Pygments' `HspecLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static HSPEC: Info = Info {
    name: "Hspec",
    aliases: &["hspec"],
    kind: Kind::Data(&HSPEC_DATA),
};

#[cfg(any(feature = "html", feature = "lexers-html", feature = "lexers-modeling"))]
pub(crate) static HTML_DATA: Data = Data::new(include_bytes!("html.bin"));
/// Pygments' `HtmlLexer`.
#[cfg(feature = "html")]
pub(crate) static HTML: Info = Info {
    name: "HTML",
    aliases: &["html"],
    kind: Kind::Data(&HTML_DATA),
};

/// Pygments' `CheetahHtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_CHEETAH: Info = Info {
    name: "HTML+Cheetah",
    aliases: &["html+cheetah", "html+spitfire", "htmlcheetah"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &CHEETAH,
        needle: crate::Token::Other,
        stack: &[],
    },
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
        stack: &[],
    },
};

/// Pygments' `EvoqueHtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_EVOQUE: Info = Info {
    name: "HTML+Evoque",
    aliases: &["html+evoque"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &EVOQUE,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `HtmlGenshiLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_GENSHI: Info = Info {
    name: "HTML+Genshi",
    aliases: &["html+genshi", "html+kid"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &GENSHI_MARKUP,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `LassoHtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_LASSO: Info = Info {
    name: "HTML+Lasso",
    aliases: &["html+lasso"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &LASSO,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `MyghtyHtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_MYGHTY: Info = Info {
    name: "HTML+Myghty",
    aliases: &["html+myghty"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &MYGHTY,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `HtmlSmartyLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static HTML_SMARTY: Info = Info {
    name: "HTML+Smarty",
    aliases: &["html+smarty"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &SMARTY,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `HTMLUL4Lexer`.
#[cfg(feature = "lexers-ul4")]
pub(crate) static HTML_UL4: Info = Info {
    name: "HTML+UL4",
    aliases: &["html+ul4"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &UL4,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
    },
};

#[cfg(feature = "http")]
pub(crate) static HTTP_DATA: Data = Data::new(include_bytes!("http.bin"));
/// Pygments' `HttpLexer`.
#[cfg(feature = "http")]
pub(crate) static HTTP: Info = Info {
    name: "HTTP",
    aliases: &["http"],
    kind: Kind::Data(&HTTP_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static HYBRIS_DATA: Data = Data::new(rubricator_data_4::HYBRIS);
/// Pygments' `HybrisLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static HYBRIS: Info = Info {
    name: "Hybris",
    aliases: &["hybris"],
    kind: Kind::Data(&HYBRIS_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static HYLANG_DATA: Data = Data::new(rubricator_data_3::HYLANG);
/// Pygments' `HyLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static HYLANG: Info = Info {
    name: "Hy",
    aliases: &["hylang", "hy"],
    kind: Kind::Data(&HYLANG_DATA),
};

#[cfg(feature = "lexers-int_fiction")]
pub(crate) static I6T_DATA: Data = Data::new(rubricator_data_2::I6T);
/// Pygments' `Inform6TemplateLexer`.
#[cfg(feature = "lexers-int_fiction")]
pub(crate) static I6T: Info = Info {
    name: "Inform 6 template",
    aliases: &["i6t"],
    kind: Kind::Data(&I6T_DATA),
};

#[cfg(feature = "lexers-unicon")]
pub(crate) static ICON_DATA: Data = Data::new(rubricator_data_4::ICON);
/// Pygments' `IconLexer`.
#[cfg(feature = "lexers-unicon")]
pub(crate) static ICON: Info = Info {
    name: "Icon",
    aliases: &["icon"],
    kind: Kind::Data(&ICON_DATA),
};

#[cfg(feature = "lexers-idl")]
pub(crate) static IDL_DATA: Data = Data::new(rubricator_data_2::IDL);
/// Pygments' `IDLLexer`.
#[cfg(feature = "lexers-idl")]
pub(crate) static IDL: Info = Info {
    name: "IDL",
    aliases: &["idl"],
    kind: Kind::Data(&IDL_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static IDRIS_DATA: Data = Data::new(rubricator_data_2::IDRIS);
/// Pygments' `IdrisLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static IDRIS: Info = Info {
    name: "Idris",
    aliases: &["idris", "idr"],
    kind: Kind::Data(&IDRIS_DATA),
};

#[cfg(feature = "lexers-erlang")]
pub(crate) static IEX_DATA: Data = Data::new(rubricator_data_2::IEX);
/// Pygments' `ElixirConsoleLexer`.
#[cfg(feature = "lexers-erlang")]
pub(crate) static IEX: Info = Info {
    name: "Elixir iex session",
    aliases: &["iex"],
    kind: Kind::Native(crate::custom::sessions::iex),
};

#[cfg(feature = "lexers-igor")]
pub(crate) static IGOR_DATA: Data = Data::new(rubricator_data_2::IGOR);
/// Pygments' `IgorLexer`.
#[cfg(feature = "lexers-igor")]
pub(crate) static IGOR: Info = Info {
    name: "Igor",
    aliases: &["igor", "igorpro"],
    kind: Kind::Data(&IGOR_DATA),
};

#[cfg(feature = "lexers-int_fiction")]
pub(crate) static INFORM6_DATA: Data = Data::new(rubricator_data_2::INFORM6);
/// Pygments' `Inform6Lexer`.
#[cfg(feature = "lexers-int_fiction")]
pub(crate) static INFORM6: Info = Info {
    name: "Inform 6",
    aliases: &["inform6", "i6"],
    kind: Kind::Data(&INFORM6_DATA),
};

#[cfg(feature = "lexers-int_fiction")]
pub(crate) static INFORM7_DATA: Data = Data::new(rubricator_data_2::INFORM7);
/// Pygments' `Inform7Lexer`.
#[cfg(feature = "lexers-int_fiction")]
pub(crate) static INFORM7: Info = Info {
    name: "Inform 7",
    aliases: &["inform7", "i7"],
    kind: Kind::Data(&INFORM7_DATA),
};

#[cfg(feature = "lexers-int_fiction")]
pub(crate) static INFORM7_I6T_INLINE_DATA: Data = Data::new(rubricator_data_2::INFORM7_I6T_INLINE);
/// Pygments' `Inform7Lexer`.
#[cfg(feature = "lexers-int_fiction")]
pub(crate) static INFORM7_I6T_INLINE: Info = Info {
    name: "Inform 7",
    aliases: &["inform7", "i7"],
    kind: Kind::Data(&INFORM7_I6T_INLINE_DATA),
};

#[cfg(feature = "lexers-int_fiction")]
pub(crate) static INFORM7_I6T_USE_OPTION_DATA: Data = Data::new(rubricator_data_2::INFORM7_I6T_USE_OPTION);
/// Pygments' `Inform7Lexer`.
#[cfg(feature = "lexers-int_fiction")]
pub(crate) static INFORM7_I6T_USE_OPTION: Info = Info {
    name: "Inform 7",
    aliases: &["inform7", "i7"],
    kind: Kind::Data(&INFORM7_I6T_USE_OPTION_DATA),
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

#[cfg(feature = "lexers-iolang")]
pub(crate) static IO_DATA: Data = Data::new(rubricator_data_2::IO);
/// Pygments' `IoLexer`.
#[cfg(feature = "lexers-iolang")]
pub(crate) static IO: Info = Info {
    name: "Io",
    aliases: &["io"],
    kind: Kind::Data(&IO_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static IOKE_DATA: Data = Data::new(rubricator_data_2::IOKE);
/// Pygments' `IokeLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static IOKE: Info = Info {
    name: "Ioke",
    aliases: &["ioke", "ik"],
    kind: Kind::Data(&IOKE_DATA),
};

#[cfg(feature = "lexers-textfmts")]
pub(crate) static IRC_DATA: Data = Data::new(rubricator_data_4::IRC);
/// Pygments' `IrcLogsLexer`.
#[cfg(feature = "lexers-textfmts")]
pub(crate) static IRC: Info = Info {
    name: "IRC logs",
    aliases: &["irc"],
    kind: Kind::Data(&IRC_DATA),
};

#[cfg(feature = "lexers-theorem")]
pub(crate) static ISABELLE_DATA: Data = Data::new(rubricator_data_4::ISABELLE);
/// Pygments' `IsabelleLexer`.
#[cfg(feature = "lexers-theorem")]
pub(crate) static ISABELLE: Info = Info {
    name: "Isabelle",
    aliases: &["isabelle"],
    kind: Kind::Data(&ISABELLE_DATA),
};

#[cfg(feature = "lexers-j")]
pub(crate) static J_DATA: Data = Data::new(rubricator_data_2::J);
/// Pygments' `JLexer`.
#[cfg(feature = "lexers-j")]
pub(crate) static J: Info = Info {
    name: "J",
    aliases: &["j"],
    kind: Kind::Data(&J_DATA),
};

#[cfg(feature = "lexers-modeling")]
pub(crate) static JAGS_DATA: Data = Data::new(rubricator_data_3::JAGS);
/// Pygments' `JagsLexer`.
#[cfg(feature = "lexers-modeling")]
pub(crate) static JAGS: Info = Info {
    name: "JAGS",
    aliases: &["jags"],
    kind: Kind::Data(&JAGS_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static JANET_DATA: Data = Data::new(rubricator_data_3::JANET);
/// Pygments' `JanetLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static JANET: Info = Info {
    name: "Janet",
    aliases: &["janet"],
    kind: Kind::Data(&JANET_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static JASMIN_DATA: Data = Data::new(rubricator_data_2::JASMIN);
/// Pygments' `JasminLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static JASMIN: Info = Info {
    name: "Jasmin",
    aliases: &["jasmin", "jasminxt"],
    kind: Kind::Data(&JASMIN_DATA),
};

#[cfg(any(feature = "java", feature = "lexers-jvm"))]
pub(crate) static JAVA_DATA: Data = Data::new(include_bytes!("java.bin"));
/// Pygments' `JavaLexer`.
#[cfg(feature = "java")]
pub(crate) static JAVA: Info = Info {
    name: "Java",
    aliases: &["java"],
    kind: Kind::Data(&JAVA_DATA),
};

#[cfg(any(feature = "javascript", feature = "lexers-html"))]
pub(crate) static JAVASCRIPT_DATA: Data = Data::new(include_bytes!("javascript.bin"));
/// Pygments' `JavascriptLexer`.
#[cfg(feature = "javascript")]
pub(crate) static JAVASCRIPT: Info = Info {
    name: "JavaScript",
    aliases: &["javascript", "js"],
    kind: Kind::Data(&JAVASCRIPT_DATA),
};

/// Pygments' `CheetahJavascriptLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JAVASCRIPT_CHEETAH: Info = Info {
    name: "JavaScript+Cheetah",
    aliases: &["javascript+cheetah", "js+cheetah", "javascript+spitfire", "js+spitfire"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &CHEETAH,
        needle: crate::Token::Other,
        stack: &[],
    },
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
        stack: &[],
    },
};

/// Pygments' `LassoJavascriptLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JAVASCRIPT_LASSO: Info = Info {
    name: "JavaScript+Lasso",
    aliases: &["javascript+lasso", "js+lasso"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &LASSO,
        needle: crate::Token::Other,
        stack: &["root", "delimiters"],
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
        stack: &[],
    },
};

/// Pygments' `MozPreprocJavascriptLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static JAVASCRIPT_MOZPREPROC: Info = Info {
    name: "Javascript+mozpreproc",
    aliases: &["javascript+mozpreproc"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &MOZHASHPREPROC,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `MyghtyJavascriptLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JAVASCRIPT_MYGHTY: Info = Info {
    name: "JavaScript+Myghty",
    aliases: &["javascript+myghty", "js+myghty"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &MYGHTY,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `JavascriptErbLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JAVASCRIPT_RUBY: Info = Info {
    name: "JavaScript+Ruby",
    aliases: &["javascript+ruby", "js+ruby", "javascript+erb", "js+erb"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &ERB,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `JavascriptSmartyLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JAVASCRIPT_SMARTY: Info = Info {
    name: "JavaScript+Smarty",
    aliases: &["javascript+smarty", "js+smarty"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &SMARTY,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static JCL_DATA: Data = Data::new(rubricator_data_4::JCL);
/// Pygments' `JclLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static JCL: Info = Info {
    name: "JCL",
    aliases: &["jcl"],
    kind: Kind::Data(&JCL_DATA),
};

/// Pygments' `JuliaConsoleLexer`.
#[cfg(feature = "lexers-julia")]
pub(crate) static JLCON: Info = Info {
    name: "Julia console",
    aliases: &["jlcon", "julia-repl"],
    kind: Kind::Native(crate::custom::sessions::jlcon),
};

#[cfg(feature = "lexers-jmespath")]
pub(crate) static JMESPATH_DATA: Data = Data::new(rubricator_data_2::JMESPATH);
/// Pygments' `JMESPathLexer`.
#[cfg(feature = "lexers-jmespath")]
pub(crate) static JMESPATH: Info = Info {
    name: "JMESPath",
    aliases: &["jmespath", "jp"],
    kind: Kind::Data(&JMESPATH_DATA),
};

/// Pygments' `JavascriptGenshiLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JS_GENSHITEXT: Info = Info {
    name: "JavaScript+Genshi Text",
    aliases: &["js+genshitext", "js+genshi", "javascript+genshitext", "javascript+genshi"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &GENSHITEXT,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `JavascriptUL4Lexer`.
#[cfg(feature = "lexers-ul4")]
pub(crate) static JS_UL4: Info = Info {
    name: "Javascript+UL4",
    aliases: &["js+ul4"],
    kind: Kind::Delegate {
        root: &JAVASCRIPT,
        language: &UL4,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static JSGF_DATA: Data = Data::new(rubricator_data_2::JSGF);
/// Pygments' `JsgfLexer`.
#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static JSGF: Info = Info {
    name: "JSGF",
    aliases: &["jsgf"],
    kind: Kind::Data(&JSGF_DATA),
};

#[cfg(feature = "lexers-jslt")]
pub(crate) static JSLT_DATA: Data = Data::new(rubricator_data_2::JSLT);
/// Pygments' `JSLTLexer`.
#[cfg(feature = "lexers-jslt")]
pub(crate) static JSLT: Info = Info {
    name: "JSLT",
    aliases: &["jslt"],
    kind: Kind::Data(&JSLT_DATA),
};

/// Pygments' `JsonLexer`.
#[cfg(feature = "json")]
pub(crate) static JSON: Info = Info {
    name: "JSON",
    aliases: &["json", "json-object"],
    kind: Kind::Native(crate::custom::json::lex),
};

#[cfg(feature = "lexers-json5")]
pub(crate) static JSON5_DATA: Data = Data::new(rubricator_data_2::JSON5);
/// Pygments' `Json5Lexer`.
#[cfg(feature = "lexers-json5")]
pub(crate) static JSON5: Info = Info {
    name: "JSON5",
    aliases: &["json5"],
    kind: Kind::Data(&JSON5_DATA),
};

#[cfg(feature = "lexers-data")]
pub(crate) static JSONLD_DATA: Data = Data::new(rubricator_data_2::JSONLD);
/// Pygments' `JsonLdLexer`.
#[cfg(feature = "lexers-data")]
pub(crate) static JSONLD: Info = Info {
    name: "JSON-LD",
    aliases: &["jsonld", "json-ld"],
    kind: Kind::Remapped {
        lexer: &JSON,
        data: &JSONLD_DATA,
    },
};

#[cfg(feature = "lexers-jsonnet")]
pub(crate) static JSONNET_DATA: Data = Data::new(rubricator_data_2::JSONNET);
/// Pygments' `JsonnetLexer`.
#[cfg(feature = "lexers-jsonnet")]
pub(crate) static JSONNET: Info = Info {
    name: "Jsonnet",
    aliases: &["jsonnet"],
    kind: Kind::Data(&JSONNET_DATA),
};

/// Pygments' `JspLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JSP: Info = Info {
    name: "Java Server Page",
    aliases: &["jsp"],
    kind: Kind::Delegate {
        root: &XML,
        language: &JSP_ROOT,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-templates")]
pub(crate) static JSP_ROOT_DATA: Data = Data::new(rubricator_data_4::JSP_ROOT);
/// Pygments' `JspRootLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static JSP_ROOT: Info = Info {
    name: "JspRootLexer",
    aliases: &[],
    kind: Kind::Data(&JSP_ROOT_DATA),
};

#[cfg(any(feature = "jsx", feature = "lexers-jsx"))]
pub(crate) static JSX_DATA: Data = Data::new(include_bytes!("jsx.bin"));
/// Pygments' `JsxLexer`.
#[cfg(feature = "jsx")]
pub(crate) static JSX: Info = Info {
    name: "JSX",
    aliases: &["jsx", "react"],
    kind: Kind::Data(&JSX_DATA),
};

#[cfg(feature = "lexers-julia")]
pub(crate) static JULIA_DATA: Data = Data::new(rubricator_data_2::JULIA);
/// Pygments' `JuliaLexer`.
#[cfg(feature = "lexers-julia")]
pub(crate) static JULIA: Info = Info {
    name: "Julia",
    aliases: &["julia", "jl"],
    kind: Kind::Data(&JULIA_DATA),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static JUTTLE_DATA: Data = Data::new(rubricator_data_2::JUTTLE);
/// Pygments' `JuttleLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static JUTTLE: Info = Info {
    name: "Juttle",
    aliases: &["juttle"],
    kind: Kind::Data(&JUTTLE_DATA),
};

#[cfg(feature = "lexers-q")]
pub(crate) static K_DATA: Data = Data::new(rubricator_data_4::K);
/// Pygments' `KLexer`.
#[cfg(feature = "lexers-q")]
pub(crate) static K: Info = Info {
    name: "K",
    aliases: &["k"],
    kind: Kind::Data(&K_DATA),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static KAL_DATA: Data = Data::new(rubricator_data_2::KAL);
/// Pygments' `KalLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static KAL: Info = Info {
    name: "Kal",
    aliases: &["kal"],
    kind: Kind::Data(&KAL_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static KCONFIG_DATA: Data = Data::new(rubricator_data_1::KCONFIG);
/// Pygments' `KconfigLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static KCONFIG: Info = Info {
    name: "Kconfig",
    aliases: &["kconfig", "menuconfig", "linux-config", "kernel-config"],
    kind: Kind::Data(&KCONFIG_DATA),
};

#[cfg(feature = "lexers-textfmts")]
pub(crate) static KMSG_DATA: Data = Data::new(rubricator_data_4::KMSG);
/// Pygments' `KernelLogLexer`.
#[cfg(feature = "lexers-textfmts")]
pub(crate) static KMSG: Info = Info {
    name: "Kernel log",
    aliases: &["kmsg", "dmesg"],
    kind: Kind::Data(&KMSG_DATA),
};

#[cfg(feature = "lexers-haskell")]
pub(crate) static KOKA_DATA: Data = Data::new(rubricator_data_2::KOKA);
/// Pygments' `KokaLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static KOKA: Info = Info {
    name: "Koka",
    aliases: &["koka"],
    kind: Kind::Data(&KOKA_DATA),
};

#[cfg(any(feature = "kotlin", feature = "lexers-jvm"))]
pub(crate) static KOTLIN_DATA: Data = Data::new(include_bytes!("kotlin.bin"));
/// Pygments' `KotlinLexer`.
#[cfg(feature = "kotlin")]
pub(crate) static KOTLIN: Info = Info {
    name: "Kotlin",
    aliases: &["kotlin"],
    kind: Kind::Data(&KOTLIN_DATA),
};

#[cfg(feature = "lexers-kusto")]
pub(crate) static KQL_DATA: Data = Data::new(rubricator_data_3::KQL);
/// Pygments' `KustoLexer`.
#[cfg(feature = "lexers-kusto")]
pub(crate) static KQL: Info = Info {
    name: "Kusto",
    aliases: &["kql", "kusto"],
    kind: Kind::Data(&KQL_DATA),
};

#[cfg(feature = "lexers-kuin")]
pub(crate) static KUIN_DATA: Data = Data::new(rubricator_data_3::KUIN);
/// Pygments' `KuinLexer`.
#[cfg(feature = "lexers-kuin")]
pub(crate) static KUIN: Info = Info {
    name: "Kuin",
    aliases: &["kuin"],
    kind: Kind::Data(&KUIN_DATA),
};

#[cfg(any(feature = "lexers-javascript", feature = "lexers-templates"))]
pub(crate) static LASSO_DATA: Data = Data::new(rubricator_data_2::LASSO);
/// Pygments' `LassoLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static LASSO: Info = Info {
    name: "Lasso",
    aliases: &["lasso", "lassoscript"],
    kind: Kind::Data(&LASSO_DATA),
};

#[cfg(feature = "lexers-ldap")]
pub(crate) static LDAPCONF_DATA: Data = Data::new(rubricator_data_3::LDAPCONF);
/// Pygments' `LdaprcLexer`.
#[cfg(feature = "lexers-ldap")]
pub(crate) static LDAPCONF: Info = Info {
    name: "LDAP configuration file",
    aliases: &["ldapconf", "ldaprc"],
    kind: Kind::Data(&LDAPCONF_DATA),
};

#[cfg(feature = "lexers-ldap")]
pub(crate) static LDIF_DATA: Data = Data::new(rubricator_data_3::LDIF);
/// Pygments' `LdifLexer`.
#[cfg(feature = "lexers-ldap")]
pub(crate) static LDIF: Info = Info {
    name: "LDIF",
    aliases: &["ldif"],
    kind: Kind::Data(&LDIF_DATA),
};

#[cfg(feature = "lexers-lean")]
pub(crate) static LEAN_DATA: Data = Data::new(rubricator_data_3::LEAN);
/// Pygments' `Lean3Lexer`.
#[cfg(feature = "lexers-lean")]
pub(crate) static LEAN: Info = Info {
    name: "Lean",
    aliases: &["lean", "lean3"],
    kind: Kind::Data(&LEAN_DATA),
};

#[cfg(feature = "lexers-lean")]
pub(crate) static LEAN4_DATA: Data = Data::new(rubricator_data_3::LEAN4);
/// Pygments' `Lean4Lexer`.
#[cfg(feature = "lexers-lean")]
pub(crate) static LEAN4: Info = Info {
    name: "Lean4",
    aliases: &["lean4"],
    kind: Kind::Data(&LEAN4_DATA),
};

#[cfg(feature = "lexers-css")]
pub(crate) static LESS_DATA: Data = Data::new(rubricator_data_1::LESS);
/// Pygments' `LessCssLexer`.
#[cfg(feature = "lexers-css")]
pub(crate) static LESS: Info = Info {
    name: "LessCss",
    aliases: &["less"],
    kind: Kind::Data(&LESS_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static LIGHTTPD_DATA: Data = Data::new(rubricator_data_1::LIGHTTPD);
/// Pygments' `LighttpdConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static LIGHTTPD: Info = Info {
    name: "Lighttpd configuration file",
    aliases: &["lighttpd", "lighty"],
    kind: Kind::Data(&LIGHTTPD_DATA),
};

#[cfg(feature = "lexers-lilypond")]
pub(crate) static LILYPOND_DATA: Data = Data::new(rubricator_data_3::LILYPOND);
/// Pygments' `LilyPondLexer`.
#[cfg(feature = "lexers-lilypond")]
pub(crate) static LILYPOND: Info = Info {
    name: "LilyPond",
    aliases: &["lilypond"],
    kind: Kind::Data(&LILYPOND_DATA),
};

#[cfg(feature = "lexers-inferno")]
pub(crate) static LIMBO_DATA: Data = Data::new(rubricator_data_2::LIMBO);
/// Pygments' `LimboLexer`.
#[cfg(feature = "lexers-inferno")]
pub(crate) static LIMBO: Info = Info {
    name: "Limbo",
    aliases: &["limbo"],
    kind: Kind::Data(&LIMBO_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static LIQUID_DATA: Data = Data::new(rubricator_data_4::LIQUID);
/// Pygments' `LiquidLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static LIQUID: Info = Info {
    name: "liquid",
    aliases: &["liquid"],
    kind: Kind::Data(&LIQUID_DATA),
};

/// Pygments' `LiterateAgdaLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static LITERATE_AGDA: Info = Info {
    name: "Literate Agda",
    aliases: &["literate-agda", "lagda"],
    kind: Kind::Native(crate::custom::literate::agda),
};

/// Pygments' `LiterateCryptolLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static LITERATE_CRYPTOL: Info = Info {
    name: "Literate Cryptol",
    aliases: &["literate-cryptol", "lcryptol", "lcry"],
    kind: Kind::Native(crate::custom::literate::cryptol),
};

/// Pygments' `LiterateHaskellLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static LITERATE_HASKELL: Info = Info {
    name: "Literate Haskell",
    aliases: &["literate-haskell", "lhaskell", "lhs"],
    kind: Kind::Native(crate::custom::literate::haskell),
};

/// Pygments' `LiterateIdrisLexer`.
#[cfg(feature = "lexers-haskell")]
pub(crate) static LITERATE_IDRIS: Info = Info {
    name: "Literate Idris",
    aliases: &["literate-idris", "lidris", "lidr"],
    kind: Kind::Native(crate::custom::literate::idris),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static LIVESCRIPT_DATA: Data = Data::new(rubricator_data_2::LIVESCRIPT);
/// Pygments' `LiveScriptLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static LIVESCRIPT: Info = Info {
    name: "LiveScript",
    aliases: &["livescript", "live-script"],
    kind: Kind::Data(&LIVESCRIPT_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static LLVM_DATA: Data = Data::new(rubricator_data_1::LLVM);
/// Pygments' `LlvmLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static LLVM: Info = Info {
    name: "LLVM",
    aliases: &["llvm"],
    kind: Kind::Data(&LLVM_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static LLVM_MIR_DATA: Data = Data::new(rubricator_data_1::LLVM_MIR);
/// Pygments' `LlvmMirLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static LLVM_MIR: Info = Info {
    name: "LLVM-MIR",
    aliases: &["llvm-mir"],
    kind: Kind::Data(&LLVM_MIR_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static LLVM_MIR_BODY_DATA: Data = Data::new(rubricator_data_1::LLVM_MIR_BODY);
/// Pygments' `LlvmMirBodyLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static LLVM_MIR_BODY: Info = Info {
    name: "LLVM-MIR Body",
    aliases: &["llvm-mir-body"],
    kind: Kind::Data(&LLVM_MIR_BODY_DATA),
};

#[cfg(feature = "lexers-objective")]
pub(crate) static LOGOS_DATA: Data = Data::new(rubricator_data_3::LOGOS);
/// Pygments' `LogosLexer`.
#[cfg(feature = "lexers-objective")]
pub(crate) static LOGOS: Info = Info {
    name: "Logos",
    aliases: &["logos"],
    kind: Kind::Data(&LOGOS_DATA),
};

#[cfg(feature = "lexers-prolog")]
pub(crate) static LOGTALK_DATA: Data = Data::new(rubricator_data_4::LOGTALK);
/// Pygments' `LogtalkLexer`.
#[cfg(feature = "lexers-prolog")]
pub(crate) static LOGTALK: Info = Info {
    name: "Logtalk",
    aliases: &["logtalk"],
    kind: Kind::Data(&LOGTALK_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static LSL_DATA: Data = Data::new(rubricator_data_4::LSL);
/// Pygments' `LSLLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static LSL: Info = Info {
    name: "LSL",
    aliases: &["lsl"],
    kind: Kind::Data(&LSL_DATA),
};

#[cfg(any(feature = "lexers-scripting", feature = "lua"))]
pub(crate) static LUA_DATA: Data = Data::new(include_bytes!("lua.bin"));
/// Pygments' `LuaLexer`.
#[cfg(feature = "lua")]
pub(crate) static LUA: Info = Info {
    name: "Lua",
    aliases: &["lua"],
    kind: Kind::Data(&LUA_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static LUAU_DATA: Data = Data::new(rubricator_data_4::LUAU);
/// Pygments' `LuauLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static LUAU: Info = Info {
    name: "Luau",
    aliases: &["luau"],
    kind: Kind::Data(&LUAU_DATA),
};

#[cfg(feature = "lexers-macaulay2")]
pub(crate) static MACAULAY2_DATA: Data = Data::new(rubricator_data_3::MACAULAY2);
/// Pygments' `Macaulay2Lexer`.
#[cfg(feature = "lexers-macaulay2")]
pub(crate) static MACAULAY2: Info = Info {
    name: "Macaulay2",
    aliases: &["macaulay2"],
    kind: Kind::Data(&MACAULAY2_DATA),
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
pub(crate) static MAKO_DATA: Data = Data::new(rubricator_data_4::MAKO);
/// Pygments' `MakoLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static MAKO: Info = Info {
    name: "Mako",
    aliases: &["mako"],
    kind: Kind::Data(&MAKO_DATA),
};

#[cfg(feature = "lexers-maple")]
pub(crate) static MAPLE_DATA: Data = Data::new(rubricator_data_3::MAPLE);
/// Pygments' `MapleLexer`.
#[cfg(feature = "lexers-maple")]
pub(crate) static MAPLE: Info = Info {
    name: "Maple",
    aliases: &["maple"],
    kind: Kind::Data(&MAPLE_DATA),
};

#[cfg(feature = "lexers-business")]
pub(crate) static MAQL_DATA: Data = Data::new(rubricator_data_1::MAQL);
/// Pygments' `MaqlLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static MAQL: Info = Info {
    name: "MAQL",
    aliases: &["maql"],
    kind: Kind::Data(&MAQL_DATA),
};

#[cfg(any(feature = "lexers-markup", feature = "markdown"))]
pub(crate) static MARKDOWN_DATA: Data = Data::new(include_bytes!("markdown.bin"));
/// Pygments' `MarkdownLexer`.
#[cfg(feature = "markdown")]
pub(crate) static MARKDOWN: Info = Info {
    name: "Markdown",
    aliases: &["markdown", "md"],
    kind: Kind::Data(&MARKDOWN_DATA),
};

#[cfg(any(feature = "lexers-javascript", feature = "lexers-templates"))]
pub(crate) static MASK_DATA: Data = Data::new(rubricator_data_2::MASK);
/// Pygments' `MaskLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static MASK: Info = Info {
    name: "Mask",
    aliases: &["mask"],
    kind: Kind::Data(&MASK_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static MASON_DATA: Data = Data::new(rubricator_data_4::MASON);
/// Pygments' `MasonLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static MASON: Info = Info {
    name: "Mason",
    aliases: &["mason"],
    kind: Kind::Data(&MASON_DATA),
};

#[cfg(feature = "lexers-algebra")]
pub(crate) static MATHEMATICA_DATA: Data = Data::new(rubricator_data_1::MATHEMATICA);
/// Pygments' `MathematicaLexer`.
#[cfg(feature = "lexers-algebra")]
pub(crate) static MATHEMATICA: Info = Info {
    name: "Mathematica",
    aliases: &["mathematica", "mma", "nb", "wl", "wolfram"],
    kind: Kind::Data(&MATHEMATICA_DATA),
};

#[cfg(feature = "matlab")]
pub(crate) static MATLAB_DATA: Data = Data::new(include_bytes!("matlab.bin"));
/// Pygments' `MatlabLexer`.
#[cfg(feature = "matlab")]
pub(crate) static MATLAB: Info = Info {
    name: "Matlab",
    aliases: &["matlab"],
    kind: Kind::Data(&MATLAB_DATA),
};

/// Pygments' `MatlabSessionLexer`.
#[cfg(feature = "lexers-matlab")]
pub(crate) static MATLABSESSION: Info = Info {
    name: "Matlab session",
    aliases: &["matlabsession"],
    kind: Kind::Native(crate::custom::sessions::matlabsession),
};

#[cfg(feature = "lexers-maxima")]
pub(crate) static MAXIMA_DATA: Data = Data::new(rubricator_data_3::MAXIMA);
/// Pygments' `MaximaLexer`.
#[cfg(feature = "lexers-maxima")]
pub(crate) static MAXIMA: Info = Info {
    name: "Maxima",
    aliases: &["maxima", "macsyma"],
    kind: Kind::Data(&MAXIMA_DATA),
};

#[cfg(feature = "lexers-minecraft")]
pub(crate) static MCFUNCTION_DATA: Data = Data::new(rubricator_data_3::MCFUNCTION);
/// Pygments' `MCFunctionLexer`.
#[cfg(feature = "lexers-minecraft")]
pub(crate) static MCFUNCTION: Info = Info {
    name: "MCFunction",
    aliases: &["mcfunction", "mcf"],
    kind: Kind::Data(&MCFUNCTION_DATA),
};

#[cfg(feature = "lexers-minecraft")]
pub(crate) static MCSCHEMA_DATA: Data = Data::new(rubricator_data_3::MCSCHEMA);
/// Pygments' `MCSchemaLexer`.
#[cfg(feature = "lexers-minecraft")]
pub(crate) static MCSCHEMA: Info = Info {
    name: "MCSchema",
    aliases: &["mcschema"],
    kind: Kind::Data(&MCSCHEMA_DATA),
};

#[cfg(feature = "lexers-meson")]
pub(crate) static MESON_DATA: Data = Data::new(rubricator_data_3::MESON);
/// Pygments' `MesonLexer`.
#[cfg(feature = "lexers-meson")]
pub(crate) static MESON: Info = Info {
    name: "Meson",
    aliases: &["meson", "meson.build"],
    kind: Kind::Data(&MESON_DATA),
};

#[cfg(feature = "lexers-mime")]
pub(crate) static MIME_DATA: Data = Data::new(rubricator_data_3::MIME);
/// Pygments' `MIMELexer`.
#[cfg(feature = "lexers-mime")]
pub(crate) static MIME: Info = Info {
    name: "MIME",
    aliases: &["mime"],
    kind: Kind::Data(&MIME_DATA),
};

#[cfg(feature = "lexers-d")]
pub(crate) static MINID_DATA: Data = Data::new(rubricator_data_2::MINID);
/// Pygments' `MiniDLexer`.
#[cfg(feature = "lexers-d")]
pub(crate) static MINID: Info = Info {
    name: "MiniD",
    aliases: &["minid"],
    kind: Kind::Data(&MINID_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static MINISCRIPT_DATA: Data = Data::new(rubricator_data_4::MINISCRIPT);
/// Pygments' `MiniScriptLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static MINISCRIPT: Info = Info {
    name: "MiniScript",
    aliases: &["miniscript", "ms"],
    kind: Kind::Data(&MINISCRIPT_DATA),
};

#[cfg(feature = "lexers-mips")]
pub(crate) static MIPS_DATA: Data = Data::new(rubricator_data_3::MIPS);
/// Pygments' `MIPSLexer`.
#[cfg(feature = "lexers-mips")]
pub(crate) static MIPS: Info = Info {
    name: "MIPS",
    aliases: &["mips"],
    kind: Kind::Data(&MIPS_DATA),
};

#[cfg(feature = "lexers-modeling")]
pub(crate) static MODELICA_DATA: Data = Data::new(rubricator_data_3::MODELICA);
/// Pygments' `ModelicaLexer`.
#[cfg(feature = "lexers-modeling")]
pub(crate) static MODELICA: Info = Info {
    name: "Modelica",
    aliases: &["modelica"],
    kind: Kind::Data(&MODELICA_DATA),
};

#[cfg(feature = "lexers-modula2")]
pub(crate) static MODULA2_DATA: Data = Data::new(rubricator_data_3::MODULA2);
/// Pygments' `Modula2Lexer`.
#[cfg(feature = "lexers-modula2")]
pub(crate) static MODULA2: Info = Info {
    name: "Modula-2",
    aliases: &["modula2", "m2"],
    kind: Kind::Data(&MODULA2_DATA),
};

#[cfg(feature = "lexers-mojo")]
pub(crate) static MOJO_DATA: Data = Data::new(rubricator_data_3::MOJO);
/// Pygments' `MojoLexer`.
#[cfg(feature = "lexers-mojo")]
pub(crate) static MOJO: Info = Info {
    name: "Mojo",
    aliases: &["mojo", "🔥"],
    kind: Kind::Data(&MOJO_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static MONKEY_DATA: Data = Data::new(rubricator_data_1::MONKEY);
/// Pygments' `MonkeyLexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static MONKEY: Info = Info {
    name: "Monkey",
    aliases: &["monkey"],
    kind: Kind::Data(&MONKEY_DATA),
};

#[cfg(feature = "lexers-monte")]
pub(crate) static MONTE_DATA: Data = Data::new(rubricator_data_3::MONTE);
/// Pygments' `MonteLexer`.
#[cfg(feature = "lexers-monte")]
pub(crate) static MONTE: Info = Info {
    name: "Monte",
    aliases: &["monte"],
    kind: Kind::Data(&MONTE_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static MOOCODE_DATA: Data = Data::new(rubricator_data_4::MOOCODE);
/// Pygments' `MOOCodeLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static MOOCODE: Info = Info {
    name: "MOOCode",
    aliases: &["moocode", "moo"],
    kind: Kind::Data(&MOOCODE_DATA),
};

#[cfg(feature = "lexers-scripting")]
pub(crate) static MOONSCRIPT_DATA: Data = Data::new(rubricator_data_4::MOONSCRIPT);
/// Pygments' `MoonScriptLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static MOONSCRIPT: Info = Info {
    name: "MoonScript",
    aliases: &["moonscript", "moon"],
    kind: Kind::Data(&MOONSCRIPT_DATA),
};

#[cfg(feature = "lexers-mosel")]
pub(crate) static MOSEL_DATA: Data = Data::new(rubricator_data_3::MOSEL);
/// Pygments' `MoselLexer`.
#[cfg(feature = "lexers-mosel")]
pub(crate) static MOSEL: Info = Info {
    name: "Mosel",
    aliases: &["mosel"],
    kind: Kind::Data(&MOSEL_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static MOZHASHPREPROC_DATA: Data = Data::new(rubricator_data_3::MOZHASHPREPROC);
/// Pygments' `MozPreprocHashLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static MOZHASHPREPROC: Info = Info {
    name: "mozhashpreproc",
    aliases: &["mozhashpreproc"],
    kind: Kind::Data(&MOZHASHPREPROC_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static MOZPERCENTPREPROC_DATA: Data = Data::new(rubricator_data_3::MOZPERCENTPREPROC);
/// Pygments' `MozPreprocPercentLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static MOZPERCENTPREPROC: Info = Info {
    name: "mozpercentpreproc",
    aliases: &["mozpercentpreproc"],
    kind: Kind::Data(&MOZPERCENTPREPROC_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static MQL_DATA: Data = Data::new(rubricator_data_1::MQL);
/// Pygments' `MqlLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static MQL: Info = Info {
    name: "MQL",
    aliases: &["mql", "mq4", "mq5", "mql4", "mql5"],
    kind: Kind::Data(&MQL_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static MSCGEN_DATA: Data = Data::new(rubricator_data_2::MSCGEN);
/// Pygments' `MscgenLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static MSCGEN: Info = Info {
    name: "Mscgen",
    aliases: &["mscgen", "msc"],
    kind: Kind::Data(&MSCGEN_DATA),
};

#[cfg(feature = "lexers-algebra")]
pub(crate) static MUPAD_DATA: Data = Data::new(rubricator_data_1::MUPAD);
/// Pygments' `MuPADLexer`.
#[cfg(feature = "lexers-algebra")]
pub(crate) static MUPAD: Info = Info {
    name: "MuPAD",
    aliases: &["mupad"],
    kind: Kind::Data(&MUPAD_DATA),
};

#[cfg(feature = "lexers-actionscript")]
pub(crate) static MXML_DATA: Data = Data::new(rubricator_data_1::MXML);
/// Pygments' `MxmlLexer`.
#[cfg(feature = "lexers-actionscript")]
pub(crate) static MXML: Info = Info {
    name: "MXML",
    aliases: &["mxml"],
    kind: Kind::Data(&MXML_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static MYGHTY_DATA: Data = Data::new(rubricator_data_4::MYGHTY);
/// Pygments' `MyghtyLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static MYGHTY: Info = Info {
    name: "Myghty",
    aliases: &["myghty"],
    kind: Kind::Data(&MYGHTY_DATA),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static MYSQL_DATA: Data = Data::new(rubricator_data_4::MYSQL);
/// Pygments' `MySqlLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static MYSQL: Info = Info {
    name: "MySQL",
    aliases: &["mysql"],
    kind: Kind::Data(&MYSQL_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static NASM_DATA: Data = Data::new(rubricator_data_1::NASM);
/// Pygments' `NasmLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static NASM: Info = Info {
    name: "NASM",
    aliases: &["nasm"],
    kind: Kind::Data(&NASM_DATA),
};

#[cfg(feature = "lexers-ncl")]
pub(crate) static NCL_DATA: Data = Data::new(rubricator_data_3::NCL);
/// Pygments' `NCLLexer`.
#[cfg(feature = "lexers-ncl")]
pub(crate) static NCL: Info = Info {
    name: "NCL",
    aliases: &["ncl"],
    kind: Kind::Data(&NCL_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static NEMERLE_DATA: Data = Data::new(rubricator_data_2::NEMERLE);
/// Pygments' `NemerleLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static NEMERLE: Info = Info {
    name: "Nemerle",
    aliases: &["nemerle"],
    kind: Kind::Data(&NEMERLE_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static NEMERLE_UNICODELEVEL_FULL_DATA: Data = Data::new(rubricator_data_2::NEMERLE_UNICODELEVEL_FULL);
/// Pygments' `NemerleLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static NEMERLE_UNICODELEVEL_FULL: Info = Info {
    name: "Nemerle",
    aliases: &["nemerle"],
    kind: Kind::Data(&NEMERLE_UNICODELEVEL_FULL_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static NEMERLE_UNICODELEVEL_NONE_DATA: Data = Data::new(rubricator_data_2::NEMERLE_UNICODELEVEL_NONE);
/// Pygments' `NemerleLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static NEMERLE_UNICODELEVEL_NONE: Info = Info {
    name: "Nemerle",
    aliases: &["nemerle"],
    kind: Kind::Data(&NEMERLE_UNICODELEVEL_NONE_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static NESC_DATA: Data = Data::new(rubricator_data_1::NESC);
/// Pygments' `NesCLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static NESC: Info = Info {
    name: "nesC",
    aliases: &["nesc"],
    kind: Kind::Data(&NESC_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static NESTEDTEXT_DATA: Data = Data::new(rubricator_data_1::NESTEDTEXT);
/// Pygments' `NestedTextLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static NESTEDTEXT: Info = Info {
    name: "NestedText",
    aliases: &["nestedtext", "nt"],
    kind: Kind::Data(&NESTEDTEXT_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static NEWLISP_DATA: Data = Data::new(rubricator_data_3::NEWLISP);
/// Pygments' `NewLispLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static NEWLISP: Info = Info {
    name: "NewLisp",
    aliases: &["newlisp"],
    kind: Kind::Data(&NEWLISP_DATA),
};

#[cfg(feature = "lexers-smalltalk")]
pub(crate) static NEWSPEAK_DATA: Data = Data::new(rubricator_data_4::NEWSPEAK);
/// Pygments' `NewspeakLexer`.
#[cfg(feature = "lexers-smalltalk")]
pub(crate) static NEWSPEAK: Info = Info {
    name: "Newspeak",
    aliases: &["newspeak"],
    kind: Kind::Data(&NEWSPEAK_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static NG2_DATA: Data = Data::new(rubricator_data_4::NG2);
/// Pygments' `Angular2Lexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static NG2: Info = Info {
    name: "Angular2",
    aliases: &["ng2"],
    kind: Kind::Data(&NG2_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static NGINX_DATA: Data = Data::new(rubricator_data_1::NGINX);
/// Pygments' `NginxConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static NGINX: Info = Info {
    name: "Nginx configuration file",
    aliases: &["nginx"],
    kind: Kind::Data(&NGINX_DATA),
};

#[cfg(feature = "lexers-nimrod")]
pub(crate) static NIMROD_DATA: Data = Data::new(rubricator_data_3::NIMROD);
/// Pygments' `NimrodLexer`.
#[cfg(feature = "lexers-nimrod")]
pub(crate) static NIMROD: Info = Info {
    name: "Nimrod",
    aliases: &["nimrod", "nim"],
    kind: Kind::Data(&NIMROD_DATA),
};

#[cfg(feature = "lexers-nit")]
pub(crate) static NIT_DATA: Data = Data::new(rubricator_data_3::NIT);
/// Pygments' `NitLexer`.
#[cfg(feature = "lexers-nit")]
pub(crate) static NIT: Info = Info {
    name: "Nit",
    aliases: &["nit"],
    kind: Kind::Data(&NIT_DATA),
};

#[cfg(feature = "nixos")]
pub(crate) static NIXOS_DATA: Data = Data::new(include_bytes!("nixos.bin"));
/// Pygments' `NixLexer`.
#[cfg(feature = "nixos")]
pub(crate) static NIXOS: Info = Info {
    name: "Nix",
    aliases: &["nixos", "nix"],
    kind: Kind::Data(&NIXOS_DATA),
};

/// Pygments' `NodeConsoleLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static NODEJSREPL: Info = Info {
    name: "Node.js REPL console session",
    aliases: &["nodejsrepl"],
    kind: Kind::Native(crate::custom::sessions::nodejsrepl),
};

#[cfg(feature = "lexers-textfmts")]
pub(crate) static NOTMUCH_DATA: Data = Data::new(rubricator_data_4::NOTMUCH);
/// Pygments' `NotmuchLexer`.
#[cfg(feature = "lexers-textfmts")]
pub(crate) static NOTMUCH: Info = Info {
    name: "Notmuch",
    aliases: &["notmuch"],
    kind: Kind::Data(&NOTMUCH_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static NSIS_DATA: Data = Data::new(rubricator_data_2::NSIS);
/// Pygments' `NSISLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static NSIS: Info = Info {
    name: "NSIS",
    aliases: &["nsis", "nsi", "nsh"],
    kind: Kind::Data(&NSIS_DATA),
};

#[cfg(feature = "lexers-numbair")]
pub(crate) static NUMBA_IR_DATA: Data = Data::new(rubricator_data_3::NUMBA_IR);
/// Pygments' `NumbaIRLexer`.
#[cfg(feature = "lexers-numbair")]
pub(crate) static NUMBA_IR: Info = Info {
    name: "Numba_IR",
    aliases: &["numba_ir", "numbair"],
    kind: Kind::Data(&NUMBA_IR_DATA),
};

#[cfg(feature = "lexers-python")]
pub(crate) static NUMPY_DATA: Data = Data::new(rubricator_data_4::NUMPY);
/// Pygments' `NumPyLexer`.
#[cfg(feature = "lexers-python")]
pub(crate) static NUMPY: Info = Info {
    name: "NumPy",
    aliases: &["numpy"],
    kind: Kind::Data(&NUMPY_DATA),
};

#[cfg(feature = "lexers-smv")]
pub(crate) static NUSMV_DATA: Data = Data::new(rubricator_data_4::NUSMV);
/// Pygments' `NuSMVLexer`.
#[cfg(feature = "lexers-smv")]
pub(crate) static NUSMV: Info = Info {
    name: "NuSMV",
    aliases: &["nusmv"],
    kind: Kind::Data(&NUSMV_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static OBJDUMP_DATA: Data = Data::new(rubricator_data_1::OBJDUMP);
/// Pygments' `ObjdumpLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static OBJDUMP: Info = Info {
    name: "objdump",
    aliases: &["objdump"],
    kind: Kind::Data(&OBJDUMP_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static OBJDUMP_NASM_DATA: Data = Data::new(rubricator_data_1::OBJDUMP_NASM);
/// Pygments' `NasmObjdumpLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static OBJDUMP_NASM: Info = Info {
    name: "objdump-nasm",
    aliases: &["objdump-nasm"],
    kind: Kind::Data(&OBJDUMP_NASM_DATA),
};

#[cfg(any(feature = "lexers-objective", feature = "lexers-parsers"))]
pub(crate) static OBJECTIVE_C_DATA: Data = Data::new(rubricator_data_3::OBJECTIVE_C);
/// Pygments' `ObjectiveCLexer`.
#[cfg(feature = "lexers-objective")]
pub(crate) static OBJECTIVE_C: Info = Info {
    name: "Objective-C",
    aliases: &["objective-c", "objectivec", "obj-c", "objc"],
    kind: Kind::Data(&OBJECTIVE_C_DATA),
};

#[cfg(any(feature = "lexers-objective", feature = "lexers-parsers"))]
pub(crate) static OBJECTIVE_C___DATA: Data = Data::new(rubricator_data_3::OBJECTIVE_C__);
/// Pygments' `ObjectiveCppLexer`.
#[cfg(feature = "lexers-objective")]
pub(crate) static OBJECTIVE_C__: Info = Info {
    name: "Objective-C++",
    aliases: &["objective-c++", "objectivec++", "obj-c++", "objc++"],
    kind: Kind::Data(&OBJECTIVE_C___DATA),
};

#[cfg(feature = "lexers-javascript")]
pub(crate) static OBJECTIVE_J_DATA: Data = Data::new(rubricator_data_2::OBJECTIVE_J);
/// Pygments' `ObjectiveJLexer`.
#[cfg(feature = "lexers-javascript")]
pub(crate) static OBJECTIVE_J: Info = Info {
    name: "Objective-J",
    aliases: &["objective-j", "objectivej", "obj-j", "objj"],
    kind: Kind::Data(&OBJECTIVE_J_DATA),
};

#[cfg(feature = "lexers-ml")]
pub(crate) static OCAML_DATA: Data = Data::new(rubricator_data_3::OCAML);
/// Pygments' `OcamlLexer`.
#[cfg(feature = "lexers-ml")]
pub(crate) static OCAML: Info = Info {
    name: "OCaml",
    aliases: &["ocaml"],
    kind: Kind::Data(&OCAML_DATA),
};

#[cfg(feature = "lexers-matlab")]
pub(crate) static OCTAVE_DATA: Data = Data::new(rubricator_data_3::OCTAVE);
/// Pygments' `OctaveLexer`.
#[cfg(feature = "lexers-matlab")]
pub(crate) static OCTAVE: Info = Info {
    name: "Octave",
    aliases: &["octave"],
    kind: Kind::Data(&OCTAVE_DATA),
};

#[cfg(feature = "lexers-archetype")]
pub(crate) static ODIN_DATA: Data = Data::new(rubricator_data_1::ODIN);
/// Pygments' `OdinLexer`.
#[cfg(feature = "lexers-archetype")]
pub(crate) static ODIN: Info = Info {
    name: "ODIN",
    aliases: &["odin"],
    kind: Kind::Data(&ODIN_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static OMG_IDL_DATA: Data = Data::new(rubricator_data_1::OMG_IDL);
/// Pygments' `OmgIdlLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static OMG_IDL: Info = Info {
    name: "OMG Interface Definition Language",
    aliases: &["omg-idl"],
    kind: Kind::Data(&OMG_IDL_DATA),
};

#[cfg(feature = "lexers-ooc")]
pub(crate) static OOC_DATA: Data = Data::new(rubricator_data_3::OOC);
/// Pygments' `OocLexer`.
#[cfg(feature = "lexers-ooc")]
pub(crate) static OOC: Info = Info {
    name: "Ooc",
    aliases: &["ooc"],
    kind: Kind::Data(&OOC_DATA),
};

#[cfg(feature = "lexers-ml")]
pub(crate) static OPA_DATA: Data = Data::new(rubricator_data_3::OPA);
/// Pygments' `OpaLexer`.
#[cfg(feature = "lexers-ml")]
pub(crate) static OPA: Info = Info {
    name: "Opa",
    aliases: &["opa"],
    kind: Kind::Data(&OPA_DATA),
};

#[cfg(feature = "lexers-business")]
pub(crate) static OPENEDGE_DATA: Data = Data::new(rubricator_data_1::OPENEDGE);
/// Pygments' `OpenEdgeLexer`.
#[cfg(feature = "lexers-business")]
pub(crate) static OPENEDGE: Info = Info {
    name: "OpenEdge ABL",
    aliases: &["openedge", "abl", "progress"],
    kind: Kind::Data(&OPENEDGE_DATA),
};

#[cfg(feature = "lexers-openscad")]
pub(crate) static OPENSCAD_DATA: Data = Data::new(rubricator_data_3::OPENSCAD);
/// Pygments' `OpenScadLexer`.
#[cfg(feature = "lexers-openscad")]
pub(crate) static OPENSCAD: Info = Info {
    name: "OpenSCAD",
    aliases: &["openscad"],
    kind: Kind::Data(&OPENSCAD_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static ORG_DATA: Data = Data::new(rubricator_data_3::ORG);
/// Pygments' `OrgLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static ORG: Info = Info {
    name: "Org Mode",
    aliases: &["org", "orgmode", "org-mode"],
    kind: Kind::Data(&ORG_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static PACMANCONF_DATA: Data = Data::new(rubricator_data_1::PACMANCONF);
/// Pygments' `PacmanConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static PACMANCONF: Info = Info {
    name: "PacmanConf",
    aliases: &["pacmanconf"],
    kind: Kind::Data(&PACMANCONF_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static PAN_DATA: Data = Data::new(rubricator_data_2::PAN);
/// Pygments' `PanLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static PAN: Info = Info {
    name: "Pan",
    aliases: &["pan"],
    kind: Kind::Data(&PAN_DATA),
};

#[cfg(feature = "lexers-parasail")]
pub(crate) static PARASAIL_DATA: Data = Data::new(rubricator_data_4::PARASAIL);
/// Pygments' `ParaSailLexer`.
#[cfg(feature = "lexers-parasail")]
pub(crate) static PARASAIL: Info = Info {
    name: "ParaSail",
    aliases: &["parasail"],
    kind: Kind::Data(&PARASAIL_DATA),
};

#[cfg(feature = "lexers-pawn")]
pub(crate) static PAWN_DATA: Data = Data::new(rubricator_data_4::PAWN);
/// Pygments' `PawnLexer`.
#[cfg(feature = "lexers-pawn")]
pub(crate) static PAWN: Info = Info {
    name: "Pawn",
    aliases: &["pawn"],
    kind: Kind::Data(&PAWN_DATA),
};

#[cfg(feature = "lexers-pddl")]
pub(crate) static PDDL_DATA: Data = Data::new(rubricator_data_4::PDDL);
/// Pygments' `PddlLexer`.
#[cfg(feature = "lexers-pddl")]
pub(crate) static PDDL: Info = Info {
    name: "PDDL",
    aliases: &["pddl"],
    kind: Kind::Data(&PDDL_DATA),
};

#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static PEG_DATA: Data = Data::new(rubricator_data_2::PEG);
/// Pygments' `PegLexer`.
#[cfg(feature = "lexers-grammar_notation")]
pub(crate) static PEG: Info = Info {
    name: "PEG",
    aliases: &["peg"],
    kind: Kind::Data(&PEG_DATA),
};

#[cfg(any(feature = "lexers-parsers", feature = "lexers-templates", feature = "perl"))]
pub(crate) static PERL_DATA: Data = Data::new(include_bytes!("perl.bin"));
/// Pygments' `PerlLexer`.
#[cfg(feature = "perl")]
pub(crate) static PERL: Info = Info {
    name: "Perl",
    aliases: &["perl", "pl"],
    kind: Kind::Data(&PERL_DATA),
};

#[cfg(feature = "lexers-perl")]
pub(crate) static PERL6_DATA: Data = Data::new(rubricator_data_4::PERL6);
/// Pygments' `Perl6Lexer`.
#[cfg(feature = "lexers-perl")]
pub(crate) static PERL6: Info = Info {
    name: "Perl6",
    aliases: &["perl6", "pl6", "raku"],
    kind: Kind::Data(&PERL6_DATA),
};

#[cfg(feature = "lexers-phix")]
pub(crate) static PHIX_DATA: Data = Data::new(rubricator_data_4::PHIX);
/// Pygments' `PhixLexer`.
#[cfg(feature = "lexers-phix")]
pub(crate) static PHIX: Info = Info {
    name: "Phix",
    aliases: &["phix"],
    kind: Kind::Data(&PHIX_DATA),
};

#[cfg(any(feature = "lexers-templates", feature = "php"))]
pub(crate) static PHP_DATA: Data = Data::new(include_bytes!("php.bin"));
/// Pygments' `PhpLexer`.
#[cfg(feature = "php")]
pub(crate) static PHP: Info = Info {
    name: "PHP",
    aliases: &["php", "php3", "php4", "php5"],
    kind: Kind::Data(&PHP_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static PIG_DATA: Data = Data::new(rubricator_data_2::PIG);
/// Pygments' `PigLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static PIG: Info = Info {
    name: "Pig",
    aliases: &["pig"],
    kind: Kind::Data(&PIG_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static PIKE_DATA: Data = Data::new(rubricator_data_1::PIKE);
/// Pygments' `PikeLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static PIKE: Info = Info {
    name: "Pike",
    aliases: &["pike"],
    kind: Kind::Data(&PIKE_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static PKGCONFIG_DATA: Data = Data::new(rubricator_data_1::PKGCONFIG);
/// Pygments' `PkgConfigLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static PKGCONFIG: Info = Info {
    name: "PkgConfig",
    aliases: &["pkgconfig"],
    kind: Kind::Data(&PKGCONFIG_DATA),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static PLPGSQL_DATA: Data = Data::new(rubricator_data_4::PLPGSQL);
/// Pygments' `PlPgsqlLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static PLPGSQL: Info = Info {
    name: "PL/pgSQL",
    aliases: &["plpgsql"],
    kind: Kind::Data(&PLPGSQL_DATA),
};

#[cfg(feature = "lexers-pointless")]
pub(crate) static POINTLESS_DATA: Data = Data::new(rubricator_data_4::POINTLESS);
/// Pygments' `PointlessLexer`.
#[cfg(feature = "lexers-pointless")]
pub(crate) static POINTLESS: Info = Info {
    name: "Pointless",
    aliases: &["pointless"],
    kind: Kind::Data(&POINTLESS_DATA),
};

#[cfg(feature = "lexers-pony")]
pub(crate) static PONY_DATA: Data = Data::new(rubricator_data_4::PONY);
/// Pygments' `PonyLexer`.
#[cfg(feature = "lexers-pony")]
pub(crate) static PONY: Info = Info {
    name: "Pony",
    aliases: &["pony"],
    kind: Kind::Data(&PONY_DATA),
};

/// Pygments' `PortugolLexer`.
#[cfg(feature = "lexers-pascal")]
pub(crate) static PORTUGOL: Info = Info {
    name: "Portugol",
    aliases: &["portugol"],
    kind: Kind::Native(crate::custom::pascal::portugol),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static POSTGRES_EXPLAIN_DATA: Data = Data::new(rubricator_data_4::POSTGRES_EXPLAIN);
/// Pygments' `PostgresExplainLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static POSTGRES_EXPLAIN: Info = Info {
    name: "PostgreSQL EXPLAIN dialect",
    aliases: &["postgres-explain"],
    kind: Kind::Data(&POSTGRES_EXPLAIN_DATA),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static POSTGRESQL_DATA: Data = Data::new(rubricator_data_4::POSTGRESQL);
/// Pygments' `PostgresLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static POSTGRESQL: Info = Info {
    name: "PostgreSQL SQL dialect",
    aliases: &["postgresql", "postgres"],
    kind: Kind::Data(&POSTGRESQL_DATA),
};

#[cfg(feature = "lexers-graphics")]
pub(crate) static POSTSCRIPT_DATA: Data = Data::new(rubricator_data_2::POSTSCRIPT);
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

#[cfg(feature = "lexers-graphics")]
pub(crate) static POV_DATA: Data = Data::new(rubricator_data_2::POV);
/// Pygments' `PovrayLexer`.
#[cfg(feature = "lexers-graphics")]
pub(crate) static POV: Info = Info {
    name: "POVRay",
    aliases: &["pov"],
    kind: Kind::Data(&POV_DATA),
};

#[cfg(feature = "powershell")]
pub(crate) static POWERSHELL_DATA: Data = Data::new(include_bytes!("powershell.bin"));
/// Pygments' `PowerShellLexer`.
#[cfg(feature = "powershell")]
pub(crate) static POWERSHELL: Info = Info {
    name: "PowerShell",
    aliases: &["powershell", "pwsh", "posh", "ps1", "psm1"],
    kind: Kind::Data(&POWERSHELL_DATA),
};

#[cfg(feature = "lexers-praat")]
pub(crate) static PRAAT_DATA: Data = Data::new(rubricator_data_4::PRAAT);
/// Pygments' `PraatLexer`.
#[cfg(feature = "lexers-praat")]
pub(crate) static PRAAT: Info = Info {
    name: "Praat",
    aliases: &["praat"],
    kind: Kind::Data(&PRAAT_DATA),
};

#[cfg(feature = "lexers-procfile")]
pub(crate) static PROCFILE_DATA: Data = Data::new(rubricator_data_4::PROCFILE);
/// Pygments' `ProcfileLexer`.
#[cfg(feature = "lexers-procfile")]
pub(crate) static PROCFILE: Info = Info {
    name: "Procfile",
    aliases: &["procfile"],
    kind: Kind::Data(&PROCFILE_DATA),
};

#[cfg(feature = "lexers-prolog")]
pub(crate) static PROLOG_DATA: Data = Data::new(rubricator_data_4::PROLOG);
/// Pygments' `PrologLexer`.
#[cfg(feature = "lexers-prolog")]
pub(crate) static PROLOG: Info = Info {
    name: "Prolog",
    aliases: &["prolog"],
    kind: Kind::Data(&PROLOG_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static PROMELA_DATA: Data = Data::new(rubricator_data_1::PROMELA);
/// Pygments' `PromelaLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static PROMELA: Info = Info {
    name: "Promela",
    aliases: &["promela"],
    kind: Kind::Data(&PROMELA_DATA),
};

#[cfg(feature = "lexers-promql")]
pub(crate) static PROMQL_DATA: Data = Data::new(rubricator_data_4::PROMQL);
/// Pygments' `PromQLLexer`.
#[cfg(feature = "lexers-promql")]
pub(crate) static PROMQL: Info = Info {
    name: "PromQL",
    aliases: &["promql"],
    kind: Kind::Data(&PROMQL_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static PROPERTIES_DATA: Data = Data::new(rubricator_data_1::PROPERTIES);
/// Pygments' `PropertiesLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static PROPERTIES: Info = Info {
    name: "Properties",
    aliases: &["properties", "jproperties"],
    kind: Kind::Data(&PROPERTIES_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static PROTOBUF_DATA: Data = Data::new(rubricator_data_2::PROTOBUF);
/// Pygments' `ProtoBufLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static PROTOBUF: Info = Info {
    name: "Protocol Buffer",
    aliases: &["protobuf", "proto"],
    kind: Kind::Data(&PROTOBUF_DATA),
};

#[cfg(feature = "lexers-prql")]
pub(crate) static PRQL_DATA: Data = Data::new(rubricator_data_4::PRQL);
/// Pygments' `PrqlLexer`.
#[cfg(feature = "lexers-prql")]
pub(crate) static PRQL: Info = Info {
    name: "PRQL",
    aliases: &["prql"],
    kind: Kind::Data(&PRQL_DATA),
};

/// Pygments' `PostgresConsoleLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static PSQL: Info = Info {
    name: "PostgreSQL console (psql)",
    aliases: &["psql", "postgresql-console", "postgres-console"],
    kind: Kind::Native(crate::custom::sessions::psql),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static PSQL_REGEX_DATA: Data = Data::new(rubricator_data_4::PSQL_REGEX);
/// Pygments' `PsqlRegexLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static PSQL_REGEX: Info = Info {
    name: "PostgreSQL console - regexp based lexer",
    aliases: &[],
    kind: Kind::Data(&PSQL_REGEX_DATA),
};

/// Pygments' `PsyshConsoleLexer`.
#[cfg(feature = "lexers-php")]
pub(crate) static PSYSH: Info = Info {
    name: "PsySH console session for PHP",
    aliases: &["psysh"],
    kind: Kind::Native(crate::custom::sessions::psysh),
};

#[cfg(feature = "lexers-ptx")]
pub(crate) static PTX_DATA: Data = Data::new(rubricator_data_4::PTX);
/// Pygments' `PtxLexer`.
#[cfg(feature = "lexers-ptx")]
pub(crate) static PTX: Info = Info {
    name: "PTX",
    aliases: &["ptx"],
    kind: Kind::Data(&PTX_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static PUG_DATA: Data = Data::new(rubricator_data_2::PUG);
/// Pygments' `PugLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static PUG: Info = Info {
    name: "Pug",
    aliases: &["pug", "jade"],
    kind: Kind::Data(&PUG_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static PUPPET_DATA: Data = Data::new(rubricator_data_2::PUPPET);
/// Pygments' `PuppetLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static PUPPET: Info = Info {
    name: "Puppet",
    aliases: &["puppet"],
    kind: Kind::Data(&PUPPET_DATA),
};

#[cfg(feature = "lexers-purescript")]
pub(crate) static PURESCRIPT_DATA: Data = Data::new(rubricator_data_4::PURESCRIPT);
/// Pygments' `PureScriptLexer`.
#[cfg(feature = "lexers-purescript")]
pub(crate) static PURESCRIPT: Info = Info {
    name: "PureScript",
    aliases: &["purescript", "purs"],
    kind: Kind::Data(&PURESCRIPT_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static PWSH_SESSION_DATA: Data = Data::new(rubricator_data_4::PWSH_SESSION);
/// Pygments' `PowerShellSessionLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static PWSH_SESSION: Info = Info {
    name: "PowerShell Session",
    aliases: &["pwsh-session", "ps1con"],
    kind: Kind::Native(crate::custom::sessions::pwsh_session),
};

/// Pygments' `PythonUL4Lexer`.
#[cfg(feature = "lexers-ul4")]
pub(crate) static PY_UL4: Info = Info {
    name: "Python+UL4",
    aliases: &["py+ul4"],
    kind: Kind::Delegate {
        root: &PYTHON,
        language: &UL4,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-python")]
pub(crate) static PY2TB_DATA: Data = Data::new(rubricator_data_4::PY2TB);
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

#[cfg(feature = "lexers-console")]
pub(crate) static PYPYLOG_DATA: Data = Data::new(rubricator_data_1::PYPYLOG);
/// Pygments' `PyPyLogLexer`.
#[cfg(feature = "lexers-console")]
pub(crate) static PYPYLOG: Info = Info {
    name: "PyPy Log",
    aliases: &["pypylog", "pypy"],
    kind: Kind::Data(&PYPYLOG_DATA),
};

#[cfg(any(feature = "lexers-python", feature = "pytb"))]
pub(crate) static PYTB_DATA: Data = Data::new(include_bytes!("pytb.bin"));
/// Pygments' `PythonTracebackLexer`.
#[cfg(feature = "pytb")]
pub(crate) static PYTB: Info = Info {
    name: "Python Traceback",
    aliases: &["pytb", "py3tb"],
    kind: Kind::Data(&PYTB_DATA),
};

#[cfg(any(feature = "lexers-csound", feature = "lexers-python", feature = "lexers-textedit", feature = "lexers-ul4", feature = "python"))]
pub(crate) static PYTHON_DATA: Data = Data::new(include_bytes!("python.bin"));
/// Pygments' `PythonLexer`.
#[cfg(feature = "python")]
pub(crate) static PYTHON: Info = Info {
    name: "Python",
    aliases: &["python", "py", "sage", "python3", "py3", "bazel", "starlark", "pyi"],
    kind: Kind::Data(&PYTHON_DATA),
};

#[cfg(feature = "lexers-python")]
pub(crate) static PYTHON2_DATA: Data = Data::new(rubricator_data_4::PYTHON2);
/// Pygments' `Python2Lexer`.
#[cfg(feature = "lexers-python")]
pub(crate) static PYTHON2: Info = Info {
    name: "Python 2.x",
    aliases: &["python2", "py2"],
    kind: Kind::Data(&PYTHON2_DATA),
};

#[cfg(feature = "lexers-q")]
pub(crate) static Q_DATA: Data = Data::new(rubricator_data_4::Q);
/// Pygments' `QLexer`.
#[cfg(feature = "lexers-q")]
pub(crate) static Q: Info = Info {
    name: "Q",
    aliases: &["q"],
    kind: Kind::Data(&Q_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static QBASIC_DATA: Data = Data::new(rubricator_data_1::QBASIC);
/// Pygments' `QBasicLexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static QBASIC: Info = Info {
    name: "QBasic",
    aliases: &["qbasic", "basic"],
    kind: Kind::Data(&QBASIC_DATA),
};

#[cfg(feature = "lexers-qlik")]
pub(crate) static QLIK_DATA: Data = Data::new(rubricator_data_4::QLIK);
/// Pygments' `QlikLexer`.
#[cfg(feature = "lexers-qlik")]
pub(crate) static QLIK: Info = Info {
    name: "Qlik",
    aliases: &["qlik", "qlikview", "qliksense", "qlikscript"],
    kind: Kind::Data(&QLIK_DATA),
};

#[cfg(feature = "lexers-webmisc")]
pub(crate) static QML_DATA: Data = Data::new(rubricator_data_4::QML);
/// Pygments' `QmlLexer`.
#[cfg(feature = "lexers-webmisc")]
pub(crate) static QML: Info = Info {
    name: "QML",
    aliases: &["qml", "qbs"],
    kind: Kind::Data(&QML_DATA),
};

#[cfg(feature = "lexers-qvt")]
pub(crate) static QVTO_DATA: Data = Data::new(rubricator_data_4::QVTO);
/// Pygments' `QVToLexer`.
#[cfg(feature = "lexers-qvt")]
pub(crate) static QVTO: Info = Info {
    name: "QVTO",
    aliases: &["qvto", "qvt"],
    kind: Kind::Data(&QVTO_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static RACKET_DATA: Data = Data::new(rubricator_data_3::RACKET);
/// Pygments' `RacketLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static RACKET: Info = Info {
    name: "Racket",
    aliases: &["racket", "rkt"],
    kind: Kind::Data(&RACKET_DATA),
};

#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_DATA: Data = Data::new(rubricator_data_4::RAGEL);
/// Pygments' `RagelLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL: Info = Info {
    name: "Ragel",
    aliases: &["ragel"],
    kind: Kind::Data(&RAGEL_DATA),
};

/// Pygments' `RagelCLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_C: Info = Info {
    name: "Ragel in C Host",
    aliases: &["ragel-c"],
    kind: Kind::Delegate {
        root: &C,
        language: &RAGEL_EM,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `RagelCppLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_CPP: Info = Info {
    name: "Ragel in CPP Host",
    aliases: &["ragel-cpp"],
    kind: Kind::Delegate {
        root: &CPP,
        language: &RAGEL_EM,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `RagelDLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_D: Info = Info {
    name: "Ragel in D Host",
    aliases: &["ragel-d"],
    kind: Kind::Delegate {
        root: &D,
        language: &RAGEL_EM,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_EM_DATA: Data = Data::new(rubricator_data_4::RAGEL_EM);
/// Pygments' `RagelEmbeddedLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_EM: Info = Info {
    name: "Embedded Ragel",
    aliases: &["ragel-em"],
    kind: Kind::Data(&RAGEL_EM_DATA),
};

/// Pygments' `RagelJavaLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_JAVA: Info = Info {
    name: "Ragel in Java Host",
    aliases: &["ragel-java"],
    kind: Kind::Delegate {
        root: &JAVA,
        language: &RAGEL_EM,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `RagelObjectiveCLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_OBJC: Info = Info {
    name: "Ragel in Objective C Host",
    aliases: &["ragel-objc"],
    kind: Kind::Delegate {
        root: &OBJECTIVE_C,
        language: &RAGEL_EM,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `RagelRubyLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static RAGEL_RUBY: Info = Info {
    name: "Ragel in Ruby Host",
    aliases: &["ragel-ruby", "ragel-rb"],
    kind: Kind::Delegate {
        root: &RUBY,
        language: &RAGEL_EM,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-ruby")]
pub(crate) static RBCON_DATA: Data = Data::new(rubricator_data_4::RBCON);
/// Pygments' `RubyConsoleLexer`.
#[cfg(feature = "lexers-ruby")]
pub(crate) static RBCON: Info = Info {
    name: "Ruby irb session",
    aliases: &["rbcon", "irb"],
    kind: Kind::Native(crate::custom::sessions::rbcon),
};

/// Pygments' `RConsoleLexer`.
#[cfg(feature = "lexers-r")]
pub(crate) static RCONSOLE: Info = Info {
    name: "RConsole",
    aliases: &["rconsole", "rout"],
    kind: Kind::Native(crate::custom::sessions::rconsole),
};

#[cfg(feature = "lexers-r")]
pub(crate) static RD_DATA: Data = Data::new(rubricator_data_4::RD);
/// Pygments' `RdLexer`.
#[cfg(feature = "lexers-r")]
pub(crate) static RD: Info = Info {
    name: "Rd",
    aliases: &["rd"],
    kind: Kind::Data(&RD_DATA),
};

#[cfg(feature = "lexers-ml")]
pub(crate) static REASONML_DATA: Data = Data::new(rubricator_data_3::REASONML);
/// Pygments' `ReasonLexer`.
#[cfg(feature = "lexers-ml")]
pub(crate) static REASONML: Info = Info {
    name: "ReasonML",
    aliases: &["reasonml", "reason"],
    kind: Kind::Data(&REASONML_DATA),
};

#[cfg(feature = "lexers-rebol")]
pub(crate) static REBOL_DATA: Data = Data::new(rubricator_data_4::REBOL);
/// Pygments' `RebolLexer`.
#[cfg(feature = "lexers-rebol")]
pub(crate) static REBOL: Info = Info {
    name: "REBOL",
    aliases: &["rebol"],
    kind: Kind::Data(&REBOL_DATA),
};

#[cfg(feature = "lexers-rebol")]
pub(crate) static RED_DATA: Data = Data::new(rubricator_data_4::RED);
/// Pygments' `RedLexer`.
#[cfg(feature = "lexers-rebol")]
pub(crate) static RED: Info = Info {
    name: "Red",
    aliases: &["red", "red/system"],
    kind: Kind::Data(&RED_DATA),
};

#[cfg(feature = "lexers-esoteric")]
pub(crate) static REDCODE_DATA: Data = Data::new(rubricator_data_2::REDCODE);
/// Pygments' `RedcodeLexer`.
#[cfg(feature = "lexers-esoteric")]
pub(crate) static REDCODE: Info = Info {
    name: "Redcode",
    aliases: &["redcode"],
    kind: Kind::Data(&REDCODE_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static REGISTRY_DATA: Data = Data::new(rubricator_data_1::REGISTRY);
/// Pygments' `RegeditLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static REGISTRY: Info = Info {
    name: "reg",
    aliases: &["registry"],
    kind: Kind::Data(&REGISTRY_DATA),
};

#[cfg(feature = "lexers-rego")]
pub(crate) static REGO_DATA: Data = Data::new(rubricator_data_4::REGO);
/// Pygments' `RegoLexer`.
#[cfg(feature = "lexers-rego")]
pub(crate) static REGO: Info = Info {
    name: "Rego",
    aliases: &["rego"],
    kind: Kind::Data(&REGO_DATA),
};

#[cfg(feature = "lexers-rell")]
pub(crate) static RELL_DATA: Data = Data::new(rubricator_data_4::RELL);
/// Pygments' `RellLexer`.
#[cfg(feature = "lexers-rell")]
pub(crate) static RELL: Info = Info {
    name: "Rell",
    aliases: &["rell"],
    kind: Kind::Data(&RELL_DATA),
};

#[cfg(feature = "lexers-resource")]
pub(crate) static RESOURCEBUNDLE_DATA: Data = Data::new(rubricator_data_4::RESOURCEBUNDLE);
/// Pygments' `ResourceLexer`.
#[cfg(feature = "lexers-resource")]
pub(crate) static RESOURCEBUNDLE: Info = Info {
    name: "ResourceBundle",
    aliases: &["resourcebundle", "resource"],
    kind: Kind::Data(&RESOURCEBUNDLE_DATA),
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

#[cfg(feature = "lexers-scripting")]
pub(crate) static REXX_DATA: Data = Data::new(rubricator_data_4::REXX);
/// Pygments' `RexxLexer`.
#[cfg(feature = "lexers-scripting")]
pub(crate) static REXX: Info = Info {
    name: "Rexx",
    aliases: &["rexx", "arexx"],
    kind: Kind::Data(&REXX_DATA),
};

/// Pygments' `RhtmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static RHTML: Info = Info {
    name: "RHTML",
    aliases: &["rhtml", "html+erb", "html+ruby"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &ERB,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-ride")]
pub(crate) static RIDE_DATA: Data = Data::new(rubricator_data_4::RIDE);
/// Pygments' `RideLexer`.
#[cfg(feature = "lexers-ride")]
pub(crate) static RIDE: Info = Info {
    name: "Ride",
    aliases: &["ride"],
    kind: Kind::Data(&RIDE_DATA),
};

#[cfg(feature = "lexers-rita")]
pub(crate) static RITA_DATA: Data = Data::new(rubricator_data_4::RITA);
/// Pygments' `RitaLexer`.
#[cfg(feature = "lexers-rita")]
pub(crate) static RITA: Info = Info {
    name: "Rita",
    aliases: &["rita"],
    kind: Kind::Data(&RITA_DATA),
};

#[cfg(feature = "lexers-rnc")]
pub(crate) static RNG_COMPACT_DATA: Data = Data::new(rubricator_data_4::RNG_COMPACT);
/// Pygments' `RNCCompactLexer`.
#[cfg(feature = "lexers-rnc")]
pub(crate) static RNG_COMPACT: Info = Info {
    name: "Relax-NG Compact",
    aliases: &["rng-compact", "rnc"],
    kind: Kind::Data(&RNG_COMPACT_DATA),
};

#[cfg(feature = "lexers-roboconf")]
pub(crate) static ROBOCONF_GRAPH_DATA: Data = Data::new(rubricator_data_4::ROBOCONF_GRAPH);
/// Pygments' `RoboconfGraphLexer`.
#[cfg(feature = "lexers-roboconf")]
pub(crate) static ROBOCONF_GRAPH: Info = Info {
    name: "Roboconf Graph",
    aliases: &["roboconf-graph"],
    kind: Kind::Data(&ROBOCONF_GRAPH_DATA),
};

#[cfg(feature = "lexers-roboconf")]
pub(crate) static ROBOCONF_INSTANCES_DATA: Data = Data::new(rubricator_data_4::ROBOCONF_INSTANCES);
/// Pygments' `RoboconfInstancesLexer`.
#[cfg(feature = "lexers-roboconf")]
pub(crate) static ROBOCONF_INSTANCES: Info = Info {
    name: "Roboconf Instances",
    aliases: &["roboconf-instances"],
    kind: Kind::Data(&ROBOCONF_INSTANCES_DATA),
};

/// Pygments' `RobotFrameworkLexer`.
#[cfg(feature = "lexers-robotframework")]
pub(crate) static ROBOTFRAMEWORK: Info = Info {
    name: "RobotFramework",
    aliases: &["robotframework"],
    kind: Kind::Native(crate::custom::robotframework::lex),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static RQL_DATA: Data = Data::new(rubricator_data_4::RQL);
/// Pygments' `RqlLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static RQL: Info = Info {
    name: "RQL",
    aliases: &["rql"],
    kind: Kind::Data(&RQL_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static RSL_DATA: Data = Data::new(rubricator_data_2::RSL);
/// Pygments' `RslLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static RSL: Info = Info {
    name: "RSL",
    aliases: &["rsl"],
    kind: Kind::Data(&RSL_DATA),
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

#[cfg(feature = "lexers-jvm")]
pub(crate) static SARL_DATA: Data = Data::new(rubricator_data_2::SARL);
/// Pygments' `SarlLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static SARL: Info = Info {
    name: "SARL",
    aliases: &["sarl"],
    kind: Kind::Data(&SARL_DATA),
};

#[cfg(feature = "lexers-sas")]
pub(crate) static SAS_DATA: Data = Data::new(rubricator_data_4::SAS);
/// Pygments' `SASLexer`.
#[cfg(feature = "lexers-sas")]
pub(crate) static SAS: Info = Info {
    name: "SAS",
    aliases: &["sas"],
    kind: Kind::Data(&SAS_DATA),
};

#[cfg(feature = "lexers-css")]
pub(crate) static SASS_DATA: Data = Data::new(rubricator_data_1::SASS);
/// Pygments' `SassLexer`.
#[cfg(feature = "lexers-css")]
pub(crate) static SASS: Info = Info {
    name: "Sass",
    aliases: &["sass"],
    kind: Kind::Data(&SASS_DATA),
};

#[cfg(feature = "lexers-savi")]
pub(crate) static SAVI_DATA: Data = Data::new(rubricator_data_4::SAVI);
/// Pygments' `SaviLexer`.
#[cfg(feature = "lexers-savi")]
pub(crate) static SAVI: Info = Info {
    name: "Savi",
    aliases: &["savi"],
    kind: Kind::Data(&SAVI_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static SCALA_DATA: Data = Data::new(rubricator_data_2::SCALA);
/// Pygments' `ScalaLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static SCALA: Info = Info {
    name: "Scala",
    aliases: &["scala"],
    kind: Kind::Data(&SCALA_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static SCAML_DATA: Data = Data::new(rubricator_data_2::SCAML);
/// Pygments' `ScamlLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static SCAML: Info = Info {
    name: "Scaml",
    aliases: &["scaml"],
    kind: Kind::Data(&SCAML_DATA),
};

#[cfg(feature = "lexers-scdoc")]
pub(crate) static SCDOC_DATA: Data = Data::new(rubricator_data_4::SCDOC);
/// Pygments' `ScdocLexer`.
#[cfg(feature = "lexers-scdoc")]
pub(crate) static SCDOC: Info = Info {
    name: "scdoc",
    aliases: &["scdoc", "scd"],
    kind: Kind::Data(&SCDOC_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static SCHEME_DATA: Data = Data::new(rubricator_data_3::SCHEME);
/// Pygments' `SchemeLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static SCHEME: Info = Info {
    name: "Scheme",
    aliases: &["scheme", "scm"],
    kind: Kind::Data(&SCHEME_DATA),
};

#[cfg(feature = "lexers-matlab")]
pub(crate) static SCILAB_DATA: Data = Data::new(rubricator_data_3::SCILAB);
/// Pygments' `ScilabLexer`.
#[cfg(feature = "lexers-matlab")]
pub(crate) static SCILAB: Info = Info {
    name: "Scilab",
    aliases: &["scilab"],
    kind: Kind::Data(&SCILAB_DATA),
};

#[cfg(feature = "lexers-css")]
pub(crate) static SCSS_DATA: Data = Data::new(rubricator_data_1::SCSS);
/// Pygments' `ScssLexer`.
#[cfg(feature = "lexers-css")]
pub(crate) static SCSS: Info = Info {
    name: "SCSS",
    aliases: &["scss"],
    kind: Kind::Data(&SCSS_DATA),
};

#[cfg(feature = "lexers-textedit")]
pub(crate) static SED_DATA: Data = Data::new(rubricator_data_4::SED);
/// Pygments' `SedLexer`.
#[cfg(feature = "lexers-textedit")]
pub(crate) static SED: Info = Info {
    name: "Sed",
    aliases: &["sed", "gsed", "ssed"],
    kind: Kind::Data(&SED_DATA),
};

#[cfg(feature = "lexers-sgf")]
pub(crate) static SGF_DATA: Data = Data::new(rubricator_data_4::SGF);
/// Pygments' `SmartGameFormatLexer`.
#[cfg(feature = "lexers-sgf")]
pub(crate) static SGF: Info = Info {
    name: "SmartGameFormat",
    aliases: &["sgf"],
    kind: Kind::Data(&SGF_DATA),
};

#[cfg(feature = "lexers-lisp")]
pub(crate) static SHEN_DATA: Data = Data::new(rubricator_data_3::SHEN);
/// Pygments' `ShenLexer`.
#[cfg(feature = "lexers-lisp")]
pub(crate) static SHEN: Info = Info {
    name: "Shen",
    aliases: &["shen"],
    kind: Kind::Data(&SHEN_DATA),
};

#[cfg(feature = "lexers-rdf")]
pub(crate) static SHEXC_DATA: Data = Data::new(rubricator_data_4::SHEXC);
/// Pygments' `ShExCLexer`.
#[cfg(feature = "lexers-rdf")]
pub(crate) static SHEXC: Info = Info {
    name: "ShExC",
    aliases: &["shexc", "shex"],
    kind: Kind::Data(&SHEXC_DATA),
};

#[cfg(feature = "lexers-sieve")]
pub(crate) static SIEVE_DATA: Data = Data::new(rubricator_data_4::SIEVE);
/// Pygments' `SieveLexer`.
#[cfg(feature = "lexers-sieve")]
pub(crate) static SIEVE: Info = Info {
    name: "Sieve",
    aliases: &["sieve"],
    kind: Kind::Data(&SIEVE_DATA),
};

#[cfg(feature = "lexers-verification")]
pub(crate) static SILVER_DATA: Data = Data::new(rubricator_data_4::SILVER);
/// Pygments' `SilverLexer`.
#[cfg(feature = "lexers-verification")]
pub(crate) static SILVER: Info = Info {
    name: "Silver",
    aliases: &["silver"],
    kind: Kind::Data(&SILVER_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static SINGULARITY_DATA: Data = Data::new(rubricator_data_1::SINGULARITY);
/// Pygments' `SingularityLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static SINGULARITY: Info = Info {
    name: "Singularity",
    aliases: &["singularity"],
    kind: Kind::Data(&SINGULARITY_DATA),
};

/// Pygments' `SlashLexer`.
#[cfg(feature = "lexers-slash")]
pub(crate) static SLASH: Info = Info {
    name: "Slash",
    aliases: &["slash"],
    kind: Kind::Delegate {
        root: &HTML,
        language: &SLASH_LANGUAGE,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-slash")]
pub(crate) static SLASH_LANGUAGE_DATA: Data = Data::new(rubricator_data_4::SLASH_LANGUAGE);
/// Pygments' `SlashLanguageLexer`.
#[cfg(feature = "lexers-slash")]
pub(crate) static SLASH_LANGUAGE: Info = Info {
    name: "SlashLanguageLexer",
    aliases: &[],
    kind: Kind::Data(&SLASH_LANGUAGE_DATA),
};

#[cfg(feature = "lexers-webmisc")]
pub(crate) static SLIM_DATA: Data = Data::new(rubricator_data_4::SLIM);
/// Pygments' `SlimLexer`.
#[cfg(feature = "lexers-webmisc")]
pub(crate) static SLIM: Info = Info {
    name: "Slim",
    aliases: &["slim"],
    kind: Kind::Data(&SLIM_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static SLURM_DATA: Data = Data::new(rubricator_data_4::SLURM);
/// Pygments' `SlurmBashLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static SLURM: Info = Info {
    name: "Slurm",
    aliases: &["slurm", "sbatch"],
    kind: Kind::Data(&SLURM_DATA),
};

#[cfg(feature = "lexers-dalvik")]
pub(crate) static SMALI_DATA: Data = Data::new(rubricator_data_2::SMALI);
/// Pygments' `SmaliLexer`.
#[cfg(feature = "lexers-dalvik")]
pub(crate) static SMALI: Info = Info {
    name: "Smali",
    aliases: &["smali"],
    kind: Kind::Data(&SMALI_DATA),
};

#[cfg(feature = "lexers-smalltalk")]
pub(crate) static SMALLTALK_DATA: Data = Data::new(rubricator_data_4::SMALLTALK);
/// Pygments' `SmalltalkLexer`.
#[cfg(feature = "lexers-smalltalk")]
pub(crate) static SMALLTALK: Info = Info {
    name: "Smalltalk",
    aliases: &["smalltalk", "squeak", "st"],
    kind: Kind::Data(&SMALLTALK_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static SMARTY_DATA: Data = Data::new(rubricator_data_4::SMARTY);
/// Pygments' `SmartyLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static SMARTY: Info = Info {
    name: "Smarty",
    aliases: &["smarty"],
    kind: Kind::Data(&SMARTY_DATA),
};

#[cfg(feature = "lexers-smithy")]
pub(crate) static SMITHY_DATA: Data = Data::new(rubricator_data_4::SMITHY);
/// Pygments' `SmithyLexer`.
#[cfg(feature = "lexers-smithy")]
pub(crate) static SMITHY: Info = Info {
    name: "Smithy",
    aliases: &["smithy"],
    kind: Kind::Data(&SMITHY_DATA),
};

#[cfg(feature = "lexers-ml")]
pub(crate) static SML_DATA: Data = Data::new(rubricator_data_3::SML);
/// Pygments' `SMLLexer`.
#[cfg(feature = "lexers-ml")]
pub(crate) static SML: Info = Info {
    name: "Standard ML",
    aliases: &["sml"],
    kind: Kind::Data(&SML_DATA),
};

#[cfg(feature = "lexers-minecraft")]
pub(crate) static SNBT_DATA: Data = Data::new(rubricator_data_3::SNBT);
/// Pygments' `SNBTLexer`.
#[cfg(feature = "lexers-minecraft")]
pub(crate) static SNBT: Info = Info {
    name: "SNBT",
    aliases: &["snbt"],
    kind: Kind::Data(&SNBT_DATA),
};

#[cfg(feature = "lexers-snobol")]
pub(crate) static SNOBOL_DATA: Data = Data::new(rubricator_data_4::SNOBOL);
/// Pygments' `SnobolLexer`.
#[cfg(feature = "lexers-snobol")]
pub(crate) static SNOBOL: Info = Info {
    name: "Snobol",
    aliases: &["snobol"],
    kind: Kind::Data(&SNOBOL_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static SNOWBALL_DATA: Data = Data::new(rubricator_data_2::SNOWBALL);
/// Pygments' `SnowballLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static SNOWBALL: Info = Info {
    name: "Snowball",
    aliases: &["snowball"],
    kind: Kind::Data(&SNOWBALL_DATA),
};

#[cfg(feature = "lexers-solidity")]
pub(crate) static SOLIDITY_DATA: Data = Data::new(rubricator_data_4::SOLIDITY);
/// Pygments' `SolidityLexer`.
#[cfg(feature = "lexers-solidity")]
pub(crate) static SOLIDITY: Info = Info {
    name: "Solidity",
    aliases: &["solidity"],
    kind: Kind::Data(&SOLIDITY_DATA),
};

#[cfg(feature = "lexers-sophia")]
pub(crate) static SOPHIA_DATA: Data = Data::new(rubricator_data_4::SOPHIA);
/// Pygments' `SophiaLexer`.
#[cfg(feature = "lexers-sophia")]
pub(crate) static SOPHIA: Info = Info {
    name: "Sophia",
    aliases: &["sophia"],
    kind: Kind::Data(&SOPHIA_DATA),
};

#[cfg(feature = "lexers-pawn")]
pub(crate) static SP_DATA: Data = Data::new(rubricator_data_4::SP);
/// Pygments' `SourcePawnLexer`.
#[cfg(feature = "lexers-pawn")]
pub(crate) static SP: Info = Info {
    name: "SourcePawn",
    aliases: &["sp"],
    kind: Kind::Data(&SP_DATA),
};

#[cfg(feature = "lexers-rdf")]
pub(crate) static SPARQL_DATA: Data = Data::new(rubricator_data_4::SPARQL);
/// Pygments' `SparqlLexer`.
#[cfg(feature = "lexers-rdf")]
pub(crate) static SPARQL: Info = Info {
    name: "SPARQL",
    aliases: &["sparql"],
    kind: Kind::Data(&SPARQL_DATA),
};

#[cfg(feature = "lexers-installers")]
pub(crate) static SPEC_DATA: Data = Data::new(rubricator_data_2::SPEC);
/// Pygments' `RPMSpecLexer`.
#[cfg(feature = "lexers-installers")]
pub(crate) static SPEC: Info = Info {
    name: "RPMSpec",
    aliases: &["spec"],
    kind: Kind::Data(&SPEC_DATA),
};

#[cfg(feature = "lexers-spice")]
pub(crate) static SPICE_DATA: Data = Data::new(rubricator_data_4::SPICE);
/// Pygments' `SpiceLexer`.
#[cfg(feature = "lexers-spice")]
pub(crate) static SPICE: Info = Info {
    name: "Spice",
    aliases: &["spice", "spicelang"],
    kind: Kind::Data(&SPICE_DATA),
};

#[cfg(any(feature = "lexers-r", feature = "splus"))]
pub(crate) static SPLUS_DATA: Data = Data::new(include_bytes!("splus.bin"));
/// Pygments' `SLexer`.
#[cfg(feature = "splus")]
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
        stack: &[],
    },
};

#[cfg(feature = "lexers-sql")]
pub(crate) static SQLITE3_DATA: Data = Data::new(rubricator_data_4::SQLITE3);
/// Pygments' `SqliteConsoleLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static SQLITE3: Info = Info {
    name: "sqlite3con",
    aliases: &["sqlite3"],
    kind: Kind::Native(crate::custom::sessions::sqlite3),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static SQUIDCONF_DATA: Data = Data::new(rubricator_data_1::SQUIDCONF);
/// Pygments' `SquidConfLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static SQUIDCONF: Info = Info {
    name: "SquidConf",
    aliases: &["squidconf", "squid.conf", "squid"],
    kind: Kind::Data(&SQUIDCONF_DATA),
};

#[cfg(feature = "lexers-srcinfo")]
pub(crate) static SRCINFO_DATA: Data = Data::new(rubricator_data_4::SRCINFO);
/// Pygments' `SrcinfoLexer`.
#[cfg(feature = "lexers-srcinfo")]
pub(crate) static SRCINFO: Info = Info {
    name: "Srcinfo",
    aliases: &["srcinfo"],
    kind: Kind::Data(&SRCINFO_DATA),
};

/// Pygments' `SspLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static SSP: Info = Info {
    name: "Scalate Server Page",
    aliases: &["ssp"],
    kind: Kind::Delegate {
        root: &XML,
        language: &JSP_ROOT,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-modeling")]
pub(crate) static STAN_DATA: Data = Data::new(rubricator_data_3::STAN);
/// Pygments' `StanLexer`.
#[cfg(feature = "lexers-modeling")]
pub(crate) static STAN: Info = Info {
    name: "Stan",
    aliases: &["stan"],
    kind: Kind::Data(&STAN_DATA),
};

#[cfg(feature = "lexers-stata")]
pub(crate) static STATA_DATA: Data = Data::new(rubricator_data_4::STATA);
/// Pygments' `StataLexer`.
#[cfg(feature = "lexers-stata")]
pub(crate) static STATA: Info = Info {
    name: "Stata",
    aliases: &["stata", "do"],
    kind: Kind::Data(&STATA_DATA),
};

#[cfg(feature = "lexers-supercollider")]
pub(crate) static SUPERCOLLIDER_DATA: Data = Data::new(rubricator_data_4::SUPERCOLLIDER);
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

#[cfg(feature = "lexers-c_like")]
pub(crate) static SWIG_DATA: Data = Data::new(rubricator_data_1::SWIG);
/// Pygments' `SwigLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static SWIG: Info = Info {
    name: "SWIG",
    aliases: &["swig"],
    kind: Kind::Data(&SWIG_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static SYSTEMD_DATA: Data = Data::new(rubricator_data_1::SYSTEMD);
/// Pygments' `SystemdLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static SYSTEMD: Info = Info {
    name: "Systemd",
    aliases: &["systemd"],
    kind: Kind::Data(&SYSTEMD_DATA),
};

#[cfg(feature = "lexers-hdl")]
pub(crate) static SYSTEMVERILOG_DATA: Data = Data::new(rubricator_data_2::SYSTEMVERILOG);
/// Pygments' `SystemVerilogLexer`.
#[cfg(feature = "lexers-hdl")]
pub(crate) static SYSTEMVERILOG: Info = Info {
    name: "systemverilog",
    aliases: &["systemverilog", "sv"],
    kind: Kind::Data(&SYSTEMVERILOG_DATA),
};

#[cfg(feature = "lexers-tablegen")]
pub(crate) static TABLEGEN_DATA: Data = Data::new(rubricator_data_4::TABLEGEN);
/// Pygments' `TableGenLexer`.
#[cfg(feature = "lexers-tablegen")]
pub(crate) static TABLEGEN: Info = Info {
    name: "TableGen",
    aliases: &["tablegen", "td"],
    kind: Kind::Data(&TABLEGEN_DATA),
};

#[cfg(feature = "lexers-tact")]
pub(crate) static TACT_DATA: Data = Data::new(rubricator_data_4::TACT);
/// Pygments' `TactLexer`.
#[cfg(feature = "lexers-tact")]
pub(crate) static TACT: Info = Info {
    name: "Tact",
    aliases: &["tact"],
    kind: Kind::Data(&TACT_DATA),
};

#[cfg(feature = "lexers-int_fiction")]
pub(crate) static TADS3_DATA: Data = Data::new(rubricator_data_2::TADS3);
/// Pygments' `Tads3Lexer`.
#[cfg(feature = "lexers-int_fiction")]
pub(crate) static TADS3: Info = Info {
    name: "TADS 3",
    aliases: &["tads3"],
    kind: Kind::Data(&TADS3_DATA),
};

#[cfg(feature = "lexers-tal")]
pub(crate) static TAL_DATA: Data = Data::new(rubricator_data_4::TAL);
/// Pygments' `TalLexer`.
#[cfg(feature = "lexers-tal")]
pub(crate) static TAL: Info = Info {
    name: "Tal",
    aliases: &["tal", "uxntal"],
    kind: Kind::Data(&TAL_DATA),
};

#[cfg(feature = "lexers-testing")]
pub(crate) static TAP_DATA: Data = Data::new(rubricator_data_4::TAP);
/// Pygments' `TAPLexer`.
#[cfg(feature = "lexers-testing")]
pub(crate) static TAP: Info = Info {
    name: "TAP",
    aliases: &["tap"],
    kind: Kind::Data(&TAP_DATA),
};

#[cfg(feature = "lexers-asm")]
pub(crate) static TASM_DATA: Data = Data::new(rubricator_data_1::TASM);
/// Pygments' `TasmLexer`.
#[cfg(feature = "lexers-asm")]
pub(crate) static TASM: Info = Info {
    name: "TASM",
    aliases: &["tasm"],
    kind: Kind::Data(&TASM_DATA),
};

#[cfg(feature = "lexers-tcl")]
pub(crate) static TCL_DATA: Data = Data::new(rubricator_data_4::TCL);
/// Pygments' `TclLexer`.
#[cfg(feature = "lexers-tcl")]
pub(crate) static TCL: Info = Info {
    name: "Tcl",
    aliases: &["tcl"],
    kind: Kind::Data(&TCL_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static TCSH_DATA: Data = Data::new(rubricator_data_4::TCSH);
/// Pygments' `TcshLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static TCSH: Info = Info {
    name: "Tcsh",
    aliases: &["tcsh", "csh"],
    kind: Kind::Data(&TCSH_DATA),
};

#[cfg(feature = "lexers-shell")]
pub(crate) static TCSHCON_DATA: Data = Data::new(rubricator_data_4::TCSHCON);
/// Pygments' `TcshSessionLexer`.
#[cfg(feature = "lexers-shell")]
pub(crate) static TCSHCON: Info = Info {
    name: "Tcsh Session",
    aliases: &["tcshcon"],
    kind: Kind::Native(crate::custom::sessions::tcshcon),
};

/// Pygments' `TeaTemplateLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static TEA: Info = Info {
    name: "Tea",
    aliases: &["tea"],
    kind: Kind::Delegate {
        root: &XML,
        language: &TEA_ROOT,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-templates")]
pub(crate) static TEA_LANG_DATA: Data = Data::new(rubricator_data_4::TEA_LANG);
/// Pygments' `TeaLangLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static TEA_LANG: Info = Info {
    name: "TeaLangLexer",
    aliases: &[],
    kind: Kind::Data(&TEA_LANG_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static TEA_ROOT_DATA: Data = Data::new(rubricator_data_4::TEA_ROOT);
/// Pygments' `TeaTemplateRootLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static TEA_ROOT: Info = Info {
    name: "TeaTemplateRootLexer",
    aliases: &[],
    kind: Kind::Data(&TEA_ROOT_DATA),
};

#[cfg(feature = "lexers-teal")]
pub(crate) static TEAL_DATA: Data = Data::new(rubricator_data_4::TEAL);
/// Pygments' `TealLexer`.
#[cfg(feature = "lexers-teal")]
pub(crate) static TEAL: Info = Info {
    name: "teal",
    aliases: &["teal"],
    kind: Kind::Data(&TEAL_DATA),
};

#[cfg(feature = "lexers-teraterm")]
pub(crate) static TERATERMMACRO_DATA: Data = Data::new(rubricator_data_4::TERATERMMACRO);
/// Pygments' `TeraTermLexer`.
#[cfg(feature = "lexers-teraterm")]
pub(crate) static TERATERMMACRO: Info = Info {
    name: "Tera Term macro",
    aliases: &["teratermmacro", "teraterm", "ttl"],
    kind: Kind::Data(&TERATERMMACRO_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static TERMCAP_DATA: Data = Data::new(rubricator_data_1::TERMCAP);
/// Pygments' `TermcapLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static TERMCAP: Info = Info {
    name: "Termcap",
    aliases: &["termcap"],
    kind: Kind::Data(&TERMCAP_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static TERMINFO_DATA: Data = Data::new(rubricator_data_1::TERMINFO);
/// Pygments' `TerminfoLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static TERMINFO: Info = Info {
    name: "Terminfo",
    aliases: &["terminfo"],
    kind: Kind::Data(&TERMINFO_DATA),
};

#[cfg(any(feature = "lexers-configs", feature = "terraform"))]
pub(crate) static TERRAFORM_DATA: Data = Data::new(include_bytes!("terraform.bin"));
/// Pygments' `TerraformLexer`.
#[cfg(feature = "terraform")]
pub(crate) static TERRAFORM: Info = Info {
    name: "Terraform",
    aliases: &["terraform", "tf", "hcl"],
    kind: Kind::Data(&TERRAFORM_DATA),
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
pub(crate) static THRIFT_DATA: Data = Data::new(rubricator_data_2::THRIFT);
/// Pygments' `ThriftLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static THRIFT: Info = Info {
    name: "Thrift",
    aliases: &["thrift"],
    kind: Kind::Data(&THRIFT_DATA),
};

#[cfg(feature = "lexers-thingsdb")]
pub(crate) static TI_DATA: Data = Data::new(rubricator_data_4::TI);
/// Pygments' `ThingsDBLexer`.
#[cfg(feature = "lexers-thingsdb")]
pub(crate) static TI: Info = Info {
    name: "ThingsDB",
    aliases: &["ti", "thingsdb"],
    kind: Kind::Data(&TI_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static TID_DATA: Data = Data::new(rubricator_data_3::TID);
/// Pygments' `TiddlyWiki5Lexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static TID: Info = Info {
    name: "tiddler",
    aliases: &["tid"],
    kind: Kind::Data(&TID_DATA),
};

#[cfg(feature = "lexers-tlb")]
pub(crate) static TLB_DATA: Data = Data::new(rubricator_data_4::TLB);
/// Pygments' `TlbLexer`.
#[cfg(feature = "lexers-tlb")]
pub(crate) static TLB: Info = Info {
    name: "Tl-b",
    aliases: &["tlb"],
    kind: Kind::Data(&TLB_DATA),
};

#[cfg(feature = "lexers-tls")]
pub(crate) static TLS_DATA: Data = Data::new(rubricator_data_4::TLS);
/// Pygments' `TlsLexer`.
#[cfg(feature = "lexers-tls")]
pub(crate) static TLS: Info = Info {
    name: "TLS Presentation Language",
    aliases: &["tls"],
    kind: Kind::Data(&TLS_DATA),
};

#[cfg(feature = "lexers-tnt")]
pub(crate) static TNT_DATA: Data = Data::new(rubricator_data_4::TNT);
/// Pygments' `TNTLexer`.
#[cfg(feature = "lexers-tnt")]
pub(crate) static TNT: Info = Info {
    name: "Typographic Number Theory",
    aliases: &["tnt"],
    kind: Kind::Native(crate::custom::tnt::lex),
};

#[cfg(feature = "lexers-textfmts")]
pub(crate) static TODOTXT_DATA: Data = Data::new(rubricator_data_4::TODOTXT);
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
pub(crate) static TRAC_WIKI_DATA: Data = Data::new(rubricator_data_3::TRAC_WIKI);
/// Pygments' `MoinWikiLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static TRAC_WIKI: Info = Info {
    name: "MoinMoin/Trac Wiki markup",
    aliases: &["trac-wiki", "moin"],
    kind: Kind::Data(&TRAC_WIKI_DATA),
};

#[cfg(feature = "lexers-trafficscript")]
pub(crate) static TRAFFICSCRIPT_DATA: Data = Data::new(rubricator_data_4::TRAFFICSCRIPT);
/// Pygments' `RtsLexer`.
#[cfg(feature = "lexers-trafficscript")]
pub(crate) static TRAFFICSCRIPT: Info = Info {
    name: "TrafficScript",
    aliases: &["trafficscript", "rts"],
    kind: Kind::Data(&TRAFFICSCRIPT_DATA),
};

/// Pygments' `TreetopLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static TREETOP: Info = Info {
    name: "Treetop",
    aliases: &["treetop"],
    kind: Kind::Delegate {
        root: &RUBY,
        language: &TREETOP_BASE,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-parsers")]
pub(crate) static TREETOP_BASE_DATA: Data = Data::new(rubricator_data_4::TREETOP_BASE);
/// Pygments' `TreetopBaseLexer`.
#[cfg(feature = "lexers-parsers")]
pub(crate) static TREETOP_BASE: Info = Info {
    name: "TreetopBaseLexer",
    aliases: &[],
    kind: Kind::Data(&TREETOP_BASE_DATA),
};

#[cfg(feature = "lexers-sql")]
pub(crate) static TSQL_DATA: Data = Data::new(rubricator_data_4::TSQL);
/// Pygments' `TransactSqlLexer`.
#[cfg(feature = "lexers-sql")]
pub(crate) static TSQL: Info = Info {
    name: "Transact-SQL",
    aliases: &["tsql", "t-sql"],
    kind: Kind::Data(&TSQL_DATA),
};

#[cfg(feature = "lexers-jsx")]
pub(crate) static TSX_DATA: Data = Data::new(rubricator_data_2::TSX);
/// Pygments' `TsxLexer`.
#[cfg(feature = "lexers-jsx")]
pub(crate) static TSX: Info = Info {
    name: "TSX",
    aliases: &["tsx"],
    kind: Kind::Data(&TSX_DATA),
};

#[cfg(feature = "lexers-rdf")]
pub(crate) static TURTLE_DATA: Data = Data::new(rubricator_data_4::TURTLE);
/// Pygments' `TurtleLexer`.
#[cfg(feature = "lexers-rdf")]
pub(crate) static TURTLE: Info = Info {
    name: "Turtle",
    aliases: &["turtle"],
    kind: Kind::Data(&TURTLE_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static TWIG_DATA: Data = Data::new(rubricator_data_4::TWIG);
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

#[cfg(feature = "lexers-typoscript")]
pub(crate) static TYPOSCRIPT_DATA: Data = Data::new(rubricator_data_4::TYPOSCRIPT);
/// Pygments' `TypoScriptLexer`.
#[cfg(feature = "lexers-typoscript")]
pub(crate) static TYPOSCRIPT: Info = Info {
    name: "TypoScript",
    aliases: &["typoscript"],
    kind: Kind::Data(&TYPOSCRIPT_DATA),
};

#[cfg(feature = "lexers-typoscript")]
pub(crate) static TYPOSCRIPTCSSDATA_DATA: Data = Data::new(rubricator_data_4::TYPOSCRIPTCSSDATA);
/// Pygments' `TypoScriptCssDataLexer`.
#[cfg(feature = "lexers-typoscript")]
pub(crate) static TYPOSCRIPTCSSDATA: Info = Info {
    name: "TypoScriptCssData",
    aliases: &["typoscriptcssdata"],
    kind: Kind::Data(&TYPOSCRIPTCSSDATA_DATA),
};

#[cfg(feature = "lexers-typoscript")]
pub(crate) static TYPOSCRIPTHTMLDATA_DATA: Data = Data::new(rubricator_data_4::TYPOSCRIPTHTMLDATA);
/// Pygments' `TypoScriptHtmlDataLexer`.
#[cfg(feature = "lexers-typoscript")]
pub(crate) static TYPOSCRIPTHTMLDATA: Info = Info {
    name: "TypoScriptHtmlData",
    aliases: &["typoscripthtmldata"],
    kind: Kind::Data(&TYPOSCRIPTHTMLDATA_DATA),
};

#[cfg(feature = "lexers-typst")]
pub(crate) static TYPST_DATA: Data = Data::new(rubricator_data_4::TYPST);
/// Pygments' `TypstLexer`.
#[cfg(feature = "lexers-typst")]
pub(crate) static TYPST: Info = Info {
    name: "Typst",
    aliases: &["typst"],
    kind: Kind::Data(&TYPST_DATA),
};

#[cfg(feature = "lexers-unicon")]
pub(crate) static UCODE_DATA: Data = Data::new(rubricator_data_4::UCODE);
/// Pygments' `UcodeLexer`.
#[cfg(feature = "lexers-unicon")]
pub(crate) static UCODE: Info = Info {
    name: "ucode",
    aliases: &["ucode"],
    kind: Kind::Data(&UCODE_DATA),
};

#[cfg(feature = "lexers-ul4")]
pub(crate) static UL4_DATA: Data = Data::new(rubricator_data_4::UL4);
/// Pygments' `UL4Lexer`.
#[cfg(feature = "lexers-ul4")]
pub(crate) static UL4: Info = Info {
    name: "UL4",
    aliases: &["ul4"],
    kind: Kind::Data(&UL4_DATA),
};

#[cfg(feature = "lexers-unicon")]
pub(crate) static UNICON_DATA: Data = Data::new(rubricator_data_4::UNICON);
/// Pygments' `UniconLexer`.
#[cfg(feature = "lexers-unicon")]
pub(crate) static UNICON: Info = Info {
    name: "Unicon",
    aliases: &["unicon"],
    kind: Kind::Data(&UNICON_DATA),
};

#[cfg(feature = "lexers-configs")]
pub(crate) static UNIXCONFIG_DATA: Data = Data::new(rubricator_data_1::UNIXCONFIG);
/// Pygments' `UnixConfigLexer`.
#[cfg(feature = "lexers-configs")]
pub(crate) static UNIXCONFIG: Info = Info {
    name: "Unix/Linux config files",
    aliases: &["unixconfig", "linuxconfig"],
    kind: Kind::Data(&UNIXCONFIG_DATA),
};

#[cfg(feature = "lexers-urbi")]
pub(crate) static URBISCRIPT_DATA: Data = Data::new(rubricator_data_4::URBISCRIPT);
/// Pygments' `UrbiscriptLexer`.
#[cfg(feature = "lexers-urbi")]
pub(crate) static URBISCRIPT: Info = Info {
    name: "UrbiScript",
    aliases: &["urbiscript"],
    kind: Kind::Data(&URBISCRIPT_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static URLENCODED_DATA: Data = Data::new(rubricator_data_2::URLENCODED);
/// Pygments' `UrlEncodedLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static URLENCODED: Info = Info {
    name: "urlencoded",
    aliases: &["urlencoded"],
    kind: Kind::Data(&URLENCODED_DATA),
};

#[cfg(feature = "lexers-usd")]
pub(crate) static USD_DATA: Data = Data::new(rubricator_data_4::USD);
/// Pygments' `UsdLexer`.
#[cfg(feature = "lexers-usd")]
pub(crate) static USD: Info = Info {
    name: "USD",
    aliases: &["usd", "usda"],
    kind: Kind::Data(&USD_DATA),
};

#[cfg(feature = "lexers-c_like")]
pub(crate) static VALA_DATA: Data = Data::new(rubricator_data_1::VALA);
/// Pygments' `ValaLexer`.
#[cfg(feature = "lexers-c_like")]
pub(crate) static VALA: Info = Info {
    name: "Vala",
    aliases: &["vala", "vapi"],
    kind: Kind::Data(&VALA_DATA),
};

#[cfg(feature = "vb.net")]
pub(crate) static VB_NET_DATA: Data = Data::new(include_bytes!("vb_net.bin"));
/// Pygments' `VbNetLexer`.
#[cfg(feature = "vb.net")]
pub(crate) static VB_NET: Info = Info {
    name: "VB.net",
    aliases: &["vb.net", "vbnet", "lobas", "oobas", "sobas", "visual-basic", "visualbasic"],
    kind: Kind::Data(&VB_NET_DATA),
};

#[cfg(feature = "lexers-basic")]
pub(crate) static VBSCRIPT_DATA: Data = Data::new(rubricator_data_1::VBSCRIPT);
/// Pygments' `VBScriptLexer`.
#[cfg(feature = "lexers-basic")]
pub(crate) static VBSCRIPT: Info = Info {
    name: "VBScript",
    aliases: &["vbscript"],
    kind: Kind::Data(&VBSCRIPT_DATA),
};

#[cfg(feature = "lexers-varnish")]
pub(crate) static VCL_DATA: Data = Data::new(rubricator_data_4::VCL);
/// Pygments' `VCLLexer`.
#[cfg(feature = "lexers-varnish")]
pub(crate) static VCL: Info = Info {
    name: "VCL",
    aliases: &["vcl"],
    kind: Kind::Data(&VCL_DATA),
};

#[cfg(feature = "lexers-varnish")]
pub(crate) static VCLSNIPPETS_DATA: Data = Data::new(rubricator_data_4::VCLSNIPPETS);
/// Pygments' `VCLSnippetLexer`.
#[cfg(feature = "lexers-varnish")]
pub(crate) static VCLSNIPPETS: Info = Info {
    name: "VCLSnippets",
    aliases: &["vclsnippets", "vclsnippet"],
    kind: Kind::Data(&VCLSNIPPETS_DATA),
};

#[cfg(feature = "lexers-console")]
pub(crate) static VCTREESTATUS_DATA: Data = Data::new(rubricator_data_1::VCTREESTATUS);
/// Pygments' `VCTreeStatusLexer`.
#[cfg(feature = "lexers-console")]
pub(crate) static VCTREESTATUS: Info = Info {
    name: "VCTreeStatus",
    aliases: &["vctreestatus"],
    kind: Kind::Data(&VCTREESTATUS_DATA),
};

#[cfg(feature = "lexers-templates")]
pub(crate) static VELOCITY_DATA: Data = Data::new(rubricator_data_4::VELOCITY);
/// Pygments' `VelocityLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static VELOCITY: Info = Info {
    name: "Velocity",
    aliases: &["velocity"],
    kind: Kind::Data(&VELOCITY_DATA),
};

#[cfg(feature = "lexers-verifpal")]
pub(crate) static VERIFPAL_DATA: Data = Data::new(rubricator_data_4::VERIFPAL);
/// Pygments' `VerifpalLexer`.
#[cfg(feature = "lexers-verifpal")]
pub(crate) static VERIFPAL: Info = Info {
    name: "Verifpal",
    aliases: &["verifpal"],
    kind: Kind::Data(&VERIFPAL_DATA),
};

#[cfg(feature = "lexers-hdl")]
pub(crate) static VERILOG_DATA: Data = Data::new(rubricator_data_2::VERILOG);
/// Pygments' `VerilogLexer`.
#[cfg(feature = "lexers-hdl")]
pub(crate) static VERILOG: Info = Info {
    name: "verilog",
    aliases: &["verilog", "v"],
    kind: Kind::Data(&VERILOG_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static VGL_DATA: Data = Data::new(rubricator_data_2::VGL);
/// Pygments' `VGLLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static VGL: Info = Info {
    name: "VGL",
    aliases: &["vgl"],
    kind: Kind::Data(&VGL_DATA),
};

#[cfg(feature = "lexers-hdl")]
pub(crate) static VHDL_DATA: Data = Data::new(rubricator_data_2::VHDL);
/// Pygments' `VhdlLexer`.
#[cfg(feature = "lexers-hdl")]
pub(crate) static VHDL: Info = Info {
    name: "vhdl",
    aliases: &["vhdl"],
    kind: Kind::Data(&VHDL_DATA),
};

#[cfg(feature = "lexers-textedit")]
pub(crate) static VIM_DATA: Data = Data::new(rubricator_data_4::VIM);
/// Pygments' `VimLexer`.
#[cfg(feature = "lexers-textedit")]
pub(crate) static VIM: Info = Info {
    name: "VimL",
    aliases: &["vim"],
    kind: Kind::Data(&VIM_DATA),
};

#[cfg(feature = "lexers-vip")]
pub(crate) static VISUALPROLOG_DATA: Data = Data::new(rubricator_data_4::VISUALPROLOG);
/// Pygments' `VisualPrologLexer`.
#[cfg(feature = "lexers-vip")]
pub(crate) static VISUALPROLOG: Info = Info {
    name: "Visual Prolog",
    aliases: &["visualprolog"],
    kind: Kind::Data(&VISUALPROLOG_DATA),
};

#[cfg(feature = "lexers-vip")]
pub(crate) static VISUALPROLOGGRAMMAR_DATA: Data = Data::new(rubricator_data_4::VISUALPROLOGGRAMMAR);
/// Pygments' `VisualPrologGrammarLexer`.
#[cfg(feature = "lexers-vip")]
pub(crate) static VISUALPROLOGGRAMMAR: Info = Info {
    name: "Visual Prolog Grammar",
    aliases: &["visualprologgrammar"],
    kind: Kind::Data(&VISUALPROLOGGRAMMAR_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static VUE_DATA: Data = Data::new(rubricator_data_2::VUE);
/// Pygments' `VueLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static VUE: Info = Info {
    name: "Vue",
    aliases: &["vue"],
    kind: Kind::Data(&VUE_DATA),
};

#[cfg(feature = "lexers-vyper")]
pub(crate) static VYPER_DATA: Data = Data::new(rubricator_data_4::VYPER);
/// Pygments' `VyperLexer`.
#[cfg(feature = "lexers-vyper")]
pub(crate) static VYPER: Info = Info {
    name: "Vyper",
    aliases: &["vyper"],
    kind: Kind::Data(&VYPER_DATA),
};

#[cfg(feature = "lexers-webassembly")]
pub(crate) static WAST_DATA: Data = Data::new(rubricator_data_4::WAST);
/// Pygments' `WatLexer`.
#[cfg(feature = "lexers-webassembly")]
pub(crate) static WAST: Info = Info {
    name: "WebAssembly",
    aliases: &["wast", "wat"],
    kind: Kind::Data(&WAST_DATA),
};

#[cfg(feature = "lexers-diff")]
pub(crate) static WDIFF_DATA: Data = Data::new(rubricator_data_2::WDIFF);
/// Pygments' `WDiffLexer`.
#[cfg(feature = "lexers-diff")]
pub(crate) static WDIFF: Info = Info {
    name: "WDiff",
    aliases: &["wdiff"],
    kind: Kind::Data(&WDIFF_DATA),
};

#[cfg(feature = "lexers-webidl")]
pub(crate) static WEBIDL_DATA: Data = Data::new(rubricator_data_4::WEBIDL);
/// Pygments' `WebIDLLexer`.
#[cfg(feature = "lexers-webidl")]
pub(crate) static WEBIDL: Info = Info {
    name: "Web IDL",
    aliases: &["webidl"],
    kind: Kind::Data(&WEBIDL_DATA),
};

#[cfg(feature = "lexers-wgsl")]
pub(crate) static WGSL_DATA: Data = Data::new(rubricator_data_4::WGSL);
/// Pygments' `WgslLexer`.
#[cfg(feature = "lexers-wgsl")]
pub(crate) static WGSL: Info = Info {
    name: "WebGPU Shading Language",
    aliases: &["wgsl"],
    kind: Kind::Data(&WGSL_DATA),
};

#[cfg(feature = "lexers-whiley")]
pub(crate) static WHILEY_DATA: Data = Data::new(rubricator_data_4::WHILEY);
/// Pygments' `WhileyLexer`.
#[cfg(feature = "lexers-whiley")]
pub(crate) static WHILEY: Info = Info {
    name: "Whiley",
    aliases: &["whiley"],
    kind: Kind::Data(&WHILEY_DATA),
};

#[cfg(feature = "lexers-markup")]
pub(crate) static WIKITEXT_DATA: Data = Data::new(rubricator_data_3::WIKITEXT);
/// Pygments' `WikitextLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static WIKITEXT: Info = Info {
    name: "Wikitext",
    aliases: &["wikitext", "mediawiki"],
    kind: Kind::Data(&WIKITEXT_DATA),
};

#[cfg(feature = "lexers-wowtoc")]
pub(crate) static WOWTOC_DATA: Data = Data::new(rubricator_data_4::WOWTOC);
/// Pygments' `WoWTocLexer`.
#[cfg(feature = "lexers-wowtoc")]
pub(crate) static WOWTOC: Info = Info {
    name: "World of Warcraft TOC",
    aliases: &["wowtoc"],
    kind: Kind::Data(&WOWTOC_DATA),
};

#[cfg(feature = "lexers-wren")]
pub(crate) static WREN_DATA: Data = Data::new(rubricator_data_4::WREN);
/// Pygments' `WrenLexer`.
#[cfg(feature = "lexers-wren")]
pub(crate) static WREN: Info = Info {
    name: "Wren",
    aliases: &["wren"],
    kind: Kind::Data(&WREN_DATA),
};

#[cfg(feature = "lexers-x10")]
pub(crate) static X10_DATA: Data = Data::new(rubricator_data_4::X10);
/// Pygments' `X10Lexer`.
#[cfg(feature = "lexers-x10")]
pub(crate) static X10: Info = Info {
    name: "X10",
    aliases: &["x10", "xten"],
    kind: Kind::Data(&X10_DATA),
};

#[cfg(any(feature = "lexers-actionscript", feature = "lexers-html", feature = "xml"))]
pub(crate) static XML_DATA: Data = Data::new(include_bytes!("xml.bin"));
/// Pygments' `XmlLexer`.
#[cfg(feature = "xml")]
pub(crate) static XML: Info = Info {
    name: "XML",
    aliases: &["xml"],
    kind: Kind::Data(&XML_DATA),
};

/// Pygments' `CheetahXmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_CHEETAH: Info = Info {
    name: "XML+Cheetah",
    aliases: &["xml+cheetah", "xml+spitfire"],
    kind: Kind::Delegate {
        root: &XML,
        language: &CHEETAH,
        needle: crate::Token::Other,
        stack: &[],
    },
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
        stack: &[],
    },
};

/// Pygments' `EvoqueXmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_EVOQUE: Info = Info {
    name: "XML+Evoque",
    aliases: &["xml+evoque"],
    kind: Kind::Delegate {
        root: &XML,
        language: &EVOQUE,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `LassoXmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_LASSO: Info = Info {
    name: "XML+Lasso",
    aliases: &["xml+lasso"],
    kind: Kind::Delegate {
        root: &XML,
        language: &LASSO,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `MakoXmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_MAKO: Info = Info {
    name: "XML+Mako",
    aliases: &["xml+mako"],
    kind: Kind::Delegate {
        root: &XML,
        language: &MAKO,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `MyghtyXmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_MYGHTY: Info = Info {
    name: "XML+Myghty",
    aliases: &["xml+myghty"],
    kind: Kind::Delegate {
        root: &XML,
        language: &MYGHTY,
        needle: crate::Token::Other,
        stack: &[],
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
        stack: &[],
    },
};

/// Pygments' `XmlErbLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_RUBY: Info = Info {
    name: "XML+Ruby",
    aliases: &["xml+ruby", "xml+erb"],
    kind: Kind::Delegate {
        root: &XML,
        language: &ERB,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `XmlSmartyLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_SMARTY: Info = Info {
    name: "XML+Smarty",
    aliases: &["xml+smarty"],
    kind: Kind::Delegate {
        root: &XML,
        language: &SMARTY,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `XMLUL4Lexer`.
#[cfg(feature = "lexers-ul4")]
pub(crate) static XML_UL4: Info = Info {
    name: "XML+UL4",
    aliases: &["xml+ul4"],
    kind: Kind::Delegate {
        root: &XML,
        language: &UL4,
        needle: crate::Token::Other,
        stack: &[],
    },
};

/// Pygments' `VelocityXmlLexer`.
#[cfg(feature = "lexers-templates")]
pub(crate) static XML_VELOCITY: Info = Info {
    name: "XML+Velocity",
    aliases: &["xml+velocity"],
    kind: Kind::Delegate {
        root: &XML,
        language: &VELOCITY,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(feature = "lexers-xorg")]
pub(crate) static XORG_CONF_DATA: Data = Data::new(rubricator_data_4::XORG_CONF);
/// Pygments' `XorgLexer`.
#[cfg(feature = "lexers-xorg")]
pub(crate) static XORG_CONF: Info = Info {
    name: "Xorg",
    aliases: &["xorg.conf"],
    kind: Kind::Data(&XORG_CONF_DATA),
};

#[cfg(feature = "lexers-dotnet")]
pub(crate) static XPP_DATA: Data = Data::new(rubricator_data_2::XPP);
/// Pygments' `XppLexer`.
#[cfg(feature = "lexers-dotnet")]
pub(crate) static XPP: Info = Info {
    name: "X++",
    aliases: &["xpp", "x++"],
    kind: Kind::Data(&XPP_DATA),
};

#[cfg(feature = "lexers-webmisc")]
pub(crate) static XQUERY_DATA: Data = Data::new(rubricator_data_4::XQUERY);
/// Pygments' `XQueryLexer`.
#[cfg(feature = "lexers-webmisc")]
pub(crate) static XQUERY: Info = Info {
    name: "XQuery",
    aliases: &["xquery", "xqy", "xq", "xql", "xqm"],
    kind: Kind::Data(&XQUERY_DATA),
};

#[cfg(feature = "lexers-html")]
pub(crate) static XSLT_DATA: Data = Data::new(rubricator_data_2::XSLT);
/// Pygments' `XsltLexer`.
#[cfg(feature = "lexers-html")]
pub(crate) static XSLT: Info = Info {
    name: "XSLT",
    aliases: &["xslt"],
    kind: Kind::Data(&XSLT_DATA),
};

#[cfg(feature = "lexers-jvm")]
pub(crate) static XTEND_DATA: Data = Data::new(rubricator_data_2::XTEND);
/// Pygments' `XtendLexer`.
#[cfg(feature = "lexers-jvm")]
pub(crate) static XTEND: Info = Info {
    name: "Xtend",
    aliases: &["xtend"],
    kind: Kind::Data(&XTEND_DATA),
};

/// Pygments' `MozPreprocXulLexer`.
#[cfg(feature = "lexers-markup")]
pub(crate) static XUL_MOZPREPROC: Info = Info {
    name: "XUL+mozpreproc",
    aliases: &["xul+mozpreproc"],
    kind: Kind::Delegate {
        root: &XML,
        language: &MOZHASHPREPROC,
        needle: crate::Token::Other,
        stack: &[],
    },
};

#[cfg(any(feature = "lexers-templates", feature = "yaml"))]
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
        stack: &[],
    },
};

#[cfg(feature = "lexers-yang")]
pub(crate) static YANG_DATA: Data = Data::new(rubricator_data_4::YANG);
/// Pygments' `YangLexer`.
#[cfg(feature = "lexers-yang")]
pub(crate) static YANG: Info = Info {
    name: "YANG",
    aliases: &["yang"],
    kind: Kind::Data(&YANG_DATA),
};

#[cfg(feature = "lexers-yara")]
pub(crate) static YARA_DATA: Data = Data::new(rubricator_data_4::YARA);
/// Pygments' `YaraLexer`.
#[cfg(feature = "lexers-yara")]
pub(crate) static YARA: Info = Info {
    name: "YARA",
    aliases: &["yara", "yar"],
    kind: Kind::Data(&YARA_DATA),
};

#[cfg(feature = "lexers-dsls")]
pub(crate) static ZEEK_DATA: Data = Data::new(rubricator_data_2::ZEEK);
/// Pygments' `ZeekLexer`.
#[cfg(feature = "lexers-dsls")]
pub(crate) static ZEEK: Info = Info {
    name: "Zeek",
    aliases: &["zeek", "bro"],
    kind: Kind::Data(&ZEEK_DATA),
};

#[cfg(feature = "lexers-php")]
pub(crate) static ZEPHIR_DATA: Data = Data::new(rubricator_data_4::ZEPHIR);
/// Pygments' `ZephirLexer`.
#[cfg(feature = "lexers-php")]
pub(crate) static ZEPHIR: Info = Info {
    name: "Zephir",
    aliases: &["zephir"],
    kind: Kind::Data(&ZEPHIR_DATA),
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
pub(crate) static ZONE_DATA: Data = Data::new(rubricator_data_2::ZONE);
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
    &OUTPUT,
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
    #[cfg(feature = "lexers-archetype")]
    &ADL,
    #[cfg(feature = "lexers-haskell")]
    &AGDA,
    #[cfg(feature = "lexers-esoteric")]
    &AHEUI,
    #[cfg(feature = "lexers-dsls")]
    &ALLOY,
    #[cfg(feature = "lexers-ambient")]
    &AMBIENTTALK,
    #[cfg(feature = "lexers-amdgpu")]
    &AMDGPU,
    #[cfg(feature = "lexers-ampl")]
    &AMPL,
    #[cfg(feature = "lexers-soong")]
    &ANDROIDBP,
    #[cfg(feature = "lexers-apdlexer")]
    &ANSYS,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_ACTIONSCRIPT,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_CPP,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_CSHARP,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_JAVA,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_OBJC,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_PERL,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_PYTHON,
    #[cfg(feature = "lexers-parsers")]
    &ANTLR_RUBY,
    #[cfg(feature = "lexers-configs")]
    &APACHECONF,
    #[cfg(feature = "lexers-apl")]
    &APL,
    #[cfg(feature = "lexers-scripting")]
    &APPLESCRIPT,
    #[cfg(feature = "lexers-c_like")]
    &ARDUINO,
    #[cfg(feature = "lexers-arrow")]
    &ARROW,
    #[cfg(feature = "lexers-arturo")]
    &ARTURO,
    #[cfg(feature = "lexers-asc")]
    &ASC,
    #[cfg(feature = "lexers-asn1")]
    &ASN1,
    #[cfg(feature = "lexers-jvm")]
    &ASPECTJ,
    #[cfg(feature = "lexers-dotnet")]
    &ASPX_CS,
    #[cfg(feature = "lexers-dotnet")]
    &ASPX_VB,
    #[cfg(feature = "lexers-graphics")]
    &ASYMPTOTE,
    #[cfg(feature = "lexers-configs")]
    &AUGEAS,
    #[cfg(feature = "lexers-automation")]
    &AUTOHOTKEY,
    #[cfg(feature = "lexers-automation")]
    &AUTOIT,
    #[cfg(feature = "lexers-textedit")]
    &AWK,
    #[cfg(feature = "lexers-bare")]
    &BARE,
    #[cfg(feature = "basemake")]
    &BASEMAKE,
    #[cfg(feature = "bash")]
    &BASH,
    #[cfg(feature = "lexers-shell")]
    &BATCH,
    #[cfg(feature = "lexers-basic")]
    &BBCBASIC,
    #[cfg(feature = "lexers-markup")]
    &BBCODE,
    #[cfg(feature = "lexers-algebra")]
    &BC,
    #[cfg(feature = "lexers-bdd")]
    &BDD,
    #[cfg(feature = "lexers-esoteric")]
    &BEFUNGE,
    #[cfg(feature = "lexers-berry")]
    &BERRY,
    #[cfg(feature = "bibtex")]
    &BIBTEX,
    #[cfg(feature = "lexers-bitbake")]
    &BITBAKE,
    #[cfg(feature = "lexers-basic")]
    &BLITZBASIC,
    #[cfg(feature = "lexers-basic")]
    &BLITZMAX,
    #[cfg(feature = "lexers-blueprint")]
    &BLUEPRINT,
    #[cfg(feature = "lexers-grammar_notation")]
    &BNF,
    #[cfg(feature = "lexers-boa")]
    &BOA,
    #[cfg(feature = "lexers-dotnet")]
    &BOO,
    #[cfg(feature = "lexers-verification")]
    &BOOGIE,
    #[cfg(feature = "lexers-bqn")]
    &BQN,
    #[cfg(feature = "lexers-esoteric")]
    &BRAINFUCK,
    #[cfg(feature = "lexers-bibtex")]
    &BST,
    #[cfg(feature = "lexers-modeling")]
    &BUGS,
    #[cfg(feature = "c")]
    &C,
    #[cfg(feature = "lexers-asm")]
    &C_OBJDUMP,
    #[cfg(feature = "lexers-asm")]
    &CA65,
    #[cfg(feature = "lexers-configs")]
    &CADDYFILE,
    #[cfg(feature = "lexers-archetype")]
    &CADL,
    #[cfg(feature = "lexers-esoteric")]
    &CAMKES,
    #[cfg(feature = "lexers-esoteric")]
    &CAPDL,
    #[cfg(feature = "lexers-capnproto")]
    &CAPNP,
    #[cfg(feature = "lexers-carbon")]
    &CARBON,
    #[cfg(feature = "lexers-basic")]
    &CBMBAS,
    #[cfg(feature = "lexers-cddl")]
    &CDDL,
    #[cfg(feature = "lexers-cel")]
    &CEL,
    #[cfg(feature = "lexers-jvm")]
    &CEYLON,
    #[cfg(feature = "lexers-templates")]
    &CFC,
    #[cfg(feature = "lexers-configs")]
    &CFENGINE3,
    #[cfg(feature = "lexers-templates")]
    &CFM,
    #[cfg(feature = "lexers-templates")]
    &CFS,
    #[cfg(feature = "lexers-scripting")]
    &CHAISCRIPT,
    #[cfg(feature = "lexers-chapel")]
    &CHAPEL,
    #[cfg(feature = "lexers-c_like")]
    &CHARMCI,
    #[cfg(feature = "lexers-templates")]
    &CHEETAH,
    #[cfg(feature = "lexers-webmisc")]
    &CIRRU,
    #[cfg(feature = "lexers-c_like")]
    &CLAY,
    #[cfg(feature = "lexers-clean")]
    &CLEAN,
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
    #[cfg(feature = "lexers-comal")]
    &COMAL,
    #[cfg(feature = "lexers-lisp")]
    &COMMON_LISP,
    #[cfg(feature = "lexers-oberon")]
    &COMPONENTPASCAL,
    #[cfg(feature = "console")]
    &CONSOLE,
    #[cfg(feature = "lexers-theorem")]
    &COQ,
    #[cfg(feature = "lexers-cplint")]
    &CPLINT,
    #[cfg(feature = "cpp")]
    &CPP,
    #[cfg(feature = "lexers-asm")]
    &CPP_OBJDUMP,
    #[cfg(feature = "lexers-lisp")]
    &CPSA,
    #[cfg(feature = "lexers-crystal")]
    &CR,
    #[cfg(feature = "lexers-dsls")]
    &CRMSH,
    #[cfg(feature = "lexers-d")]
    &CROC,
    #[cfg(feature = "lexers-haskell")]
    &CRYPTOL,
    #[cfg(feature = "csharp")]
    &CSHARP,
    #[cfg(feature = "lexers-csound")]
    &CSOUND,
    #[cfg(feature = "lexers-csound")]
    &CSOUND_DOCUMENT,
    #[cfg(feature = "lexers-csound")]
    &CSOUND_SCORE,
    #[cfg(feature = "css")]
    &CSS,
    #[cfg(feature = "css+django")]
    &CSS_DJANGO,
    #[cfg(feature = "lexers-templates")]
    &CSS_GENSHITEXT,
    #[cfg(feature = "lexers-templates")]
    &CSS_LASSO,
    #[cfg(feature = "lexers-templates")]
    &CSS_MAKO,
    #[cfg(feature = "lexers-markup")]
    &CSS_MOZPREPROC,
    #[cfg(feature = "lexers-templates")]
    &CSS_MYGHTY,
    #[cfg(feature = "lexers-templates")]
    &CSS_PHP,
    #[cfg(feature = "lexers-templates")]
    &CSS_RUBY,
    #[cfg(feature = "lexers-templates")]
    &CSS_SMARTY,
    #[cfg(feature = "lexers-ul4")]
    &CSS_UL4,
    #[cfg(feature = "lexers-c_like")]
    &CUDA,
    #[cfg(feature = "lexers-graph")]
    &CYPHER,
    #[cfg(feature = "lexers-python")]
    &CYTHON,
    #[cfg(feature = "lexers-d")]
    &D,
    #[cfg(feature = "lexers-asm")]
    &D_OBJDUMP,
    #[cfg(feature = "dart")]
    &DART,
    #[cfg(feature = "lexers-asm")]
    &DASM16,
    #[cfg(feature = "lexers-dax")]
    &DAX,
    #[cfg(feature = "lexers-installers")]
    &DEBCONTROL,
    #[cfg(feature = "lexers-installers")]
    &DEBIAN_SOURCES,
    #[cfg(feature = "lexers-installers")]
    &DEBSOURCES,
    #[cfg(feature = "lexers-pascal")]
    &DELPHI,
    #[cfg(feature = "lexers-configs")]
    &DESKTOP,
    #[cfg(feature = "lexers-devicetree")]
    &DEVICETREE,
    #[cfg(feature = "lexers-python")]
    &DG,
    #[cfg(feature = "diff")]
    &DIFF,
    #[cfg(feature = "django")]
    &DJANGO,
    #[cfg(feature = "docker")]
    &DOCKER,
    #[cfg(feature = "lexers-shell")]
    &DOSCON,
    #[cfg(feature = "lexers-diff")]
    &DPATCH,
    #[cfg(feature = "lexers-html")]
    &DTD,
    #[cfg(feature = "lexers-webmisc")]
    &DUEL,
    #[cfg(feature = "lexers-dylan")]
    &DYLAN,
    #[cfg(feature = "lexers-dylan")]
    &DYLAN_CONSOLE,
    #[cfg(feature = "lexers-dylan")]
    &DYLAN_LID,
    #[cfg(feature = "lexers-javascript")]
    &EARL_GREY,
    #[cfg(feature = "lexers-scripting")]
    &EASYTRIEVE,
    #[cfg(feature = "lexers-parsers")]
    &EBNF,
    #[cfg(feature = "lexers-c_like")]
    &EC,
    #[cfg(feature = "lexers-ecl")]
    &ECL,
    #[cfg(feature = "lexers-eiffel")]
    &EIFFEL,
    #[cfg(feature = "lexers-erlang")]
    &ELIXIR,
    #[cfg(feature = "lexers-elm")]
    &ELM,
    #[cfg(feature = "lexers-elpi")]
    &ELPI,
    #[cfg(feature = "lexers-lisp")]
    &EMACS_LISP,
    #[cfg(feature = "lexers-email")]
    &EMAIL,
    #[cfg(feature = "lexers-templates")]
    &ERB,
    #[cfg(feature = "lexers-erlang")]
    &ERL,
    #[cfg(feature = "lexers-erlang")]
    &ERLANG,
    #[cfg(feature = "lexers-templates")]
    &EVOQUE,
    #[cfg(feature = "lexers-shell")]
    &EXECLINE,
    #[cfg(feature = "lexers-lisp")]
    &EXTEMPORE,
    #[cfg(feature = "lexers-ezhil")]
    &EZHIL,
    #[cfg(feature = "lexers-factor")]
    &FACTOR,
    #[cfg(feature = "lexers-fantom")]
    &FAN,
    #[cfg(feature = "lexers-ruby")]
    &FANCY,
    #[cfg(feature = "lexers-felix")]
    &FELIX,
    #[cfg(feature = "lexers-lisp")]
    &FENNEL,
    #[cfg(feature = "lexers-fift")]
    &FIFT,
    #[cfg(feature = "lexers-shell")]
    &FISH,
    #[cfg(feature = "lexers-dsls")]
    &FLATLINE,
    #[cfg(feature = "lexers-floscript")]
    &FLOSCRIPT,
    #[cfg(feature = "lexers-forth")]
    &FORTH,
    #[cfg(feature = "lexers-fortran")]
    &FORTRAN,
    #[cfg(feature = "lexers-fortran")]
    &FORTRANFIXED,
    #[cfg(feature = "lexers-foxpro")]
    &FOXPRO,
    #[cfg(feature = "lexers-freefem")]
    &FREEFEM,
    #[cfg(feature = "lexers-dotnet")]
    &FSHARP,
    #[cfg(feature = "lexers-ml")]
    &FSTAR,
    #[cfg(feature = "lexers-func")]
    &FUNC,
    #[cfg(feature = "lexers-futhark")]
    &FUTHARK,
    #[cfg(feature = "lexers-algebra")]
    &GAP,
    #[cfg(feature = "lexers-algebra")]
    &GAP_CONSOLE,
    #[cfg(feature = "lexers-asm")]
    &GAS,
    #[cfg(feature = "lexers-gcodelexer")]
    &GCODE,
    #[cfg(feature = "gdscript")]
    &GDSCRIPT,
    #[cfg(feature = "lexers-templates")]
    &GENSHI,
    #[cfg(feature = "lexers-templates")]
    &GENSHITEXT,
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
    #[cfg(feature = "lexers-jvm")]
    &GOLO,
    #[cfg(feature = "lexers-business")]
    &GOODDATA_CL,
    #[cfg(feature = "lexers-sql")]
    &GOOGLESQL,
    #[cfg(feature = "lexers-jvm")]
    &GOSU,
    #[cfg(feature = "lexers-graphql")]
    &GRAPHQL,
    #[cfg(feature = "lexers-graphviz")]
    &GRAPHVIZ,
    #[cfg(feature = "lexers-markup")]
    &GROFF,
    #[cfg(feature = "groovy")]
    &GROOVY,
    #[cfg(feature = "lexers-gsql")]
    &GSQL,
    #[cfg(feature = "lexers-jvm")]
    &GST,
    #[cfg(feature = "lexers-html")]
    &HAML,
    #[cfg(feature = "handlebars")]
    &HANDLEBARS,
    #[cfg(feature = "lexers-hare")]
    &HARE,
    #[cfg(feature = "lexers-haskell")]
    &HASKELL,
    #[cfg(feature = "lexers-haxe")]
    &HAXE,
    #[cfg(feature = "lexers-haxe")]
    &HAXEML,
    #[cfg(feature = "lexers-hexdump")]
    &HEXDUMP,
    #[cfg(feature = "lexers-graphics")]
    &HLSL,
    #[cfg(feature = "lexers-asm")]
    &HSAIL,
    #[cfg(feature = "lexers-haskell")]
    &HSPEC,
    #[cfg(feature = "html")]
    &HTML,
    #[cfg(feature = "lexers-templates")]
    &HTML_CHEETAH,
    #[cfg(feature = "html+django")]
    &HTML_DJANGO,
    #[cfg(feature = "lexers-templates")]
    &HTML_EVOQUE,
    #[cfg(feature = "lexers-templates")]
    &HTML_GENSHI,
    #[cfg(feature = "html+handlebars")]
    &HTML_HANDLEBARS,
    #[cfg(feature = "lexers-templates")]
    &HTML_LASSO,
    #[cfg(feature = "lexers-templates")]
    &HTML_MAKO,
    #[cfg(feature = "lexers-templates")]
    &HTML_MYGHTY,
    #[cfg(feature = "lexers-templates")]
    &HTML_NG2,
    #[cfg(feature = "lexers-templates")]
    &HTML_PHP,
    #[cfg(feature = "lexers-templates")]
    &HTML_SMARTY,
    #[cfg(feature = "lexers-templates")]
    &HTML_TWIG,
    #[cfg(feature = "lexers-ul4")]
    &HTML_UL4,
    #[cfg(feature = "lexers-templates")]
    &HTML_VELOCITY,
    #[cfg(feature = "http")]
    &HTTP,
    #[cfg(feature = "lexers-scripting")]
    &HYBRIS,
    #[cfg(feature = "lexers-lisp")]
    &HYLANG,
    #[cfg(feature = "lexers-int_fiction")]
    &I6T,
    #[cfg(feature = "lexers-unicon")]
    &ICON,
    #[cfg(feature = "lexers-idl")]
    &IDL,
    #[cfg(feature = "lexers-haskell")]
    &IDRIS,
    #[cfg(feature = "lexers-erlang")]
    &IEX,
    #[cfg(feature = "lexers-igor")]
    &IGOR,
    #[cfg(feature = "lexers-int_fiction")]
    &INFORM6,
    #[cfg(feature = "lexers-int_fiction")]
    &INFORM7,
    #[cfg(feature = "ini")]
    &INI,
    #[cfg(feature = "lexers-iolang")]
    &IO,
    #[cfg(feature = "lexers-jvm")]
    &IOKE,
    #[cfg(feature = "lexers-textfmts")]
    &IRC,
    #[cfg(feature = "lexers-theorem")]
    &ISABELLE,
    #[cfg(feature = "lexers-j")]
    &J,
    #[cfg(feature = "lexers-modeling")]
    &JAGS,
    #[cfg(feature = "lexers-lisp")]
    &JANET,
    #[cfg(feature = "lexers-jvm")]
    &JASMIN,
    #[cfg(feature = "java")]
    &JAVA,
    #[cfg(feature = "javascript")]
    &JAVASCRIPT,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_CHEETAH,
    #[cfg(feature = "javascript+django")]
    &JAVASCRIPT_DJANGO,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_LASSO,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_MAKO,
    #[cfg(feature = "lexers-markup")]
    &JAVASCRIPT_MOZPREPROC,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_MYGHTY,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_PHP,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_RUBY,
    #[cfg(feature = "lexers-templates")]
    &JAVASCRIPT_SMARTY,
    #[cfg(feature = "lexers-scripting")]
    &JCL,
    #[cfg(feature = "lexers-julia")]
    &JLCON,
    #[cfg(feature = "lexers-jmespath")]
    &JMESPATH,
    #[cfg(feature = "lexers-templates")]
    &JS_GENSHITEXT,
    #[cfg(feature = "lexers-ul4")]
    &JS_UL4,
    #[cfg(feature = "lexers-grammar_notation")]
    &JSGF,
    #[cfg(feature = "lexers-jslt")]
    &JSLT,
    #[cfg(feature = "json")]
    &JSON,
    #[cfg(feature = "lexers-json5")]
    &JSON5,
    #[cfg(feature = "lexers-data")]
    &JSONLD,
    #[cfg(feature = "lexers-jsonnet")]
    &JSONNET,
    #[cfg(feature = "lexers-templates")]
    &JSP,
    #[cfg(feature = "jsx")]
    &JSX,
    #[cfg(feature = "lexers-julia")]
    &JULIA,
    #[cfg(feature = "lexers-javascript")]
    &JUTTLE,
    #[cfg(feature = "lexers-q")]
    &K,
    #[cfg(feature = "lexers-javascript")]
    &KAL,
    #[cfg(feature = "lexers-configs")]
    &KCONFIG,
    #[cfg(feature = "lexers-textfmts")]
    &KMSG,
    #[cfg(feature = "lexers-haskell")]
    &KOKA,
    #[cfg(feature = "kotlin")]
    &KOTLIN,
    #[cfg(feature = "lexers-kusto")]
    &KQL,
    #[cfg(feature = "lexers-kuin")]
    &KUIN,
    #[cfg(feature = "lexers-javascript")]
    &LASSO,
    #[cfg(feature = "lexers-ldap")]
    &LDAPCONF,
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
    #[cfg(feature = "lexers-lilypond")]
    &LILYPOND,
    #[cfg(feature = "lexers-inferno")]
    &LIMBO,
    #[cfg(feature = "lexers-templates")]
    &LIQUID,
    #[cfg(feature = "lexers-haskell")]
    &LITERATE_AGDA,
    #[cfg(feature = "lexers-haskell")]
    &LITERATE_CRYPTOL,
    #[cfg(feature = "lexers-haskell")]
    &LITERATE_HASKELL,
    #[cfg(feature = "lexers-haskell")]
    &LITERATE_IDRIS,
    #[cfg(feature = "lexers-javascript")]
    &LIVESCRIPT,
    #[cfg(feature = "lexers-asm")]
    &LLVM,
    #[cfg(feature = "lexers-asm")]
    &LLVM_MIR,
    #[cfg(feature = "lexers-asm")]
    &LLVM_MIR_BODY,
    #[cfg(feature = "lexers-objective")]
    &LOGOS,
    #[cfg(feature = "lexers-prolog")]
    &LOGTALK,
    #[cfg(feature = "lexers-scripting")]
    &LSL,
    #[cfg(feature = "lua")]
    &LUA,
    #[cfg(feature = "lexers-scripting")]
    &LUAU,
    #[cfg(feature = "lexers-macaulay2")]
    &MACAULAY2,
    #[cfg(feature = "make")]
    &MAKE,
    #[cfg(feature = "lexers-templates")]
    &MAKO,
    #[cfg(feature = "lexers-maple")]
    &MAPLE,
    #[cfg(feature = "lexers-business")]
    &MAQL,
    #[cfg(feature = "markdown")]
    &MARKDOWN,
    #[cfg(feature = "lexers-javascript")]
    &MASK,
    #[cfg(feature = "lexers-templates")]
    &MASON,
    #[cfg(feature = "lexers-algebra")]
    &MATHEMATICA,
    #[cfg(feature = "matlab")]
    &MATLAB,
    #[cfg(feature = "lexers-matlab")]
    &MATLABSESSION,
    #[cfg(feature = "lexers-maxima")]
    &MAXIMA,
    #[cfg(feature = "lexers-minecraft")]
    &MCFUNCTION,
    #[cfg(feature = "lexers-minecraft")]
    &MCSCHEMA,
    #[cfg(feature = "lexers-meson")]
    &MESON,
    #[cfg(feature = "lexers-mime")]
    &MIME,
    #[cfg(feature = "lexers-d")]
    &MINID,
    #[cfg(feature = "lexers-scripting")]
    &MINISCRIPT,
    #[cfg(feature = "lexers-mips")]
    &MIPS,
    #[cfg(feature = "lexers-modeling")]
    &MODELICA,
    #[cfg(feature = "lexers-modula2")]
    &MODULA2,
    #[cfg(feature = "lexers-mojo")]
    &MOJO,
    #[cfg(feature = "lexers-basic")]
    &MONKEY,
    #[cfg(feature = "lexers-monte")]
    &MONTE,
    #[cfg(feature = "lexers-scripting")]
    &MOOCODE,
    #[cfg(feature = "lexers-scripting")]
    &MOONSCRIPT,
    #[cfg(feature = "lexers-mosel")]
    &MOSEL,
    #[cfg(feature = "lexers-markup")]
    &MOZHASHPREPROC,
    #[cfg(feature = "lexers-markup")]
    &MOZPERCENTPREPROC,
    #[cfg(feature = "lexers-c_like")]
    &MQL,
    #[cfg(feature = "lexers-dsls")]
    &MSCGEN,
    #[cfg(feature = "lexers-algebra")]
    &MUPAD,
    #[cfg(feature = "lexers-actionscript")]
    &MXML,
    #[cfg(feature = "lexers-templates")]
    &MYGHTY,
    #[cfg(feature = "lexers-sql")]
    &MYSQL,
    #[cfg(feature = "lexers-asm")]
    &NASM,
    #[cfg(feature = "lexers-ncl")]
    &NCL,
    #[cfg(feature = "lexers-dotnet")]
    &NEMERLE,
    #[cfg(feature = "lexers-c_like")]
    &NESC,
    #[cfg(feature = "lexers-configs")]
    &NESTEDTEXT,
    #[cfg(feature = "lexers-lisp")]
    &NEWLISP,
    #[cfg(feature = "lexers-smalltalk")]
    &NEWSPEAK,
    #[cfg(feature = "lexers-templates")]
    &NG2,
    #[cfg(feature = "lexers-configs")]
    &NGINX,
    #[cfg(feature = "lexers-nimrod")]
    &NIMROD,
    #[cfg(feature = "lexers-nit")]
    &NIT,
    #[cfg(feature = "nixos")]
    &NIXOS,
    #[cfg(feature = "lexers-javascript")]
    &NODEJSREPL,
    #[cfg(feature = "lexers-textfmts")]
    &NOTMUCH,
    #[cfg(feature = "lexers-installers")]
    &NSIS,
    #[cfg(feature = "lexers-numbair")]
    &NUMBA_IR,
    #[cfg(feature = "lexers-python")]
    &NUMPY,
    #[cfg(feature = "lexers-smv")]
    &NUSMV,
    #[cfg(feature = "lexers-asm")]
    &OBJDUMP,
    #[cfg(feature = "lexers-asm")]
    &OBJDUMP_NASM,
    #[cfg(feature = "lexers-objective")]
    &OBJECTIVE_C,
    #[cfg(feature = "lexers-objective")]
    &OBJECTIVE_C__,
    #[cfg(feature = "lexers-javascript")]
    &OBJECTIVE_J,
    #[cfg(feature = "lexers-ml")]
    &OCAML,
    #[cfg(feature = "lexers-matlab")]
    &OCTAVE,
    #[cfg(feature = "lexers-archetype")]
    &ODIN,
    #[cfg(feature = "lexers-c_like")]
    &OMG_IDL,
    #[cfg(feature = "lexers-ooc")]
    &OOC,
    #[cfg(feature = "lexers-ml")]
    &OPA,
    #[cfg(feature = "lexers-business")]
    &OPENEDGE,
    #[cfg(feature = "lexers-openscad")]
    &OPENSCAD,
    #[cfg(feature = "lexers-markup")]
    &ORG,
    #[cfg(feature = "lexers-configs")]
    &PACMANCONF,
    #[cfg(feature = "lexers-dsls")]
    &PAN,
    #[cfg(feature = "lexers-parasail")]
    &PARASAIL,
    #[cfg(feature = "lexers-pawn")]
    &PAWN,
    #[cfg(feature = "lexers-pddl")]
    &PDDL,
    #[cfg(feature = "lexers-grammar_notation")]
    &PEG,
    #[cfg(feature = "perl")]
    &PERL,
    #[cfg(feature = "lexers-perl")]
    &PERL6,
    #[cfg(feature = "lexers-phix")]
    &PHIX,
    #[cfg(feature = "php")]
    &PHP,
    #[cfg(feature = "lexers-jvm")]
    &PIG,
    #[cfg(feature = "lexers-c_like")]
    &PIKE,
    #[cfg(feature = "lexers-configs")]
    &PKGCONFIG,
    #[cfg(feature = "lexers-sql")]
    &PLPGSQL,
    #[cfg(feature = "lexers-pointless")]
    &POINTLESS,
    #[cfg(feature = "lexers-pony")]
    &PONY,
    #[cfg(feature = "lexers-pascal")]
    &PORTUGOL,
    #[cfg(feature = "lexers-sql")]
    &POSTGRES_EXPLAIN,
    #[cfg(feature = "lexers-sql")]
    &POSTGRESQL,
    #[cfg(feature = "lexers-graphics")]
    &POSTSCRIPT,
    #[cfg(feature = "pot")]
    &POT,
    #[cfg(feature = "lexers-graphics")]
    &POV,
    #[cfg(feature = "powershell")]
    &POWERSHELL,
    #[cfg(feature = "lexers-praat")]
    &PRAAT,
    #[cfg(feature = "lexers-procfile")]
    &PROCFILE,
    #[cfg(feature = "lexers-prolog")]
    &PROLOG,
    #[cfg(feature = "lexers-c_like")]
    &PROMELA,
    #[cfg(feature = "lexers-promql")]
    &PROMQL,
    #[cfg(feature = "lexers-configs")]
    &PROPERTIES,
    #[cfg(feature = "lexers-dsls")]
    &PROTOBUF,
    #[cfg(feature = "lexers-prql")]
    &PRQL,
    #[cfg(feature = "lexers-sql")]
    &PSQL,
    #[cfg(feature = "lexers-php")]
    &PSYSH,
    #[cfg(feature = "lexers-ptx")]
    &PTX,
    #[cfg(feature = "lexers-html")]
    &PUG,
    #[cfg(feature = "lexers-dsls")]
    &PUPPET,
    #[cfg(feature = "lexers-purescript")]
    &PURESCRIPT,
    #[cfg(feature = "lexers-shell")]
    &PWSH_SESSION,
    #[cfg(feature = "lexers-ul4")]
    &PY_UL4,
    #[cfg(feature = "lexers-python")]
    &PY2TB,
    #[cfg(feature = "pycon")]
    &PYCON,
    #[cfg(feature = "lexers-console")]
    &PYPYLOG,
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
    #[cfg(feature = "lexers-qlik")]
    &QLIK,
    #[cfg(feature = "lexers-webmisc")]
    &QML,
    #[cfg(feature = "lexers-qvt")]
    &QVTO,
    #[cfg(feature = "lexers-lisp")]
    &RACKET,
    #[cfg(feature = "lexers-parsers")]
    &RAGEL,
    #[cfg(feature = "lexers-parsers")]
    &RAGEL_C,
    #[cfg(feature = "lexers-parsers")]
    &RAGEL_CPP,
    #[cfg(feature = "lexers-parsers")]
    &RAGEL_D,
    #[cfg(feature = "lexers-parsers")]
    &RAGEL_EM,
    #[cfg(feature = "lexers-parsers")]
    &RAGEL_JAVA,
    #[cfg(feature = "lexers-parsers")]
    &RAGEL_OBJC,
    #[cfg(feature = "lexers-parsers")]
    &RAGEL_RUBY,
    #[cfg(feature = "lexers-ruby")]
    &RBCON,
    #[cfg(feature = "lexers-r")]
    &RCONSOLE,
    #[cfg(feature = "lexers-r")]
    &RD,
    #[cfg(feature = "lexers-ml")]
    &REASONML,
    #[cfg(feature = "lexers-rebol")]
    &REBOL,
    #[cfg(feature = "lexers-rebol")]
    &RED,
    #[cfg(feature = "lexers-esoteric")]
    &REDCODE,
    #[cfg(feature = "lexers-configs")]
    &REGISTRY,
    #[cfg(feature = "lexers-rego")]
    &REGO,
    #[cfg(feature = "lexers-rell")]
    &RELL,
    #[cfg(feature = "lexers-resource")]
    &RESOURCEBUNDLE,
    #[cfg(feature = "restructuredtext")]
    &RESTRUCTUREDTEXT,
    #[cfg(feature = "lexers-scripting")]
    &REXX,
    #[cfg(feature = "lexers-templates")]
    &RHTML,
    #[cfg(feature = "lexers-ride")]
    &RIDE,
    #[cfg(feature = "lexers-rita")]
    &RITA,
    #[cfg(feature = "lexers-rnc")]
    &RNG_COMPACT,
    #[cfg(feature = "lexers-roboconf")]
    &ROBOCONF_GRAPH,
    #[cfg(feature = "lexers-roboconf")]
    &ROBOCONF_INSTANCES,
    #[cfg(feature = "lexers-robotframework")]
    &ROBOTFRAMEWORK,
    #[cfg(feature = "lexers-sql")]
    &RQL,
    #[cfg(feature = "lexers-dsls")]
    &RSL,
    #[cfg(feature = "ruby")]
    &RUBY,
    #[cfg(feature = "rust")]
    &RUST,
    #[cfg(feature = "lexers-jvm")]
    &SARL,
    #[cfg(feature = "lexers-sas")]
    &SAS,
    #[cfg(feature = "lexers-css")]
    &SASS,
    #[cfg(feature = "lexers-savi")]
    &SAVI,
    #[cfg(feature = "lexers-jvm")]
    &SCALA,
    #[cfg(feature = "lexers-html")]
    &SCAML,
    #[cfg(feature = "lexers-scdoc")]
    &SCDOC,
    #[cfg(feature = "lexers-lisp")]
    &SCHEME,
    #[cfg(feature = "lexers-matlab")]
    &SCILAB,
    #[cfg(feature = "lexers-css")]
    &SCSS,
    #[cfg(feature = "lexers-textedit")]
    &SED,
    #[cfg(feature = "lexers-sgf")]
    &SGF,
    #[cfg(feature = "lexers-lisp")]
    &SHEN,
    #[cfg(feature = "lexers-rdf")]
    &SHEXC,
    #[cfg(feature = "lexers-sieve")]
    &SIEVE,
    #[cfg(feature = "lexers-verification")]
    &SILVER,
    #[cfg(feature = "lexers-configs")]
    &SINGULARITY,
    #[cfg(feature = "lexers-slash")]
    &SLASH,
    #[cfg(feature = "lexers-webmisc")]
    &SLIM,
    #[cfg(feature = "lexers-shell")]
    &SLURM,
    #[cfg(feature = "lexers-dalvik")]
    &SMALI,
    #[cfg(feature = "lexers-smalltalk")]
    &SMALLTALK,
    #[cfg(feature = "lexers-templates")]
    &SMARTY,
    #[cfg(feature = "lexers-smithy")]
    &SMITHY,
    #[cfg(feature = "lexers-ml")]
    &SML,
    #[cfg(feature = "lexers-minecraft")]
    &SNBT,
    #[cfg(feature = "lexers-snobol")]
    &SNOBOL,
    #[cfg(feature = "lexers-dsls")]
    &SNOWBALL,
    #[cfg(feature = "lexers-solidity")]
    &SOLIDITY,
    #[cfg(feature = "lexers-sophia")]
    &SOPHIA,
    #[cfg(feature = "lexers-pawn")]
    &SP,
    #[cfg(feature = "lexers-rdf")]
    &SPARQL,
    #[cfg(feature = "lexers-installers")]
    &SPEC,
    #[cfg(feature = "lexers-spice")]
    &SPICE,
    #[cfg(feature = "splus")]
    &SPLUS,
    #[cfg(feature = "sql")]
    &SQL,
    #[cfg(feature = "sql+jinja")]
    &SQL_JINJA,
    #[cfg(feature = "lexers-sql")]
    &SQLITE3,
    #[cfg(feature = "lexers-configs")]
    &SQUIDCONF,
    #[cfg(feature = "lexers-srcinfo")]
    &SRCINFO,
    #[cfg(feature = "lexers-templates")]
    &SSP,
    #[cfg(feature = "lexers-modeling")]
    &STAN,
    #[cfg(feature = "lexers-stata")]
    &STATA,
    #[cfg(feature = "lexers-supercollider")]
    &SUPERCOLLIDER,
    #[cfg(feature = "swift")]
    &SWIFT,
    #[cfg(feature = "lexers-c_like")]
    &SWIG,
    #[cfg(feature = "lexers-configs")]
    &SYSTEMD,
    #[cfg(feature = "lexers-hdl")]
    &SYSTEMVERILOG,
    #[cfg(feature = "lexers-tablegen")]
    &TABLEGEN,
    #[cfg(feature = "lexers-tact")]
    &TACT,
    #[cfg(feature = "lexers-int_fiction")]
    &TADS3,
    #[cfg(feature = "lexers-tal")]
    &TAL,
    #[cfg(feature = "lexers-testing")]
    &TAP,
    #[cfg(feature = "lexers-asm")]
    &TASM,
    #[cfg(feature = "lexers-tcl")]
    &TCL,
    #[cfg(feature = "lexers-shell")]
    &TCSH,
    #[cfg(feature = "lexers-shell")]
    &TCSHCON,
    #[cfg(feature = "lexers-templates")]
    &TEA,
    #[cfg(feature = "lexers-teal")]
    &TEAL,
    #[cfg(feature = "lexers-teraterm")]
    &TERATERMMACRO,
    #[cfg(feature = "lexers-configs")]
    &TERMCAP,
    #[cfg(feature = "lexers-configs")]
    &TERMINFO,
    #[cfg(feature = "terraform")]
    &TERRAFORM,
    #[cfg(feature = "tex")]
    &TEX,
    #[cfg(feature = "lexers-dsls")]
    &THRIFT,
    #[cfg(feature = "lexers-thingsdb")]
    &TI,
    #[cfg(feature = "lexers-markup")]
    &TID,
    #[cfg(feature = "lexers-tlb")]
    &TLB,
    #[cfg(feature = "lexers-tls")]
    &TLS,
    #[cfg(feature = "lexers-tnt")]
    &TNT,
    #[cfg(feature = "lexers-textfmts")]
    &TODOTXT,
    #[cfg(feature = "toml")]
    &TOML,
    #[cfg(feature = "lexers-markup")]
    &TRAC_WIKI,
    #[cfg(feature = "lexers-trafficscript")]
    &TRAFFICSCRIPT,
    #[cfg(feature = "lexers-parsers")]
    &TREETOP,
    #[cfg(feature = "lexers-sql")]
    &TSQL,
    #[cfg(feature = "lexers-jsx")]
    &TSX,
    #[cfg(feature = "lexers-rdf")]
    &TURTLE,
    #[cfg(feature = "lexers-templates")]
    &TWIG,
    #[cfg(feature = "typescript")]
    &TYPESCRIPT,
    #[cfg(feature = "lexers-typoscript")]
    &TYPOSCRIPT,
    #[cfg(feature = "lexers-typoscript")]
    &TYPOSCRIPTCSSDATA,
    #[cfg(feature = "lexers-typoscript")]
    &TYPOSCRIPTHTMLDATA,
    #[cfg(feature = "lexers-typst")]
    &TYPST,
    #[cfg(feature = "lexers-unicon")]
    &UCODE,
    #[cfg(feature = "lexers-ul4")]
    &UL4,
    #[cfg(feature = "lexers-unicon")]
    &UNICON,
    #[cfg(feature = "lexers-configs")]
    &UNIXCONFIG,
    #[cfg(feature = "lexers-urbi")]
    &URBISCRIPT,
    #[cfg(feature = "lexers-html")]
    &URLENCODED,
    #[cfg(feature = "lexers-usd")]
    &USD,
    #[cfg(feature = "lexers-c_like")]
    &VALA,
    #[cfg(feature = "vb.net")]
    &VB_NET,
    #[cfg(feature = "lexers-basic")]
    &VBSCRIPT,
    #[cfg(feature = "lexers-varnish")]
    &VCL,
    #[cfg(feature = "lexers-varnish")]
    &VCLSNIPPETS,
    #[cfg(feature = "lexers-console")]
    &VCTREESTATUS,
    #[cfg(feature = "lexers-templates")]
    &VELOCITY,
    #[cfg(feature = "lexers-verifpal")]
    &VERIFPAL,
    #[cfg(feature = "lexers-hdl")]
    &VERILOG,
    #[cfg(feature = "lexers-dsls")]
    &VGL,
    #[cfg(feature = "lexers-hdl")]
    &VHDL,
    #[cfg(feature = "lexers-textedit")]
    &VIM,
    #[cfg(feature = "lexers-vip")]
    &VISUALPROLOG,
    #[cfg(feature = "lexers-vip")]
    &VISUALPROLOGGRAMMAR,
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
    #[cfg(feature = "lexers-whiley")]
    &WHILEY,
    #[cfg(feature = "lexers-markup")]
    &WIKITEXT,
    #[cfg(feature = "lexers-wowtoc")]
    &WOWTOC,
    #[cfg(feature = "lexers-wren")]
    &WREN,
    #[cfg(feature = "lexers-x10")]
    &X10,
    #[cfg(feature = "xml")]
    &XML,
    #[cfg(feature = "lexers-templates")]
    &XML_CHEETAH,
    #[cfg(feature = "xml+django")]
    &XML_DJANGO,
    #[cfg(feature = "lexers-templates")]
    &XML_EVOQUE,
    #[cfg(feature = "lexers-templates")]
    &XML_LASSO,
    #[cfg(feature = "lexers-templates")]
    &XML_MAKO,
    #[cfg(feature = "lexers-templates")]
    &XML_MYGHTY,
    #[cfg(feature = "lexers-templates")]
    &XML_PHP,
    #[cfg(feature = "lexers-templates")]
    &XML_RUBY,
    #[cfg(feature = "lexers-templates")]
    &XML_SMARTY,
    #[cfg(feature = "lexers-ul4")]
    &XML_UL4,
    #[cfg(feature = "lexers-templates")]
    &XML_VELOCITY,
    #[cfg(feature = "lexers-xorg")]
    &XORG_CONF,
    #[cfg(feature = "lexers-dotnet")]
    &XPP,
    #[cfg(feature = "lexers-webmisc")]
    &XQUERY,
    #[cfg(feature = "lexers-html")]
    &XSLT,
    #[cfg(feature = "lexers-jvm")]
    &XTEND,
    #[cfg(feature = "lexers-markup")]
    &XUL_MOZPREPROC,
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
    #[cfg(feature = "lexers-php")]
    &ZEPHIR,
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
    #[cfg(feature = "lexers-archetype")]
    ("adl", &ADL_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("agda", &AGDA_DATA),
    #[cfg(feature = "lexers-esoteric")]
    ("aheui", &AHEUI_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("alloy", &ALLOY_DATA),
    #[cfg(feature = "lexers-ambient")]
    ("ambienttalk", &AMBIENTTALK_DATA),
    #[cfg(feature = "lexers-amdgpu")]
    ("amdgpu", &AMDGPU_DATA),
    #[cfg(feature = "lexers-ampl")]
    ("ampl", &AMPL_DATA),
    #[cfg(feature = "lexers-soong")]
    ("androidbp", &ANDROIDBP_DATA),
    #[cfg(feature = "lexers-apdlexer")]
    ("ansys", &ANSYS_DATA),
    #[cfg(feature = "lexers-parsers")]
    ("antlr", &ANTLR_DATA),
    #[cfg(feature = "lexers-configs")]
    ("apacheconf", &APACHECONF_DATA),
    #[cfg(feature = "lexers-apl")]
    ("apl", &APL_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("applescript", &APPLESCRIPT_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("arduino", &ARDUINO_DATA),
    #[cfg(feature = "lexers-arrow")]
    ("arrow", &ARROW_DATA),
    #[cfg(feature = "lexers-arturo")]
    ("arturo", &ARTURO_DATA),
    #[cfg(feature = "lexers-asc")]
    ("asc", &ASC_DATA),
    #[cfg(feature = "lexers-asn1")]
    ("asn1", &ASN1_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("aspectj", &ASPECTJ_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("aspx-generic", &ASPX_GENERIC_DATA),
    #[cfg(feature = "lexers-graphics")]
    ("asymptote", &ASYMPTOTE_DATA),
    #[cfg(feature = "lexers-configs")]
    ("augeas", &AUGEAS_DATA),
    #[cfg(feature = "lexers-automation")]
    ("autohotkey", &AUTOHOTKEY_DATA),
    #[cfg(feature = "lexers-automation")]
    ("autoit", &AUTOIT_DATA),
    #[cfg(feature = "lexers-textedit")]
    ("awk", &AWK_DATA),
    #[cfg(feature = "lexers-bare")]
    ("bare", &BARE_DATA),
    #[cfg(feature = "basemake")]
    ("basemake", &BASEMAKE_DATA),
    #[cfg(any(feature = "basemake", feature = "bash", feature = "docker", feature = "lexers-configs", feature = "lexers-shell"))]
    ("bash", &BASH_DATA),
    #[cfg(feature = "lexers-shell")]
    ("batch", &BATCH_DATA),
    #[cfg(feature = "lexers-basic")]
    ("bbcbasic", &BBCBASIC_DATA),
    #[cfg(feature = "lexers-markup")]
    ("bbcode", &BBCODE_DATA),
    #[cfg(feature = "lexers-algebra")]
    ("bc", &BC_DATA),
    #[cfg(feature = "lexers-bdd")]
    ("bdd", &BDD_DATA),
    #[cfg(feature = "lexers-esoteric")]
    ("befunge", &BEFUNGE_DATA),
    #[cfg(feature = "lexers-berry")]
    ("berry", &BERRY_DATA),
    #[cfg(feature = "bibtex")]
    ("bibtex", &BIBTEX_DATA),
    #[cfg(feature = "lexers-bitbake")]
    ("bitbake", &BITBAKE_DATA),
    #[cfg(feature = "lexers-basic")]
    ("blitzbasic", &BLITZBASIC_DATA),
    #[cfg(feature = "lexers-basic")]
    ("blitzmax", &BLITZMAX_DATA),
    #[cfg(feature = "lexers-blueprint")]
    ("blueprint", &BLUEPRINT_DATA),
    #[cfg(feature = "lexers-grammar_notation")]
    ("bnf", &BNF_DATA),
    #[cfg(feature = "lexers-boa")]
    ("boa", &BOA_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("boo", &BOO_DATA),
    #[cfg(feature = "lexers-verification")]
    ("boogie", &BOOGIE_DATA),
    #[cfg(feature = "lexers-bqn")]
    ("bqn", &BQN_DATA),
    #[cfg(feature = "lexers-esoteric")]
    ("brainfuck", &BRAINFUCK_DATA),
    #[cfg(feature = "lexers-bibtex")]
    ("bst", &BST_DATA),
    #[cfg(feature = "lexers-modeling")]
    ("bugs", &BUGS_DATA),
    #[cfg(any(feature = "c", feature = "lexers-asm", feature = "lexers-c_like"))]
    ("c", &C_DATA),
    #[cfg(feature = "lexers-asm")]
    ("ca65", &CA65_DATA),
    #[cfg(feature = "lexers-configs")]
    ("caddyfile", &CADDYFILE_DATA),
    #[cfg(feature = "lexers-archetype")]
    ("cadl", &CADL_DATA),
    #[cfg(feature = "lexers-esoteric")]
    ("camkes", &CAMKES_DATA),
    #[cfg(feature = "lexers-esoteric")]
    ("capdl", &CAPDL_DATA),
    #[cfg(feature = "lexers-capnproto")]
    ("capnp", &CAPNP_DATA),
    #[cfg(feature = "lexers-carbon")]
    ("carbon", &CARBON_DATA),
    #[cfg(feature = "lexers-basic")]
    ("cbmbas", &CBMBAS_DATA),
    #[cfg(feature = "lexers-cddl")]
    ("cddl", &CDDL_DATA),
    #[cfg(feature = "lexers-cel")]
    ("cel", &CEL_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("ceylon", &CEYLON_DATA),
    #[cfg(feature = "lexers-templates")]
    ("cf", &CF_DATA),
    #[cfg(feature = "lexers-configs")]
    ("cfengine3", &CFENGINE3_DATA),
    #[cfg(feature = "lexers-templates")]
    ("cfs", &CFS_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("chaiscript", &CHAISCRIPT_DATA),
    #[cfg(feature = "lexers-chapel")]
    ("chapel", &CHAPEL_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("charmci", &CHARMCI_DATA),
    #[cfg(feature = "lexers-templates")]
    ("cheetah", &CHEETAH_DATA),
    #[cfg(feature = "lexers-templates")]
    ("cheetah-python", &CHEETAH_PYTHON_DATA),
    #[cfg(feature = "lexers-webmisc")]
    ("cirru", &CIRRU_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("clay", &CLAY_DATA),
    #[cfg(feature = "lexers-clean")]
    ("clean", &CLEAN_DATA),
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
    #[cfg(feature = "lexers-comal")]
    ("comal", &COMAL_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("common-lisp", &COMMON_LISP_DATA),
    #[cfg(feature = "lexers-oberon")]
    ("componentpascal", &COMPONENTPASCAL_DATA),
    #[cfg(feature = "console")]
    ("console", &CONSOLE_DATA),
    #[cfg(feature = "lexers-theorem")]
    ("coq", &COQ_DATA),
    #[cfg(feature = "lexers-cplint")]
    ("cplint", &CPLINT_DATA),
    #[cfg(any(feature = "cpp", feature = "lexers-asm", feature = "lexers-c_like", feature = "lexers-freefem", feature = "lexers-parsers"))]
    ("cpp", &CPP_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("cpsa", &CPSA_DATA),
    #[cfg(feature = "lexers-crystal")]
    ("cr", &CR_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("crmsh", &CRMSH_DATA),
    #[cfg(feature = "lexers-d")]
    ("croc", &CROC_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("cryptol", &CRYPTOL_DATA),
    #[cfg(any(feature = "csharp", feature = "lexers-dotnet"))]
    ("csharp", &CSHARP_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("csharp-unicodelevel-full", &CSHARP_UNICODELEVEL_FULL_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("csharp-unicodelevel-none", &CSHARP_UNICODELEVEL_NONE_DATA),
    #[cfg(feature = "lexers-csound")]
    ("csound", &CSOUND_DATA),
    #[cfg(feature = "lexers-csound")]
    ("csound-document", &CSOUND_DOCUMENT_DATA),
    #[cfg(feature = "lexers-csound")]
    ("csound-score", &CSOUND_SCORE_DATA),
    #[cfg(any(feature = "css", feature = "html", feature = "lexers-html", feature = "lexers-markup", feature = "lexers-modeling", feature = "lexers-webmisc"))]
    ("css", &CSS_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("cuda", &CUDA_DATA),
    #[cfg(feature = "lexers-graph")]
    ("cypher", &CYPHER_DATA),
    #[cfg(feature = "lexers-python")]
    ("cython", &CYTHON_DATA),
    #[cfg(any(feature = "lexers-d", feature = "lexers-parsers"))]
    ("d", &D_DATA),
    #[cfg(feature = "dart")]
    ("dart", &DART_DATA),
    #[cfg(feature = "lexers-asm")]
    ("dasm16", &DASM16_DATA),
    #[cfg(feature = "lexers-dax")]
    ("dax", &DAX_DATA),
    #[cfg(feature = "lexers-installers")]
    ("debcontrol", &DEBCONTROL_DATA),
    #[cfg(feature = "lexers-installers")]
    ("debian.sources", &DEBIAN_SOURCES_DATA),
    #[cfg(feature = "lexers-installers")]
    ("debsources", &DEBSOURCES_DATA),
    #[cfg(feature = "lexers-pascal")]
    ("delphi", &DELPHI_DATA),
    #[cfg(feature = "lexers-configs")]
    ("desktop", &DESKTOP_DATA),
    #[cfg(feature = "lexers-devicetree")]
    ("devicetree", &DEVICETREE_DATA),
    #[cfg(feature = "lexers-python")]
    ("dg", &DG_DATA),
    #[cfg(feature = "diff")]
    ("diff", &DIFF_DATA),
    #[cfg(feature = "django")]
    ("django", &DJANGO_DATA),
    #[cfg(any(feature = "docker", feature = "lexers-configs"))]
    ("docker", &DOCKER_DATA),
    #[cfg(feature = "lexers-shell")]
    ("doscon", &DOSCON_DATA),
    #[cfg(feature = "lexers-diff")]
    ("dpatch", &DPATCH_DATA),
    #[cfg(feature = "lexers-html")]
    ("dtd", &DTD_DATA),
    #[cfg(feature = "lexers-webmisc")]
    ("duel", &DUEL_DATA),
    #[cfg(feature = "lexers-dylan")]
    ("dylan", &DYLAN_DATA),
    #[cfg(feature = "lexers-dylan")]
    ("dylan-console", &DYLAN_CONSOLE_DATA),
    #[cfg(feature = "lexers-dylan")]
    ("dylan-lid", &DYLAN_LID_DATA),
    #[cfg(feature = "lexers-javascript")]
    ("earl-grey", &EARL_GREY_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("easytrieve", &EASYTRIEVE_DATA),
    #[cfg(feature = "lexers-parsers")]
    ("ebnf", &EBNF_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("ec", &EC_DATA),
    #[cfg(feature = "lexers-ecl")]
    ("ecl", &ECL_DATA),
    #[cfg(feature = "lexers-eiffel")]
    ("eiffel", &EIFFEL_DATA),
    #[cfg(feature = "lexers-erlang")]
    ("elixir", &ELIXIR_DATA),
    #[cfg(feature = "lexers-elm")]
    ("elm", &ELM_DATA),
    #[cfg(feature = "lexers-elpi")]
    ("elpi", &ELPI_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("emacs-lisp", &EMACS_LISP_DATA),
    #[cfg(feature = "lexers-email")]
    ("email-header", &EMAIL_HEADER_DATA),
    #[cfg(feature = "lexers-erlang")]
    ("erl", &ERL_DATA),
    #[cfg(feature = "lexers-erlang")]
    ("erlang", &ERLANG_DATA),
    #[cfg(feature = "lexers-templates")]
    ("evoque", &EVOQUE_DATA),
    #[cfg(feature = "lexers-shell")]
    ("execline", &EXECLINE_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("extempore", &EXTEMPORE_DATA),
    #[cfg(feature = "lexers-ezhil")]
    ("ezhil", &EZHIL_DATA),
    #[cfg(feature = "lexers-factor")]
    ("factor", &FACTOR_DATA),
    #[cfg(feature = "lexers-fantom")]
    ("fan", &FAN_DATA),
    #[cfg(feature = "lexers-ruby")]
    ("fancy", &FANCY_DATA),
    #[cfg(feature = "lexers-felix")]
    ("felix", &FELIX_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("fennel", &FENNEL_DATA),
    #[cfg(feature = "lexers-fift")]
    ("fift", &FIFT_DATA),
    #[cfg(feature = "lexers-shell")]
    ("fish", &FISH_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("flatline", &FLATLINE_DATA),
    #[cfg(feature = "lexers-floscript")]
    ("floscript", &FLOSCRIPT_DATA),
    #[cfg(feature = "lexers-forth")]
    ("forth", &FORTH_DATA),
    #[cfg(feature = "lexers-fortran")]
    ("fortran", &FORTRAN_DATA),
    #[cfg(feature = "lexers-fortran")]
    ("fortranfixed", &FORTRANFIXED_DATA),
    #[cfg(feature = "lexers-foxpro")]
    ("foxpro", &FOXPRO_DATA),
    #[cfg(feature = "lexers-freefem")]
    ("freefem", &FREEFEM_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("fsharp", &FSHARP_DATA),
    #[cfg(feature = "lexers-ml")]
    ("fstar", &FSTAR_DATA),
    #[cfg(feature = "lexers-func")]
    ("func", &FUNC_DATA),
    #[cfg(feature = "lexers-futhark")]
    ("futhark", &FUTHARK_DATA),
    #[cfg(feature = "lexers-algebra")]
    ("gap", &GAP_DATA),
    #[cfg(feature = "lexers-asm")]
    ("gas", &GAS_DATA),
    #[cfg(feature = "lexers-gcodelexer")]
    ("gcode", &GCODE_DATA),
    #[cfg(feature = "gdscript")]
    ("gdscript", &GDSCRIPT_DATA),
    #[cfg(feature = "lexers-templates")]
    ("genshi-markup", &GENSHI_MARKUP_DATA),
    #[cfg(feature = "lexers-templates")]
    ("genshitext", &GENSHITEXT_DATA),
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
    #[cfg(feature = "lexers-jvm")]
    ("golo", &GOLO_DATA),
    #[cfg(feature = "lexers-business")]
    ("gooddata-cl", &GOODDATA_CL_DATA),
    #[cfg(feature = "lexers-sql")]
    ("googlesql", &GOOGLESQL_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("gosu", &GOSU_DATA),
    #[cfg(feature = "lexers-graphql")]
    ("graphql", &GRAPHQL_DATA),
    #[cfg(feature = "lexers-graphviz")]
    ("graphviz", &GRAPHVIZ_DATA),
    #[cfg(feature = "lexers-markup")]
    ("groff", &GROFF_DATA),
    #[cfg(feature = "groovy")]
    ("groovy", &GROOVY_DATA),
    #[cfg(feature = "lexers-gsql")]
    ("gsql", &GSQL_DATA),
    #[cfg(feature = "lexers-html")]
    ("haml", &HAML_DATA),
    #[cfg(feature = "handlebars")]
    ("handlebars", &HANDLEBARS_DATA),
    #[cfg(feature = "lexers-hare")]
    ("hare", &HARE_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("haskell", &HASKELL_DATA),
    #[cfg(feature = "lexers-haxe")]
    ("haxe", &HAXE_DATA),
    #[cfg(feature = "lexers-haxe")]
    ("haxeml", &HAXEML_DATA),
    #[cfg(feature = "lexers-hexdump")]
    ("hexdump", &HEXDUMP_DATA),
    #[cfg(feature = "lexers-graphics")]
    ("hlsl", &HLSL_DATA),
    #[cfg(feature = "lexers-asm")]
    ("hsail", &HSAIL_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("hspec", &HSPEC_DATA),
    #[cfg(any(feature = "html", feature = "lexers-html", feature = "lexers-modeling"))]
    ("html", &HTML_DATA),
    #[cfg(feature = "http")]
    ("http", &HTTP_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("hybris", &HYBRIS_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("hylang", &HYLANG_DATA),
    #[cfg(feature = "lexers-int_fiction")]
    ("i6t", &I6T_DATA),
    #[cfg(feature = "lexers-unicon")]
    ("icon", &ICON_DATA),
    #[cfg(feature = "lexers-idl")]
    ("idl", &IDL_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("idris", &IDRIS_DATA),
    #[cfg(feature = "lexers-erlang")]
    ("iex", &IEX_DATA),
    #[cfg(feature = "lexers-igor")]
    ("igor", &IGOR_DATA),
    #[cfg(feature = "lexers-int_fiction")]
    ("inform6", &INFORM6_DATA),
    #[cfg(feature = "lexers-int_fiction")]
    ("inform7", &INFORM7_DATA),
    #[cfg(feature = "lexers-int_fiction")]
    ("inform7-i6t-inline", &INFORM7_I6T_INLINE_DATA),
    #[cfg(feature = "lexers-int_fiction")]
    ("inform7-i6t-use-option", &INFORM7_I6T_USE_OPTION_DATA),
    #[cfg(feature = "ini")]
    ("ini", &INI_DATA),
    #[cfg(feature = "lexers-iolang")]
    ("io", &IO_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("ioke", &IOKE_DATA),
    #[cfg(feature = "lexers-textfmts")]
    ("irc", &IRC_DATA),
    #[cfg(feature = "lexers-theorem")]
    ("isabelle", &ISABELLE_DATA),
    #[cfg(feature = "lexers-j")]
    ("j", &J_DATA),
    #[cfg(feature = "lexers-modeling")]
    ("jags", &JAGS_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("janet", &JANET_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("jasmin", &JASMIN_DATA),
    #[cfg(any(feature = "java", feature = "lexers-jvm"))]
    ("java", &JAVA_DATA),
    #[cfg(any(feature = "javascript", feature = "lexers-html"))]
    ("javascript", &JAVASCRIPT_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("jcl", &JCL_DATA),
    #[cfg(feature = "lexers-jmespath")]
    ("jmespath", &JMESPATH_DATA),
    #[cfg(feature = "lexers-grammar_notation")]
    ("jsgf", &JSGF_DATA),
    #[cfg(feature = "lexers-jslt")]
    ("jslt", &JSLT_DATA),
    #[cfg(feature = "lexers-json5")]
    ("json5", &JSON5_DATA),
    #[cfg(feature = "lexers-data")]
    ("jsonld", &JSONLD_DATA),
    #[cfg(feature = "lexers-jsonnet")]
    ("jsonnet", &JSONNET_DATA),
    #[cfg(feature = "lexers-templates")]
    ("jsp-root", &JSP_ROOT_DATA),
    #[cfg(any(feature = "jsx", feature = "lexers-jsx"))]
    ("jsx", &JSX_DATA),
    #[cfg(feature = "lexers-julia")]
    ("julia", &JULIA_DATA),
    #[cfg(feature = "lexers-javascript")]
    ("juttle", &JUTTLE_DATA),
    #[cfg(feature = "lexers-q")]
    ("k", &K_DATA),
    #[cfg(feature = "lexers-javascript")]
    ("kal", &KAL_DATA),
    #[cfg(feature = "lexers-configs")]
    ("kconfig", &KCONFIG_DATA),
    #[cfg(feature = "lexers-textfmts")]
    ("kmsg", &KMSG_DATA),
    #[cfg(feature = "lexers-haskell")]
    ("koka", &KOKA_DATA),
    #[cfg(any(feature = "kotlin", feature = "lexers-jvm"))]
    ("kotlin", &KOTLIN_DATA),
    #[cfg(feature = "lexers-kusto")]
    ("kql", &KQL_DATA),
    #[cfg(feature = "lexers-kuin")]
    ("kuin", &KUIN_DATA),
    #[cfg(any(feature = "lexers-javascript", feature = "lexers-templates"))]
    ("lasso", &LASSO_DATA),
    #[cfg(feature = "lexers-ldap")]
    ("ldapconf", &LDAPCONF_DATA),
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
    #[cfg(feature = "lexers-lilypond")]
    ("lilypond", &LILYPOND_DATA),
    #[cfg(feature = "lexers-inferno")]
    ("limbo", &LIMBO_DATA),
    #[cfg(feature = "lexers-templates")]
    ("liquid", &LIQUID_DATA),
    #[cfg(feature = "lexers-javascript")]
    ("livescript", &LIVESCRIPT_DATA),
    #[cfg(feature = "lexers-asm")]
    ("llvm", &LLVM_DATA),
    #[cfg(feature = "lexers-asm")]
    ("llvm-mir", &LLVM_MIR_DATA),
    #[cfg(feature = "lexers-asm")]
    ("llvm-mir-body", &LLVM_MIR_BODY_DATA),
    #[cfg(feature = "lexers-objective")]
    ("logos", &LOGOS_DATA),
    #[cfg(feature = "lexers-prolog")]
    ("logtalk", &LOGTALK_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("lsl", &LSL_DATA),
    #[cfg(any(feature = "lexers-scripting", feature = "lua"))]
    ("lua", &LUA_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("luau", &LUAU_DATA),
    #[cfg(feature = "lexers-macaulay2")]
    ("macaulay2", &MACAULAY2_DATA),
    #[cfg(feature = "make")]
    ("make", &MAKE_DATA),
    #[cfg(feature = "lexers-templates")]
    ("mako", &MAKO_DATA),
    #[cfg(feature = "lexers-maple")]
    ("maple", &MAPLE_DATA),
    #[cfg(feature = "lexers-business")]
    ("maql", &MAQL_DATA),
    #[cfg(any(feature = "lexers-markup", feature = "markdown"))]
    ("markdown", &MARKDOWN_DATA),
    #[cfg(any(feature = "lexers-javascript", feature = "lexers-templates"))]
    ("mask", &MASK_DATA),
    #[cfg(feature = "lexers-templates")]
    ("mason", &MASON_DATA),
    #[cfg(feature = "lexers-algebra")]
    ("mathematica", &MATHEMATICA_DATA),
    #[cfg(feature = "matlab")]
    ("matlab", &MATLAB_DATA),
    #[cfg(feature = "lexers-maxima")]
    ("maxima", &MAXIMA_DATA),
    #[cfg(feature = "lexers-minecraft")]
    ("mcfunction", &MCFUNCTION_DATA),
    #[cfg(feature = "lexers-minecraft")]
    ("mcschema", &MCSCHEMA_DATA),
    #[cfg(feature = "lexers-meson")]
    ("meson", &MESON_DATA),
    #[cfg(feature = "lexers-mime")]
    ("mime", &MIME_DATA),
    #[cfg(feature = "lexers-d")]
    ("minid", &MINID_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("miniscript", &MINISCRIPT_DATA),
    #[cfg(feature = "lexers-mips")]
    ("mips", &MIPS_DATA),
    #[cfg(feature = "lexers-modeling")]
    ("modelica", &MODELICA_DATA),
    #[cfg(feature = "lexers-modula2")]
    ("modula2", &MODULA2_DATA),
    #[cfg(feature = "lexers-mojo")]
    ("mojo", &MOJO_DATA),
    #[cfg(feature = "lexers-basic")]
    ("monkey", &MONKEY_DATA),
    #[cfg(feature = "lexers-monte")]
    ("monte", &MONTE_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("moocode", &MOOCODE_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("moonscript", &MOONSCRIPT_DATA),
    #[cfg(feature = "lexers-mosel")]
    ("mosel", &MOSEL_DATA),
    #[cfg(feature = "lexers-markup")]
    ("mozhashpreproc", &MOZHASHPREPROC_DATA),
    #[cfg(feature = "lexers-markup")]
    ("mozpercentpreproc", &MOZPERCENTPREPROC_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("mql", &MQL_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("mscgen", &MSCGEN_DATA),
    #[cfg(feature = "lexers-algebra")]
    ("mupad", &MUPAD_DATA),
    #[cfg(feature = "lexers-actionscript")]
    ("mxml", &MXML_DATA),
    #[cfg(feature = "lexers-templates")]
    ("myghty", &MYGHTY_DATA),
    #[cfg(feature = "lexers-sql")]
    ("mysql", &MYSQL_DATA),
    #[cfg(feature = "lexers-asm")]
    ("nasm", &NASM_DATA),
    #[cfg(feature = "lexers-ncl")]
    ("ncl", &NCL_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("nemerle", &NEMERLE_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("nemerle-unicodelevel-full", &NEMERLE_UNICODELEVEL_FULL_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("nemerle-unicodelevel-none", &NEMERLE_UNICODELEVEL_NONE_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("nesc", &NESC_DATA),
    #[cfg(feature = "lexers-configs")]
    ("nestedtext", &NESTEDTEXT_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("newlisp", &NEWLISP_DATA),
    #[cfg(feature = "lexers-smalltalk")]
    ("newspeak", &NEWSPEAK_DATA),
    #[cfg(feature = "lexers-templates")]
    ("ng2", &NG2_DATA),
    #[cfg(feature = "lexers-configs")]
    ("nginx", &NGINX_DATA),
    #[cfg(feature = "lexers-nimrod")]
    ("nimrod", &NIMROD_DATA),
    #[cfg(feature = "lexers-nit")]
    ("nit", &NIT_DATA),
    #[cfg(feature = "nixos")]
    ("nixos", &NIXOS_DATA),
    #[cfg(feature = "lexers-textfmts")]
    ("notmuch", &NOTMUCH_DATA),
    #[cfg(feature = "lexers-installers")]
    ("nsis", &NSIS_DATA),
    #[cfg(feature = "lexers-numbair")]
    ("numba_ir", &NUMBA_IR_DATA),
    #[cfg(feature = "lexers-python")]
    ("numpy", &NUMPY_DATA),
    #[cfg(feature = "lexers-smv")]
    ("nusmv", &NUSMV_DATA),
    #[cfg(feature = "lexers-asm")]
    ("objdump", &OBJDUMP_DATA),
    #[cfg(feature = "lexers-asm")]
    ("objdump-nasm", &OBJDUMP_NASM_DATA),
    #[cfg(any(feature = "lexers-objective", feature = "lexers-parsers"))]
    ("objective-c", &OBJECTIVE_C_DATA),
    #[cfg(any(feature = "lexers-objective", feature = "lexers-parsers"))]
    ("objective-c++", &OBJECTIVE_C___DATA),
    #[cfg(feature = "lexers-javascript")]
    ("objective-j", &OBJECTIVE_J_DATA),
    #[cfg(feature = "lexers-ml")]
    ("ocaml", &OCAML_DATA),
    #[cfg(feature = "lexers-matlab")]
    ("octave", &OCTAVE_DATA),
    #[cfg(feature = "lexers-archetype")]
    ("odin", &ODIN_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("omg-idl", &OMG_IDL_DATA),
    #[cfg(feature = "lexers-ooc")]
    ("ooc", &OOC_DATA),
    #[cfg(feature = "lexers-ml")]
    ("opa", &OPA_DATA),
    #[cfg(feature = "lexers-business")]
    ("openedge", &OPENEDGE_DATA),
    #[cfg(feature = "lexers-openscad")]
    ("openscad", &OPENSCAD_DATA),
    #[cfg(feature = "lexers-markup")]
    ("org", &ORG_DATA),
    #[cfg(feature = "lexers-configs")]
    ("pacmanconf", &PACMANCONF_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("pan", &PAN_DATA),
    #[cfg(feature = "lexers-parasail")]
    ("parasail", &PARASAIL_DATA),
    #[cfg(feature = "lexers-pawn")]
    ("pawn", &PAWN_DATA),
    #[cfg(feature = "lexers-pddl")]
    ("pddl", &PDDL_DATA),
    #[cfg(feature = "lexers-grammar_notation")]
    ("peg", &PEG_DATA),
    #[cfg(any(feature = "lexers-parsers", feature = "lexers-templates", feature = "perl"))]
    ("perl", &PERL_DATA),
    #[cfg(feature = "lexers-perl")]
    ("perl6", &PERL6_DATA),
    #[cfg(feature = "lexers-phix")]
    ("phix", &PHIX_DATA),
    #[cfg(any(feature = "lexers-templates", feature = "php"))]
    ("php", &PHP_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("pig", &PIG_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("pike", &PIKE_DATA),
    #[cfg(feature = "lexers-configs")]
    ("pkgconfig", &PKGCONFIG_DATA),
    #[cfg(feature = "lexers-sql")]
    ("plpgsql", &PLPGSQL_DATA),
    #[cfg(feature = "lexers-pointless")]
    ("pointless", &POINTLESS_DATA),
    #[cfg(feature = "lexers-pony")]
    ("pony", &PONY_DATA),
    #[cfg(feature = "lexers-sql")]
    ("postgres-explain", &POSTGRES_EXPLAIN_DATA),
    #[cfg(feature = "lexers-sql")]
    ("postgresql", &POSTGRESQL_DATA),
    #[cfg(feature = "lexers-graphics")]
    ("postscript", &POSTSCRIPT_DATA),
    #[cfg(feature = "pot")]
    ("pot", &POT_DATA),
    #[cfg(feature = "lexers-graphics")]
    ("pov", &POV_DATA),
    #[cfg(feature = "powershell")]
    ("powershell", &POWERSHELL_DATA),
    #[cfg(feature = "lexers-praat")]
    ("praat", &PRAAT_DATA),
    #[cfg(feature = "lexers-procfile")]
    ("procfile", &PROCFILE_DATA),
    #[cfg(feature = "lexers-prolog")]
    ("prolog", &PROLOG_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("promela", &PROMELA_DATA),
    #[cfg(feature = "lexers-promql")]
    ("promql", &PROMQL_DATA),
    #[cfg(feature = "lexers-configs")]
    ("properties", &PROPERTIES_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("protobuf", &PROTOBUF_DATA),
    #[cfg(feature = "lexers-prql")]
    ("prql", &PRQL_DATA),
    #[cfg(feature = "lexers-sql")]
    ("psql-regex", &PSQL_REGEX_DATA),
    #[cfg(feature = "lexers-ptx")]
    ("ptx", &PTX_DATA),
    #[cfg(feature = "lexers-html")]
    ("pug", &PUG_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("puppet", &PUPPET_DATA),
    #[cfg(feature = "lexers-purescript")]
    ("purescript", &PURESCRIPT_DATA),
    #[cfg(feature = "lexers-shell")]
    ("pwsh-session", &PWSH_SESSION_DATA),
    #[cfg(feature = "lexers-python")]
    ("py2tb", &PY2TB_DATA),
    #[cfg(feature = "pycon")]
    ("pycon-base", &PYCON_BASE_DATA),
    #[cfg(feature = "lexers-console")]
    ("pypylog", &PYPYLOG_DATA),
    #[cfg(any(feature = "lexers-python", feature = "pytb"))]
    ("pytb", &PYTB_DATA),
    #[cfg(any(feature = "lexers-csound", feature = "lexers-python", feature = "lexers-textedit", feature = "lexers-ul4", feature = "python"))]
    ("python", &PYTHON_DATA),
    #[cfg(feature = "lexers-python")]
    ("python2", &PYTHON2_DATA),
    #[cfg(feature = "lexers-q")]
    ("q", &Q_DATA),
    #[cfg(feature = "lexers-basic")]
    ("qbasic", &QBASIC_DATA),
    #[cfg(feature = "lexers-qlik")]
    ("qlik", &QLIK_DATA),
    #[cfg(feature = "lexers-webmisc")]
    ("qml", &QML_DATA),
    #[cfg(feature = "lexers-qvt")]
    ("qvto", &QVTO_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("racket", &RACKET_DATA),
    #[cfg(feature = "lexers-parsers")]
    ("ragel", &RAGEL_DATA),
    #[cfg(feature = "lexers-parsers")]
    ("ragel-em", &RAGEL_EM_DATA),
    #[cfg(feature = "lexers-ruby")]
    ("rbcon", &RBCON_DATA),
    #[cfg(feature = "lexers-r")]
    ("rd", &RD_DATA),
    #[cfg(feature = "lexers-ml")]
    ("reasonml", &REASONML_DATA),
    #[cfg(feature = "lexers-rebol")]
    ("rebol", &REBOL_DATA),
    #[cfg(feature = "lexers-rebol")]
    ("red", &RED_DATA),
    #[cfg(feature = "lexers-esoteric")]
    ("redcode", &REDCODE_DATA),
    #[cfg(feature = "lexers-configs")]
    ("registry", &REGISTRY_DATA),
    #[cfg(feature = "lexers-rego")]
    ("rego", &REGO_DATA),
    #[cfg(feature = "lexers-rell")]
    ("rell", &RELL_DATA),
    #[cfg(feature = "lexers-resource")]
    ("resourcebundle", &RESOURCEBUNDLE_DATA),
    #[cfg(feature = "restructuredtext")]
    ("restructuredtext", &RESTRUCTUREDTEXT_DATA),
    #[cfg(feature = "lexers-scripting")]
    ("rexx", &REXX_DATA),
    #[cfg(feature = "lexers-ride")]
    ("ride", &RIDE_DATA),
    #[cfg(feature = "lexers-rita")]
    ("rita", &RITA_DATA),
    #[cfg(feature = "lexers-rnc")]
    ("rng-compact", &RNG_COMPACT_DATA),
    #[cfg(feature = "lexers-roboconf")]
    ("roboconf-graph", &ROBOCONF_GRAPH_DATA),
    #[cfg(feature = "lexers-roboconf")]
    ("roboconf-instances", &ROBOCONF_INSTANCES_DATA),
    #[cfg(feature = "lexers-sql")]
    ("rql", &RQL_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("rsl", &RSL_DATA),
    #[cfg(feature = "ruby")]
    ("ruby", &RUBY_DATA),
    #[cfg(feature = "rust")]
    ("rust", &RUST_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("sarl", &SARL_DATA),
    #[cfg(feature = "lexers-sas")]
    ("sas", &SAS_DATA),
    #[cfg(feature = "lexers-css")]
    ("sass", &SASS_DATA),
    #[cfg(feature = "lexers-savi")]
    ("savi", &SAVI_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("scala", &SCALA_DATA),
    #[cfg(feature = "lexers-html")]
    ("scaml", &SCAML_DATA),
    #[cfg(feature = "lexers-scdoc")]
    ("scdoc", &SCDOC_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("scheme", &SCHEME_DATA),
    #[cfg(feature = "lexers-matlab")]
    ("scilab", &SCILAB_DATA),
    #[cfg(feature = "lexers-css")]
    ("scss", &SCSS_DATA),
    #[cfg(feature = "lexers-textedit")]
    ("sed", &SED_DATA),
    #[cfg(feature = "lexers-sgf")]
    ("sgf", &SGF_DATA),
    #[cfg(feature = "lexers-lisp")]
    ("shen", &SHEN_DATA),
    #[cfg(feature = "lexers-rdf")]
    ("shexc", &SHEXC_DATA),
    #[cfg(feature = "lexers-sieve")]
    ("sieve", &SIEVE_DATA),
    #[cfg(feature = "lexers-verification")]
    ("silver", &SILVER_DATA),
    #[cfg(feature = "lexers-configs")]
    ("singularity", &SINGULARITY_DATA),
    #[cfg(feature = "lexers-slash")]
    ("slash-language", &SLASH_LANGUAGE_DATA),
    #[cfg(feature = "lexers-webmisc")]
    ("slim", &SLIM_DATA),
    #[cfg(feature = "lexers-shell")]
    ("slurm", &SLURM_DATA),
    #[cfg(feature = "lexers-dalvik")]
    ("smali", &SMALI_DATA),
    #[cfg(feature = "lexers-smalltalk")]
    ("smalltalk", &SMALLTALK_DATA),
    #[cfg(feature = "lexers-templates")]
    ("smarty", &SMARTY_DATA),
    #[cfg(feature = "lexers-smithy")]
    ("smithy", &SMITHY_DATA),
    #[cfg(feature = "lexers-ml")]
    ("sml", &SML_DATA),
    #[cfg(feature = "lexers-minecraft")]
    ("snbt", &SNBT_DATA),
    #[cfg(feature = "lexers-snobol")]
    ("snobol", &SNOBOL_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("snowball", &SNOWBALL_DATA),
    #[cfg(feature = "lexers-solidity")]
    ("solidity", &SOLIDITY_DATA),
    #[cfg(feature = "lexers-sophia")]
    ("sophia", &SOPHIA_DATA),
    #[cfg(feature = "lexers-pawn")]
    ("sp", &SP_DATA),
    #[cfg(feature = "lexers-rdf")]
    ("sparql", &SPARQL_DATA),
    #[cfg(feature = "lexers-installers")]
    ("spec", &SPEC_DATA),
    #[cfg(feature = "lexers-spice")]
    ("spice", &SPICE_DATA),
    #[cfg(any(feature = "lexers-r", feature = "splus"))]
    ("splus", &SPLUS_DATA),
    #[cfg(feature = "sql")]
    ("sql", &SQL_DATA),
    #[cfg(feature = "lexers-sql")]
    ("sqlite3", &SQLITE3_DATA),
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
    #[cfg(feature = "lexers-c_like")]
    ("swig", &SWIG_DATA),
    #[cfg(feature = "lexers-configs")]
    ("systemd", &SYSTEMD_DATA),
    #[cfg(feature = "lexers-hdl")]
    ("systemverilog", &SYSTEMVERILOG_DATA),
    #[cfg(feature = "lexers-tablegen")]
    ("tablegen", &TABLEGEN_DATA),
    #[cfg(feature = "lexers-tact")]
    ("tact", &TACT_DATA),
    #[cfg(feature = "lexers-int_fiction")]
    ("tads3", &TADS3_DATA),
    #[cfg(feature = "lexers-tal")]
    ("tal", &TAL_DATA),
    #[cfg(feature = "lexers-testing")]
    ("tap", &TAP_DATA),
    #[cfg(feature = "lexers-asm")]
    ("tasm", &TASM_DATA),
    #[cfg(feature = "lexers-tcl")]
    ("tcl", &TCL_DATA),
    #[cfg(feature = "lexers-shell")]
    ("tcsh", &TCSH_DATA),
    #[cfg(feature = "lexers-shell")]
    ("tcshcon", &TCSHCON_DATA),
    #[cfg(feature = "lexers-templates")]
    ("tea-lang", &TEA_LANG_DATA),
    #[cfg(feature = "lexers-templates")]
    ("tea-root", &TEA_ROOT_DATA),
    #[cfg(feature = "lexers-teal")]
    ("teal", &TEAL_DATA),
    #[cfg(feature = "lexers-teraterm")]
    ("teratermmacro", &TERATERMMACRO_DATA),
    #[cfg(feature = "lexers-configs")]
    ("termcap", &TERMCAP_DATA),
    #[cfg(feature = "lexers-configs")]
    ("terminfo", &TERMINFO_DATA),
    #[cfg(any(feature = "lexers-configs", feature = "terraform"))]
    ("terraform", &TERRAFORM_DATA),
    #[cfg(feature = "tex")]
    ("tex", &TEX_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("thrift", &THRIFT_DATA),
    #[cfg(feature = "lexers-thingsdb")]
    ("ti", &TI_DATA),
    #[cfg(feature = "lexers-markup")]
    ("tid", &TID_DATA),
    #[cfg(feature = "lexers-tlb")]
    ("tlb", &TLB_DATA),
    #[cfg(feature = "lexers-tls")]
    ("tls", &TLS_DATA),
    #[cfg(feature = "lexers-tnt")]
    ("tnt", &TNT_DATA),
    #[cfg(feature = "lexers-textfmts")]
    ("todotxt", &TODOTXT_DATA),
    #[cfg(feature = "toml")]
    ("toml", &TOML_DATA),
    #[cfg(feature = "lexers-markup")]
    ("trac-wiki", &TRAC_WIKI_DATA),
    #[cfg(feature = "lexers-trafficscript")]
    ("trafficscript", &TRAFFICSCRIPT_DATA),
    #[cfg(feature = "lexers-parsers")]
    ("treetop-base", &TREETOP_BASE_DATA),
    #[cfg(feature = "lexers-sql")]
    ("tsql", &TSQL_DATA),
    #[cfg(feature = "lexers-jsx")]
    ("tsx", &TSX_DATA),
    #[cfg(feature = "lexers-rdf")]
    ("turtle", &TURTLE_DATA),
    #[cfg(feature = "lexers-templates")]
    ("twig", &TWIG_DATA),
    #[cfg(feature = "typescript")]
    ("typescript", &TYPESCRIPT_DATA),
    #[cfg(feature = "lexers-typoscript")]
    ("typoscript", &TYPOSCRIPT_DATA),
    #[cfg(feature = "lexers-typoscript")]
    ("typoscriptcssdata", &TYPOSCRIPTCSSDATA_DATA),
    #[cfg(feature = "lexers-typoscript")]
    ("typoscripthtmldata", &TYPOSCRIPTHTMLDATA_DATA),
    #[cfg(feature = "lexers-typst")]
    ("typst", &TYPST_DATA),
    #[cfg(feature = "lexers-unicon")]
    ("ucode", &UCODE_DATA),
    #[cfg(feature = "lexers-ul4")]
    ("ul4", &UL4_DATA),
    #[cfg(feature = "lexers-unicon")]
    ("unicon", &UNICON_DATA),
    #[cfg(feature = "lexers-configs")]
    ("unixconfig", &UNIXCONFIG_DATA),
    #[cfg(feature = "lexers-urbi")]
    ("urbiscript", &URBISCRIPT_DATA),
    #[cfg(feature = "lexers-html")]
    ("urlencoded", &URLENCODED_DATA),
    #[cfg(feature = "lexers-usd")]
    ("usd", &USD_DATA),
    #[cfg(feature = "lexers-c_like")]
    ("vala", &VALA_DATA),
    #[cfg(feature = "vb.net")]
    ("vb.net", &VB_NET_DATA),
    #[cfg(feature = "lexers-basic")]
    ("vbscript", &VBSCRIPT_DATA),
    #[cfg(feature = "lexers-varnish")]
    ("vcl", &VCL_DATA),
    #[cfg(feature = "lexers-varnish")]
    ("vclsnippets", &VCLSNIPPETS_DATA),
    #[cfg(feature = "lexers-console")]
    ("vctreestatus", &VCTREESTATUS_DATA),
    #[cfg(feature = "lexers-templates")]
    ("velocity", &VELOCITY_DATA),
    #[cfg(feature = "lexers-verifpal")]
    ("verifpal", &VERIFPAL_DATA),
    #[cfg(feature = "lexers-hdl")]
    ("verilog", &VERILOG_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("vgl", &VGL_DATA),
    #[cfg(feature = "lexers-hdl")]
    ("vhdl", &VHDL_DATA),
    #[cfg(feature = "lexers-textedit")]
    ("vim", &VIM_DATA),
    #[cfg(feature = "lexers-vip")]
    ("visualprolog", &VISUALPROLOG_DATA),
    #[cfg(feature = "lexers-vip")]
    ("visualprologgrammar", &VISUALPROLOGGRAMMAR_DATA),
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
    #[cfg(feature = "lexers-whiley")]
    ("whiley", &WHILEY_DATA),
    #[cfg(feature = "lexers-markup")]
    ("wikitext", &WIKITEXT_DATA),
    #[cfg(feature = "lexers-wowtoc")]
    ("wowtoc", &WOWTOC_DATA),
    #[cfg(feature = "lexers-wren")]
    ("wren", &WREN_DATA),
    #[cfg(feature = "lexers-x10")]
    ("x10", &X10_DATA),
    #[cfg(any(feature = "lexers-actionscript", feature = "lexers-html", feature = "xml"))]
    ("xml", &XML_DATA),
    #[cfg(feature = "lexers-xorg")]
    ("xorg.conf", &XORG_CONF_DATA),
    #[cfg(feature = "lexers-dotnet")]
    ("xpp", &XPP_DATA),
    #[cfg(feature = "lexers-webmisc")]
    ("xquery", &XQUERY_DATA),
    #[cfg(feature = "lexers-html")]
    ("xslt", &XSLT_DATA),
    #[cfg(feature = "lexers-jvm")]
    ("xtend", &XTEND_DATA),
    #[cfg(any(feature = "lexers-templates", feature = "yaml"))]
    ("yaml", &YAML_DATA),
    #[cfg(feature = "lexers-yang")]
    ("yang", &YANG_DATA),
    #[cfg(feature = "lexers-yara")]
    ("yara", &YARA_DATA),
    #[cfg(feature = "lexers-dsls")]
    ("zeek", &ZEEK_DATA),
    #[cfg(feature = "lexers-php")]
    ("zephir", &ZEPHIR_DATA),
    #[cfg(feature = "zig")]
    ("zig", &ZIG_DATA),
    #[cfg(feature = "lexers-dns")]
    ("zone", &ZONE_DATA),
];

/// The lexer of an alias (in lowercase).
pub(crate) fn by_alias(alias: &str) -> Option<&'static Info> {
    match alias {
        "text" => Some(&TEXT),
        "output" => Some(&OUTPUT),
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
        #[cfg(feature = "lexers-archetype")]
        "adl" => Some(&ADL),
        #[cfg(feature = "lexers-haskell")]
        "agda" => Some(&AGDA),
        #[cfg(feature = "lexers-esoteric")]
        "aheui" => Some(&AHEUI),
        #[cfg(feature = "lexers-dsls")]
        "alloy" => Some(&ALLOY),
        #[cfg(feature = "lexers-ambient")]
        "ambienttalk" | "ambienttalk/2" | "at" => Some(&AMBIENTTALK),
        #[cfg(feature = "lexers-amdgpu")]
        "amdgpu" => Some(&AMDGPU),
        #[cfg(feature = "lexers-ampl")]
        "ampl" => Some(&AMPL),
        #[cfg(feature = "lexers-soong")]
        "androidbp" | "bp" | "soong" => Some(&ANDROIDBP),
        #[cfg(feature = "lexers-apdlexer")]
        "ansys" | "apdl" => Some(&ANSYS),
        #[cfg(feature = "lexers-parsers")]
        "antlr" => Some(&ANTLR),
        #[cfg(feature = "lexers-parsers")]
        "antlr-actionscript" | "antlr-as" => Some(&ANTLR_ACTIONSCRIPT),
        #[cfg(feature = "lexers-parsers")]
        "antlr-cpp" => Some(&ANTLR_CPP),
        #[cfg(feature = "lexers-parsers")]
        "antlr-csharp" | "antlr-c#" => Some(&ANTLR_CSHARP),
        #[cfg(feature = "lexers-parsers")]
        "antlr-java" => Some(&ANTLR_JAVA),
        #[cfg(feature = "lexers-parsers")]
        "antlr-objc" => Some(&ANTLR_OBJC),
        #[cfg(feature = "lexers-parsers")]
        "antlr-perl" => Some(&ANTLR_PERL),
        #[cfg(feature = "lexers-parsers")]
        "antlr-python" => Some(&ANTLR_PYTHON),
        #[cfg(feature = "lexers-parsers")]
        "antlr-ruby" | "antlr-rb" => Some(&ANTLR_RUBY),
        #[cfg(feature = "lexers-configs")]
        "apacheconf" | "aconf" | "apache" => Some(&APACHECONF),
        #[cfg(feature = "lexers-apl")]
        "apl" => Some(&APL),
        #[cfg(feature = "lexers-scripting")]
        "applescript" => Some(&APPLESCRIPT),
        #[cfg(feature = "lexers-c_like")]
        "arduino" => Some(&ARDUINO),
        #[cfg(feature = "lexers-arrow")]
        "arrow" => Some(&ARROW),
        #[cfg(feature = "lexers-arturo")]
        "arturo" | "art" => Some(&ARTURO),
        #[cfg(feature = "lexers-asc")]
        "asc" | "pem" => Some(&ASC),
        #[cfg(feature = "lexers-asn1")]
        "asn1" => Some(&ASN1),
        #[cfg(feature = "lexers-jvm")]
        "aspectj" => Some(&ASPECTJ),
        #[cfg(feature = "lexers-dotnet")]
        "aspx-cs" => Some(&ASPX_CS),
        #[cfg(feature = "lexers-dotnet")]
        "aspx-vb" => Some(&ASPX_VB),
        #[cfg(feature = "lexers-graphics")]
        "asymptote" | "asy" => Some(&ASYMPTOTE),
        #[cfg(feature = "lexers-configs")]
        "augeas" => Some(&AUGEAS),
        #[cfg(feature = "lexers-automation")]
        "autohotkey" | "ahk" => Some(&AUTOHOTKEY),
        #[cfg(feature = "lexers-automation")]
        "autoit" => Some(&AUTOIT),
        #[cfg(feature = "lexers-textedit")]
        "awk" | "gawk" | "mawk" | "nawk" => Some(&AWK),
        #[cfg(feature = "lexers-bare")]
        "bare" => Some(&BARE),
        #[cfg(feature = "basemake")]
        "basemake" => Some(&BASEMAKE),
        #[cfg(feature = "bash")]
        "bash" | "sh" | "ksh" | "zsh" | "shell" | "openrc" => Some(&BASH),
        #[cfg(feature = "lexers-shell")]
        "batch" | "bat" | "dosbatch" | "winbatch" => Some(&BATCH),
        #[cfg(feature = "lexers-basic")]
        "bbcbasic" => Some(&BBCBASIC),
        #[cfg(feature = "lexers-markup")]
        "bbcode" => Some(&BBCODE),
        #[cfg(feature = "lexers-algebra")]
        "bc" => Some(&BC),
        #[cfg(feature = "lexers-bdd")]
        "bdd" => Some(&BDD),
        #[cfg(feature = "lexers-esoteric")]
        "befunge" => Some(&BEFUNGE),
        #[cfg(feature = "lexers-berry")]
        "berry" | "be" => Some(&BERRY),
        #[cfg(feature = "bibtex")]
        "bibtex" | "bib" => Some(&BIBTEX),
        #[cfg(feature = "lexers-bitbake")]
        "bitbake" => Some(&BITBAKE),
        #[cfg(feature = "lexers-basic")]
        "blitzbasic" | "b3d" | "bplus" => Some(&BLITZBASIC),
        #[cfg(feature = "lexers-basic")]
        "blitzmax" | "bmax" => Some(&BLITZMAX),
        #[cfg(feature = "lexers-blueprint")]
        "blueprint" => Some(&BLUEPRINT),
        #[cfg(feature = "lexers-grammar_notation")]
        "bnf" => Some(&BNF),
        #[cfg(feature = "lexers-boa")]
        "boa" => Some(&BOA),
        #[cfg(feature = "lexers-dotnet")]
        "boo" => Some(&BOO),
        #[cfg(feature = "lexers-verification")]
        "boogie" => Some(&BOOGIE),
        #[cfg(feature = "lexers-bqn")]
        "bqn" => Some(&BQN),
        #[cfg(feature = "lexers-esoteric")]
        "brainfuck" | "bf" => Some(&BRAINFUCK),
        #[cfg(feature = "lexers-bibtex")]
        "bst" | "bst-pybtex" => Some(&BST),
        #[cfg(feature = "lexers-modeling")]
        "bugs" | "winbugs" | "openbugs" => Some(&BUGS),
        #[cfg(feature = "c")]
        "c" => Some(&C),
        #[cfg(feature = "lexers-asm")]
        "c-objdump" => Some(&C_OBJDUMP),
        #[cfg(feature = "lexers-asm")]
        "ca65" => Some(&CA65),
        #[cfg(feature = "lexers-configs")]
        "caddyfile" | "caddy" => Some(&CADDYFILE),
        #[cfg(feature = "lexers-archetype")]
        "cadl" => Some(&CADL),
        #[cfg(feature = "lexers-esoteric")]
        "camkes" | "idl4" => Some(&CAMKES),
        #[cfg(feature = "lexers-esoteric")]
        "capdl" => Some(&CAPDL),
        #[cfg(feature = "lexers-capnproto")]
        "capnp" => Some(&CAPNP),
        #[cfg(feature = "lexers-carbon")]
        "carbon" => Some(&CARBON),
        #[cfg(feature = "lexers-basic")]
        "cbmbas" => Some(&CBMBAS),
        #[cfg(feature = "lexers-cddl")]
        "cddl" => Some(&CDDL),
        #[cfg(feature = "lexers-cel")]
        "cel" => Some(&CEL),
        #[cfg(feature = "lexers-jvm")]
        "ceylon" => Some(&CEYLON),
        #[cfg(feature = "lexers-templates")]
        "cfc" => Some(&CFC),
        #[cfg(feature = "lexers-configs")]
        "cfengine3" | "cf3" => Some(&CFENGINE3),
        #[cfg(feature = "lexers-templates")]
        "cfm" => Some(&CFM),
        #[cfg(feature = "lexers-templates")]
        "cfs" => Some(&CFS),
        #[cfg(feature = "lexers-scripting")]
        "chaiscript" | "chai" => Some(&CHAISCRIPT),
        #[cfg(feature = "lexers-chapel")]
        "chapel" | "chpl" => Some(&CHAPEL),
        #[cfg(feature = "lexers-c_like")]
        "charmci" => Some(&CHARMCI),
        #[cfg(feature = "lexers-templates")]
        "cheetah" | "spitfire" => Some(&CHEETAH),
        #[cfg(feature = "lexers-webmisc")]
        "cirru" => Some(&CIRRU),
        #[cfg(feature = "lexers-c_like")]
        "clay" => Some(&CLAY),
        #[cfg(feature = "lexers-clean")]
        "clean" => Some(&CLEAN),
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
        #[cfg(feature = "lexers-comal")]
        "comal" | "comal80" => Some(&COMAL),
        #[cfg(feature = "lexers-lisp")]
        "common-lisp" | "cl" | "lisp" => Some(&COMMON_LISP),
        #[cfg(feature = "lexers-oberon")]
        "componentpascal" | "cp" => Some(&COMPONENTPASCAL),
        #[cfg(feature = "console")]
        "console" | "shell-session" => Some(&CONSOLE),
        #[cfg(feature = "lexers-theorem")]
        "coq" | "rocq" | "rocq-prover" => Some(&COQ),
        #[cfg(feature = "lexers-cplint")]
        "cplint" => Some(&CPLINT),
        #[cfg(feature = "cpp")]
        "cpp" | "c++" => Some(&CPP),
        #[cfg(feature = "lexers-asm")]
        "cpp-objdump" | "c++-objdumb" | "cxx-objdump" => Some(&CPP_OBJDUMP),
        #[cfg(feature = "lexers-lisp")]
        "cpsa" => Some(&CPSA),
        #[cfg(feature = "lexers-crystal")]
        "cr" | "crystal" => Some(&CR),
        #[cfg(feature = "lexers-dsls")]
        "crmsh" | "pcmk" => Some(&CRMSH),
        #[cfg(feature = "lexers-d")]
        "croc" => Some(&CROC),
        #[cfg(feature = "lexers-haskell")]
        "cryptol" | "cry" => Some(&CRYPTOL),
        #[cfg(feature = "csharp")]
        "csharp" | "c#" | "cs" => Some(&CSHARP),
        #[cfg(feature = "lexers-csound")]
        "csound" | "csound-orc" => Some(&CSOUND),
        #[cfg(feature = "lexers-csound")]
        "csound-document" | "csound-csd" => Some(&CSOUND_DOCUMENT),
        #[cfg(feature = "lexers-csound")]
        "csound-score" | "csound-sco" => Some(&CSOUND_SCORE),
        #[cfg(feature = "css")]
        "css" => Some(&CSS),
        #[cfg(feature = "css+django")]
        "css+django" | "css+jinja" => Some(&CSS_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "css+genshitext" | "css+genshi" => Some(&CSS_GENSHITEXT),
        #[cfg(feature = "lexers-templates")]
        "css+lasso" => Some(&CSS_LASSO),
        #[cfg(feature = "lexers-templates")]
        "css+mako" => Some(&CSS_MAKO),
        #[cfg(feature = "lexers-markup")]
        "css+mozpreproc" => Some(&CSS_MOZPREPROC),
        #[cfg(feature = "lexers-templates")]
        "css+myghty" => Some(&CSS_MYGHTY),
        #[cfg(feature = "lexers-templates")]
        "css+php" => Some(&CSS_PHP),
        #[cfg(feature = "lexers-templates")]
        "css+ruby" | "css+erb" => Some(&CSS_RUBY),
        #[cfg(feature = "lexers-templates")]
        "css+smarty" => Some(&CSS_SMARTY),
        #[cfg(feature = "lexers-ul4")]
        "css+ul4" => Some(&CSS_UL4),
        #[cfg(feature = "lexers-c_like")]
        "cuda" | "cu" => Some(&CUDA),
        #[cfg(feature = "lexers-graph")]
        "cypher" => Some(&CYPHER),
        #[cfg(feature = "lexers-python")]
        "cython" | "pyx" | "pyrex" => Some(&CYTHON),
        #[cfg(feature = "lexers-d")]
        "d" => Some(&D),
        #[cfg(feature = "lexers-asm")]
        "d-objdump" => Some(&D_OBJDUMP),
        #[cfg(feature = "dart")]
        "dart" => Some(&DART),
        #[cfg(feature = "lexers-asm")]
        "dasm16" => Some(&DASM16),
        #[cfg(feature = "lexers-dax")]
        "dax" => Some(&DAX),
        #[cfg(feature = "lexers-installers")]
        "debcontrol" | "control" => Some(&DEBCONTROL),
        #[cfg(feature = "lexers-installers")]
        "debian.sources" => Some(&DEBIAN_SOURCES),
        #[cfg(feature = "lexers-installers")]
        "debsources" | "sourceslist" | "sources.list" => Some(&DEBSOURCES),
        #[cfg(feature = "lexers-pascal")]
        "delphi" | "pas" | "pascal" | "objectpascal" => Some(&DELPHI),
        #[cfg(feature = "lexers-configs")]
        "desktop" => Some(&DESKTOP),
        #[cfg(feature = "lexers-devicetree")]
        "devicetree" | "dts" => Some(&DEVICETREE),
        #[cfg(feature = "lexers-python")]
        "dg" => Some(&DG),
        #[cfg(feature = "diff")]
        "diff" | "udiff" => Some(&DIFF),
        #[cfg(feature = "django")]
        "django" | "jinja" => Some(&DJANGO),
        #[cfg(feature = "docker")]
        "docker" | "dockerfile" => Some(&DOCKER),
        #[cfg(feature = "lexers-shell")]
        "doscon" => Some(&DOSCON),
        #[cfg(feature = "lexers-diff")]
        "dpatch" => Some(&DPATCH),
        #[cfg(feature = "lexers-html")]
        "dtd" => Some(&DTD),
        #[cfg(feature = "lexers-webmisc")]
        "duel" | "jbst" | "jsonml+bst" => Some(&DUEL),
        #[cfg(feature = "lexers-dylan")]
        "dylan" => Some(&DYLAN),
        #[cfg(feature = "lexers-dylan")]
        "dylan-console" | "dylan-repl" => Some(&DYLAN_CONSOLE),
        #[cfg(feature = "lexers-dylan")]
        "dylan-lid" | "lid" => Some(&DYLAN_LID),
        #[cfg(feature = "lexers-javascript")]
        "earl-grey" | "earlgrey" | "eg" => Some(&EARL_GREY),
        #[cfg(feature = "lexers-scripting")]
        "easytrieve" => Some(&EASYTRIEVE),
        #[cfg(feature = "lexers-parsers")]
        "ebnf" => Some(&EBNF),
        #[cfg(feature = "lexers-c_like")]
        "ec" => Some(&EC),
        #[cfg(feature = "lexers-ecl")]
        "ecl" => Some(&ECL),
        #[cfg(feature = "lexers-eiffel")]
        "eiffel" => Some(&EIFFEL),
        #[cfg(feature = "lexers-erlang")]
        "elixir" | "ex" | "exs" => Some(&ELIXIR),
        #[cfg(feature = "lexers-elm")]
        "elm" => Some(&ELM),
        #[cfg(feature = "lexers-elpi")]
        "elpi" => Some(&ELPI),
        #[cfg(feature = "lexers-lisp")]
        "emacs-lisp" | "elisp" | "emacs" => Some(&EMACS_LISP),
        #[cfg(feature = "lexers-email")]
        "email" | "eml" => Some(&EMAIL),
        #[cfg(feature = "lexers-templates")]
        "erb" => Some(&ERB),
        #[cfg(feature = "lexers-erlang")]
        "erl" => Some(&ERL),
        #[cfg(feature = "lexers-erlang")]
        "erlang" => Some(&ERLANG),
        #[cfg(feature = "lexers-templates")]
        "evoque" => Some(&EVOQUE),
        #[cfg(feature = "lexers-shell")]
        "execline" => Some(&EXECLINE),
        #[cfg(feature = "lexers-lisp")]
        "extempore" => Some(&EXTEMPORE),
        #[cfg(feature = "lexers-ezhil")]
        "ezhil" => Some(&EZHIL),
        #[cfg(feature = "lexers-factor")]
        "factor" => Some(&FACTOR),
        #[cfg(feature = "lexers-fantom")]
        "fan" => Some(&FAN),
        #[cfg(feature = "lexers-ruby")]
        "fancy" | "fy" => Some(&FANCY),
        #[cfg(feature = "lexers-felix")]
        "felix" | "flx" => Some(&FELIX),
        #[cfg(feature = "lexers-lisp")]
        "fennel" | "fnl" => Some(&FENNEL),
        #[cfg(feature = "lexers-fift")]
        "fift" | "fif" => Some(&FIFT),
        #[cfg(feature = "lexers-shell")]
        "fish" | "fishshell" => Some(&FISH),
        #[cfg(feature = "lexers-dsls")]
        "flatline" => Some(&FLATLINE),
        #[cfg(feature = "lexers-floscript")]
        "floscript" | "flo" => Some(&FLOSCRIPT),
        #[cfg(feature = "lexers-forth")]
        "forth" => Some(&FORTH),
        #[cfg(feature = "lexers-fortran")]
        "fortran" | "f90" => Some(&FORTRAN),
        #[cfg(feature = "lexers-fortran")]
        "fortranfixed" => Some(&FORTRANFIXED),
        #[cfg(feature = "lexers-foxpro")]
        "foxpro" | "vfp" | "clipper" | "xbase" => Some(&FOXPRO),
        #[cfg(feature = "lexers-freefem")]
        "freefem" => Some(&FREEFEM),
        #[cfg(feature = "lexers-dotnet")]
        "fsharp" | "f#" => Some(&FSHARP),
        #[cfg(feature = "lexers-ml")]
        "fstar" => Some(&FSTAR),
        #[cfg(feature = "lexers-func")]
        "func" | "fc" => Some(&FUNC),
        #[cfg(feature = "lexers-futhark")]
        "futhark" => Some(&FUTHARK),
        #[cfg(feature = "lexers-algebra")]
        "gap" => Some(&GAP),
        #[cfg(feature = "lexers-algebra")]
        "gap-console" | "gap-repl" => Some(&GAP_CONSOLE),
        #[cfg(feature = "lexers-asm")]
        "gas" | "asm" => Some(&GAS),
        #[cfg(feature = "lexers-gcodelexer")]
        "gcode" => Some(&GCODE),
        #[cfg(feature = "gdscript")]
        "gdscript" | "gd" => Some(&GDSCRIPT),
        #[cfg(feature = "lexers-templates")]
        "genshi" | "kid" | "xml+genshi" | "xml+kid" => Some(&GENSHI),
        #[cfg(feature = "lexers-templates")]
        "genshitext" => Some(&GENSHITEXT),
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
        #[cfg(feature = "lexers-jvm")]
        "golo" => Some(&GOLO),
        #[cfg(feature = "lexers-business")]
        "gooddata-cl" => Some(&GOODDATA_CL),
        #[cfg(feature = "lexers-sql")]
        "googlesql" | "zetasql" => Some(&GOOGLESQL),
        #[cfg(feature = "lexers-jvm")]
        "gosu" => Some(&GOSU),
        #[cfg(feature = "lexers-graphql")]
        "graphql" => Some(&GRAPHQL),
        #[cfg(feature = "lexers-graphviz")]
        "graphviz" | "dot" => Some(&GRAPHVIZ),
        #[cfg(feature = "lexers-markup")]
        "groff" | "nroff" | "man" => Some(&GROFF),
        #[cfg(feature = "groovy")]
        "groovy" => Some(&GROOVY),
        #[cfg(feature = "lexers-gsql")]
        "gsql" => Some(&GSQL),
        #[cfg(feature = "lexers-jvm")]
        "gst" => Some(&GST),
        #[cfg(feature = "lexers-html")]
        "haml" => Some(&HAML),
        #[cfg(feature = "handlebars")]
        "handlebars" => Some(&HANDLEBARS),
        #[cfg(feature = "lexers-hare")]
        "hare" => Some(&HARE),
        #[cfg(feature = "lexers-haskell")]
        "haskell" | "hs" => Some(&HASKELL),
        #[cfg(feature = "lexers-haxe")]
        "haxe" | "hxsl" | "hx" => Some(&HAXE),
        #[cfg(feature = "lexers-haxe")]
        "haxeml" | "hxml" => Some(&HAXEML),
        #[cfg(feature = "lexers-hexdump")]
        "hexdump" => Some(&HEXDUMP),
        #[cfg(feature = "lexers-graphics")]
        "hlsl" => Some(&HLSL),
        #[cfg(feature = "lexers-asm")]
        "hsail" | "hsa" => Some(&HSAIL),
        #[cfg(feature = "lexers-haskell")]
        "hspec" => Some(&HSPEC),
        #[cfg(feature = "html")]
        "html" => Some(&HTML),
        #[cfg(feature = "lexers-templates")]
        "html+cheetah" | "html+spitfire" | "htmlcheetah" => Some(&HTML_CHEETAH),
        #[cfg(feature = "html+django")]
        "html+django" | "html+jinja" | "htmldjango" => Some(&HTML_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "html+evoque" => Some(&HTML_EVOQUE),
        #[cfg(feature = "lexers-templates")]
        "html+genshi" | "html+kid" => Some(&HTML_GENSHI),
        #[cfg(feature = "html+handlebars")]
        "html+handlebars" => Some(&HTML_HANDLEBARS),
        #[cfg(feature = "lexers-templates")]
        "html+lasso" => Some(&HTML_LASSO),
        #[cfg(feature = "lexers-templates")]
        "html+mako" => Some(&HTML_MAKO),
        #[cfg(feature = "lexers-templates")]
        "html+myghty" => Some(&HTML_MYGHTY),
        #[cfg(feature = "lexers-templates")]
        "html+ng2" => Some(&HTML_NG2),
        #[cfg(feature = "lexers-templates")]
        "html+php" => Some(&HTML_PHP),
        #[cfg(feature = "lexers-templates")]
        "html+smarty" => Some(&HTML_SMARTY),
        #[cfg(feature = "lexers-templates")]
        "html+twig" => Some(&HTML_TWIG),
        #[cfg(feature = "lexers-ul4")]
        "html+ul4" => Some(&HTML_UL4),
        #[cfg(feature = "lexers-templates")]
        "html+velocity" => Some(&HTML_VELOCITY),
        #[cfg(feature = "http")]
        "http" => Some(&HTTP),
        #[cfg(feature = "lexers-scripting")]
        "hybris" => Some(&HYBRIS),
        #[cfg(feature = "lexers-lisp")]
        "hylang" | "hy" => Some(&HYLANG),
        #[cfg(feature = "lexers-int_fiction")]
        "i6t" => Some(&I6T),
        #[cfg(feature = "lexers-unicon")]
        "icon" => Some(&ICON),
        #[cfg(feature = "lexers-idl")]
        "idl" => Some(&IDL),
        #[cfg(feature = "lexers-haskell")]
        "idris" | "idr" => Some(&IDRIS),
        #[cfg(feature = "lexers-erlang")]
        "iex" => Some(&IEX),
        #[cfg(feature = "lexers-igor")]
        "igor" | "igorpro" => Some(&IGOR),
        #[cfg(feature = "lexers-int_fiction")]
        "inform6" | "i6" => Some(&INFORM6),
        #[cfg(feature = "lexers-int_fiction")]
        "inform7" | "i7" => Some(&INFORM7),
        #[cfg(feature = "ini")]
        "ini" | "cfg" | "dosini" => Some(&INI),
        #[cfg(feature = "lexers-iolang")]
        "io" => Some(&IO),
        #[cfg(feature = "lexers-jvm")]
        "ioke" | "ik" => Some(&IOKE),
        #[cfg(feature = "lexers-textfmts")]
        "irc" => Some(&IRC),
        #[cfg(feature = "lexers-theorem")]
        "isabelle" => Some(&ISABELLE),
        #[cfg(feature = "lexers-j")]
        "j" => Some(&J),
        #[cfg(feature = "lexers-modeling")]
        "jags" => Some(&JAGS),
        #[cfg(feature = "lexers-lisp")]
        "janet" => Some(&JANET),
        #[cfg(feature = "lexers-jvm")]
        "jasmin" | "jasminxt" => Some(&JASMIN),
        #[cfg(feature = "java")]
        "java" => Some(&JAVA),
        #[cfg(feature = "javascript")]
        "javascript" | "js" => Some(&JAVASCRIPT),
        #[cfg(feature = "lexers-templates")]
        "javascript+cheetah" | "js+cheetah" | "javascript+spitfire" | "js+spitfire" => Some(&JAVASCRIPT_CHEETAH),
        #[cfg(feature = "javascript+django")]
        "javascript+django" | "js+django" | "javascript+jinja" | "js+jinja" => Some(&JAVASCRIPT_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "javascript+lasso" | "js+lasso" => Some(&JAVASCRIPT_LASSO),
        #[cfg(feature = "lexers-templates")]
        "javascript+mako" | "js+mako" => Some(&JAVASCRIPT_MAKO),
        #[cfg(feature = "lexers-markup")]
        "javascript+mozpreproc" => Some(&JAVASCRIPT_MOZPREPROC),
        #[cfg(feature = "lexers-templates")]
        "javascript+myghty" | "js+myghty" => Some(&JAVASCRIPT_MYGHTY),
        #[cfg(feature = "lexers-templates")]
        "javascript+php" | "js+php" => Some(&JAVASCRIPT_PHP),
        #[cfg(feature = "lexers-templates")]
        "javascript+ruby" | "js+ruby" | "javascript+erb" | "js+erb" => Some(&JAVASCRIPT_RUBY),
        #[cfg(feature = "lexers-templates")]
        "javascript+smarty" | "js+smarty" => Some(&JAVASCRIPT_SMARTY),
        #[cfg(feature = "lexers-scripting")]
        "jcl" => Some(&JCL),
        #[cfg(feature = "lexers-julia")]
        "jlcon" | "julia-repl" => Some(&JLCON),
        #[cfg(feature = "lexers-jmespath")]
        "jmespath" | "jp" => Some(&JMESPATH),
        #[cfg(feature = "lexers-templates")]
        "js+genshitext" | "js+genshi" | "javascript+genshitext" | "javascript+genshi" => Some(&JS_GENSHITEXT),
        #[cfg(feature = "lexers-ul4")]
        "js+ul4" => Some(&JS_UL4),
        #[cfg(feature = "lexers-grammar_notation")]
        "jsgf" => Some(&JSGF),
        #[cfg(feature = "lexers-jslt")]
        "jslt" => Some(&JSLT),
        #[cfg(feature = "json")]
        "json" | "json-object" => Some(&JSON),
        #[cfg(feature = "lexers-json5")]
        "json5" => Some(&JSON5),
        #[cfg(feature = "lexers-data")]
        "jsonld" | "json-ld" => Some(&JSONLD),
        #[cfg(feature = "lexers-jsonnet")]
        "jsonnet" => Some(&JSONNET),
        #[cfg(feature = "lexers-templates")]
        "jsp" => Some(&JSP),
        #[cfg(feature = "jsx")]
        "jsx" | "react" => Some(&JSX),
        #[cfg(feature = "lexers-julia")]
        "julia" | "jl" => Some(&JULIA),
        #[cfg(feature = "lexers-javascript")]
        "juttle" => Some(&JUTTLE),
        #[cfg(feature = "lexers-q")]
        "k" => Some(&K),
        #[cfg(feature = "lexers-javascript")]
        "kal" => Some(&KAL),
        #[cfg(feature = "lexers-configs")]
        "kconfig" | "menuconfig" | "linux-config" | "kernel-config" => Some(&KCONFIG),
        #[cfg(feature = "lexers-textfmts")]
        "kmsg" | "dmesg" => Some(&KMSG),
        #[cfg(feature = "lexers-haskell")]
        "koka" => Some(&KOKA),
        #[cfg(feature = "kotlin")]
        "kotlin" => Some(&KOTLIN),
        #[cfg(feature = "lexers-kusto")]
        "kql" | "kusto" => Some(&KQL),
        #[cfg(feature = "lexers-kuin")]
        "kuin" => Some(&KUIN),
        #[cfg(feature = "lexers-javascript")]
        "lasso" | "lassoscript" => Some(&LASSO),
        #[cfg(feature = "lexers-ldap")]
        "ldapconf" | "ldaprc" => Some(&LDAPCONF),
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
        #[cfg(feature = "lexers-lilypond")]
        "lilypond" => Some(&LILYPOND),
        #[cfg(feature = "lexers-inferno")]
        "limbo" => Some(&LIMBO),
        #[cfg(feature = "lexers-templates")]
        "liquid" => Some(&LIQUID),
        #[cfg(feature = "lexers-haskell")]
        "literate-agda" | "lagda" => Some(&LITERATE_AGDA),
        #[cfg(feature = "lexers-haskell")]
        "literate-cryptol" | "lcryptol" | "lcry" => Some(&LITERATE_CRYPTOL),
        #[cfg(feature = "lexers-haskell")]
        "literate-haskell" | "lhaskell" | "lhs" => Some(&LITERATE_HASKELL),
        #[cfg(feature = "lexers-haskell")]
        "literate-idris" | "lidris" | "lidr" => Some(&LITERATE_IDRIS),
        #[cfg(feature = "lexers-javascript")]
        "livescript" | "live-script" => Some(&LIVESCRIPT),
        #[cfg(feature = "lexers-asm")]
        "llvm" => Some(&LLVM),
        #[cfg(feature = "lexers-asm")]
        "llvm-mir" => Some(&LLVM_MIR),
        #[cfg(feature = "lexers-asm")]
        "llvm-mir-body" => Some(&LLVM_MIR_BODY),
        #[cfg(feature = "lexers-objective")]
        "logos" => Some(&LOGOS),
        #[cfg(feature = "lexers-prolog")]
        "logtalk" => Some(&LOGTALK),
        #[cfg(feature = "lexers-scripting")]
        "lsl" => Some(&LSL),
        #[cfg(feature = "lua")]
        "lua" => Some(&LUA),
        #[cfg(feature = "lexers-scripting")]
        "luau" => Some(&LUAU),
        #[cfg(feature = "lexers-macaulay2")]
        "macaulay2" => Some(&MACAULAY2),
        #[cfg(feature = "make")]
        "make" | "makefile" | "mf" | "bsdmake" => Some(&MAKE),
        #[cfg(feature = "lexers-templates")]
        "mako" => Some(&MAKO),
        #[cfg(feature = "lexers-maple")]
        "maple" => Some(&MAPLE),
        #[cfg(feature = "lexers-business")]
        "maql" => Some(&MAQL),
        #[cfg(feature = "markdown")]
        "markdown" | "md" => Some(&MARKDOWN),
        #[cfg(feature = "lexers-javascript")]
        "mask" => Some(&MASK),
        #[cfg(feature = "lexers-templates")]
        "mason" => Some(&MASON),
        #[cfg(feature = "lexers-algebra")]
        "mathematica" | "mma" | "nb" | "wl" | "wolfram" => Some(&MATHEMATICA),
        #[cfg(feature = "matlab")]
        "matlab" => Some(&MATLAB),
        #[cfg(feature = "lexers-matlab")]
        "matlabsession" => Some(&MATLABSESSION),
        #[cfg(feature = "lexers-maxima")]
        "maxima" | "macsyma" => Some(&MAXIMA),
        #[cfg(feature = "lexers-minecraft")]
        "mcfunction" | "mcf" => Some(&MCFUNCTION),
        #[cfg(feature = "lexers-minecraft")]
        "mcschema" => Some(&MCSCHEMA),
        #[cfg(feature = "lexers-meson")]
        "meson" | "meson.build" => Some(&MESON),
        #[cfg(feature = "lexers-mime")]
        "mime" => Some(&MIME),
        #[cfg(feature = "lexers-d")]
        "minid" => Some(&MINID),
        #[cfg(feature = "lexers-scripting")]
        "miniscript" | "ms" => Some(&MINISCRIPT),
        #[cfg(feature = "lexers-mips")]
        "mips" => Some(&MIPS),
        #[cfg(feature = "lexers-modeling")]
        "modelica" => Some(&MODELICA),
        #[cfg(feature = "lexers-modula2")]
        "modula2" | "m2" => Some(&MODULA2),
        #[cfg(feature = "lexers-mojo")]
        "mojo" | "🔥" => Some(&MOJO),
        #[cfg(feature = "lexers-basic")]
        "monkey" => Some(&MONKEY),
        #[cfg(feature = "lexers-monte")]
        "monte" => Some(&MONTE),
        #[cfg(feature = "lexers-scripting")]
        "moocode" | "moo" => Some(&MOOCODE),
        #[cfg(feature = "lexers-scripting")]
        "moonscript" | "moon" => Some(&MOONSCRIPT),
        #[cfg(feature = "lexers-mosel")]
        "mosel" => Some(&MOSEL),
        #[cfg(feature = "lexers-markup")]
        "mozhashpreproc" => Some(&MOZHASHPREPROC),
        #[cfg(feature = "lexers-markup")]
        "mozpercentpreproc" => Some(&MOZPERCENTPREPROC),
        #[cfg(feature = "lexers-c_like")]
        "mql" | "mq4" | "mq5" | "mql4" | "mql5" => Some(&MQL),
        #[cfg(feature = "lexers-dsls")]
        "mscgen" | "msc" => Some(&MSCGEN),
        #[cfg(feature = "lexers-algebra")]
        "mupad" => Some(&MUPAD),
        #[cfg(feature = "lexers-actionscript")]
        "mxml" => Some(&MXML),
        #[cfg(feature = "lexers-templates")]
        "myghty" => Some(&MYGHTY),
        #[cfg(feature = "lexers-sql")]
        "mysql" => Some(&MYSQL),
        #[cfg(feature = "lexers-asm")]
        "nasm" => Some(&NASM),
        #[cfg(feature = "lexers-ncl")]
        "ncl" => Some(&NCL),
        #[cfg(feature = "lexers-dotnet")]
        "nemerle" => Some(&NEMERLE),
        #[cfg(feature = "lexers-c_like")]
        "nesc" => Some(&NESC),
        #[cfg(feature = "lexers-configs")]
        "nestedtext" | "nt" => Some(&NESTEDTEXT),
        #[cfg(feature = "lexers-lisp")]
        "newlisp" => Some(&NEWLISP),
        #[cfg(feature = "lexers-smalltalk")]
        "newspeak" => Some(&NEWSPEAK),
        #[cfg(feature = "lexers-templates")]
        "ng2" => Some(&NG2),
        #[cfg(feature = "lexers-configs")]
        "nginx" => Some(&NGINX),
        #[cfg(feature = "lexers-nimrod")]
        "nimrod" | "nim" => Some(&NIMROD),
        #[cfg(feature = "lexers-nit")]
        "nit" => Some(&NIT),
        #[cfg(feature = "nixos")]
        "nixos" | "nix" => Some(&NIXOS),
        #[cfg(feature = "lexers-javascript")]
        "nodejsrepl" => Some(&NODEJSREPL),
        #[cfg(feature = "lexers-textfmts")]
        "notmuch" => Some(&NOTMUCH),
        #[cfg(feature = "lexers-installers")]
        "nsis" | "nsi" | "nsh" => Some(&NSIS),
        #[cfg(feature = "lexers-numbair")]
        "numba_ir" | "numbair" => Some(&NUMBA_IR),
        #[cfg(feature = "lexers-python")]
        "numpy" => Some(&NUMPY),
        #[cfg(feature = "lexers-smv")]
        "nusmv" => Some(&NUSMV),
        #[cfg(feature = "lexers-asm")]
        "objdump" => Some(&OBJDUMP),
        #[cfg(feature = "lexers-asm")]
        "objdump-nasm" => Some(&OBJDUMP_NASM),
        #[cfg(feature = "lexers-objective")]
        "objective-c" | "objectivec" | "obj-c" | "objc" => Some(&OBJECTIVE_C),
        #[cfg(feature = "lexers-objective")]
        "objective-c++" | "objectivec++" | "obj-c++" | "objc++" => Some(&OBJECTIVE_C__),
        #[cfg(feature = "lexers-javascript")]
        "objective-j" | "objectivej" | "obj-j" | "objj" => Some(&OBJECTIVE_J),
        #[cfg(feature = "lexers-ml")]
        "ocaml" => Some(&OCAML),
        #[cfg(feature = "lexers-matlab")]
        "octave" => Some(&OCTAVE),
        #[cfg(feature = "lexers-archetype")]
        "odin" => Some(&ODIN),
        #[cfg(feature = "lexers-c_like")]
        "omg-idl" => Some(&OMG_IDL),
        #[cfg(feature = "lexers-ooc")]
        "ooc" => Some(&OOC),
        #[cfg(feature = "lexers-ml")]
        "opa" => Some(&OPA),
        #[cfg(feature = "lexers-business")]
        "openedge" | "abl" | "progress" => Some(&OPENEDGE),
        #[cfg(feature = "lexers-openscad")]
        "openscad" => Some(&OPENSCAD),
        #[cfg(feature = "lexers-markup")]
        "org" | "orgmode" | "org-mode" => Some(&ORG),
        #[cfg(feature = "lexers-configs")]
        "pacmanconf" => Some(&PACMANCONF),
        #[cfg(feature = "lexers-dsls")]
        "pan" => Some(&PAN),
        #[cfg(feature = "lexers-parasail")]
        "parasail" => Some(&PARASAIL),
        #[cfg(feature = "lexers-pawn")]
        "pawn" => Some(&PAWN),
        #[cfg(feature = "lexers-pddl")]
        "pddl" => Some(&PDDL),
        #[cfg(feature = "lexers-grammar_notation")]
        "peg" => Some(&PEG),
        #[cfg(feature = "perl")]
        "perl" | "pl" => Some(&PERL),
        #[cfg(feature = "lexers-perl")]
        "perl6" | "pl6" | "raku" => Some(&PERL6),
        #[cfg(feature = "lexers-phix")]
        "phix" => Some(&PHIX),
        #[cfg(feature = "php")]
        "php" | "php3" | "php4" | "php5" => Some(&PHP),
        #[cfg(feature = "lexers-jvm")]
        "pig" => Some(&PIG),
        #[cfg(feature = "lexers-c_like")]
        "pike" => Some(&PIKE),
        #[cfg(feature = "lexers-configs")]
        "pkgconfig" => Some(&PKGCONFIG),
        #[cfg(feature = "lexers-sql")]
        "plpgsql" => Some(&PLPGSQL),
        #[cfg(feature = "lexers-pointless")]
        "pointless" => Some(&POINTLESS),
        #[cfg(feature = "lexers-pony")]
        "pony" => Some(&PONY),
        #[cfg(feature = "lexers-pascal")]
        "portugol" => Some(&PORTUGOL),
        #[cfg(feature = "lexers-sql")]
        "postgres-explain" => Some(&POSTGRES_EXPLAIN),
        #[cfg(feature = "lexers-sql")]
        "postgresql" | "postgres" => Some(&POSTGRESQL),
        #[cfg(feature = "lexers-graphics")]
        "postscript" | "postscr" => Some(&POSTSCRIPT),
        #[cfg(feature = "pot")]
        "pot" | "po" => Some(&POT),
        #[cfg(feature = "lexers-graphics")]
        "pov" => Some(&POV),
        #[cfg(feature = "powershell")]
        "powershell" | "pwsh" | "posh" | "ps1" | "psm1" => Some(&POWERSHELL),
        #[cfg(feature = "lexers-praat")]
        "praat" => Some(&PRAAT),
        #[cfg(feature = "lexers-procfile")]
        "procfile" => Some(&PROCFILE),
        #[cfg(feature = "lexers-prolog")]
        "prolog" => Some(&PROLOG),
        #[cfg(feature = "lexers-c_like")]
        "promela" => Some(&PROMELA),
        #[cfg(feature = "lexers-promql")]
        "promql" => Some(&PROMQL),
        #[cfg(feature = "lexers-configs")]
        "properties" | "jproperties" => Some(&PROPERTIES),
        #[cfg(feature = "lexers-dsls")]
        "protobuf" | "proto" => Some(&PROTOBUF),
        #[cfg(feature = "lexers-prql")]
        "prql" => Some(&PRQL),
        #[cfg(feature = "lexers-sql")]
        "psql" | "postgresql-console" | "postgres-console" => Some(&PSQL),
        #[cfg(feature = "lexers-php")]
        "psysh" => Some(&PSYSH),
        #[cfg(feature = "lexers-ptx")]
        "ptx" => Some(&PTX),
        #[cfg(feature = "lexers-html")]
        "pug" | "jade" => Some(&PUG),
        #[cfg(feature = "lexers-dsls")]
        "puppet" => Some(&PUPPET),
        #[cfg(feature = "lexers-purescript")]
        "purescript" | "purs" => Some(&PURESCRIPT),
        #[cfg(feature = "lexers-shell")]
        "pwsh-session" | "ps1con" => Some(&PWSH_SESSION),
        #[cfg(feature = "lexers-ul4")]
        "py+ul4" => Some(&PY_UL4),
        #[cfg(feature = "lexers-python")]
        "py2tb" => Some(&PY2TB),
        #[cfg(feature = "pycon")]
        "pycon" | "python-console" => Some(&PYCON),
        #[cfg(feature = "lexers-console")]
        "pypylog" | "pypy" => Some(&PYPYLOG),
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
        #[cfg(feature = "lexers-qlik")]
        "qlik" | "qlikview" | "qliksense" | "qlikscript" => Some(&QLIK),
        #[cfg(feature = "lexers-webmisc")]
        "qml" | "qbs" => Some(&QML),
        #[cfg(feature = "lexers-qvt")]
        "qvto" | "qvt" => Some(&QVTO),
        #[cfg(feature = "lexers-lisp")]
        "racket" | "rkt" => Some(&RACKET),
        #[cfg(feature = "lexers-parsers")]
        "ragel" => Some(&RAGEL),
        #[cfg(feature = "lexers-parsers")]
        "ragel-c" => Some(&RAGEL_C),
        #[cfg(feature = "lexers-parsers")]
        "ragel-cpp" => Some(&RAGEL_CPP),
        #[cfg(feature = "lexers-parsers")]
        "ragel-d" => Some(&RAGEL_D),
        #[cfg(feature = "lexers-parsers")]
        "ragel-em" => Some(&RAGEL_EM),
        #[cfg(feature = "lexers-parsers")]
        "ragel-java" => Some(&RAGEL_JAVA),
        #[cfg(feature = "lexers-parsers")]
        "ragel-objc" => Some(&RAGEL_OBJC),
        #[cfg(feature = "lexers-parsers")]
        "ragel-ruby" | "ragel-rb" => Some(&RAGEL_RUBY),
        #[cfg(feature = "lexers-ruby")]
        "rbcon" | "irb" => Some(&RBCON),
        #[cfg(feature = "lexers-r")]
        "rconsole" | "rout" => Some(&RCONSOLE),
        #[cfg(feature = "lexers-r")]
        "rd" => Some(&RD),
        #[cfg(feature = "lexers-ml")]
        "reasonml" | "reason" => Some(&REASONML),
        #[cfg(feature = "lexers-rebol")]
        "rebol" => Some(&REBOL),
        #[cfg(feature = "lexers-rebol")]
        "red" | "red/system" => Some(&RED),
        #[cfg(feature = "lexers-esoteric")]
        "redcode" => Some(&REDCODE),
        #[cfg(feature = "lexers-configs")]
        "registry" => Some(&REGISTRY),
        #[cfg(feature = "lexers-rego")]
        "rego" => Some(&REGO),
        #[cfg(feature = "lexers-rell")]
        "rell" => Some(&RELL),
        #[cfg(feature = "lexers-resource")]
        "resourcebundle" | "resource" => Some(&RESOURCEBUNDLE),
        #[cfg(feature = "restructuredtext")]
        "restructuredtext" | "rst" | "rest" => Some(&RESTRUCTUREDTEXT),
        #[cfg(feature = "lexers-scripting")]
        "rexx" | "arexx" => Some(&REXX),
        #[cfg(feature = "lexers-templates")]
        "rhtml" | "html+erb" | "html+ruby" => Some(&RHTML),
        #[cfg(feature = "lexers-ride")]
        "ride" => Some(&RIDE),
        #[cfg(feature = "lexers-rita")]
        "rita" => Some(&RITA),
        #[cfg(feature = "lexers-rnc")]
        "rng-compact" | "rnc" => Some(&RNG_COMPACT),
        #[cfg(feature = "lexers-roboconf")]
        "roboconf-graph" => Some(&ROBOCONF_GRAPH),
        #[cfg(feature = "lexers-roboconf")]
        "roboconf-instances" => Some(&ROBOCONF_INSTANCES),
        #[cfg(feature = "lexers-robotframework")]
        "robotframework" => Some(&ROBOTFRAMEWORK),
        #[cfg(feature = "lexers-sql")]
        "rql" => Some(&RQL),
        #[cfg(feature = "lexers-dsls")]
        "rsl" => Some(&RSL),
        #[cfg(feature = "ruby")]
        "ruby" | "rb" | "duby" => Some(&RUBY),
        #[cfg(feature = "rust")]
        "rust" | "rs" => Some(&RUST),
        #[cfg(feature = "lexers-jvm")]
        "sarl" => Some(&SARL),
        #[cfg(feature = "lexers-sas")]
        "sas" => Some(&SAS),
        #[cfg(feature = "lexers-css")]
        "sass" => Some(&SASS),
        #[cfg(feature = "lexers-savi")]
        "savi" => Some(&SAVI),
        #[cfg(feature = "lexers-jvm")]
        "scala" => Some(&SCALA),
        #[cfg(feature = "lexers-html")]
        "scaml" => Some(&SCAML),
        #[cfg(feature = "lexers-scdoc")]
        "scdoc" | "scd" => Some(&SCDOC),
        #[cfg(feature = "lexers-lisp")]
        "scheme" | "scm" => Some(&SCHEME),
        #[cfg(feature = "lexers-matlab")]
        "scilab" => Some(&SCILAB),
        #[cfg(feature = "lexers-css")]
        "scss" => Some(&SCSS),
        #[cfg(feature = "lexers-textedit")]
        "sed" | "gsed" | "ssed" => Some(&SED),
        #[cfg(feature = "lexers-sgf")]
        "sgf" => Some(&SGF),
        #[cfg(feature = "lexers-lisp")]
        "shen" => Some(&SHEN),
        #[cfg(feature = "lexers-rdf")]
        "shexc" | "shex" => Some(&SHEXC),
        #[cfg(feature = "lexers-sieve")]
        "sieve" => Some(&SIEVE),
        #[cfg(feature = "lexers-verification")]
        "silver" => Some(&SILVER),
        #[cfg(feature = "lexers-configs")]
        "singularity" => Some(&SINGULARITY),
        #[cfg(feature = "lexers-slash")]
        "slash" => Some(&SLASH),
        #[cfg(feature = "lexers-webmisc")]
        "slim" => Some(&SLIM),
        #[cfg(feature = "lexers-shell")]
        "slurm" | "sbatch" => Some(&SLURM),
        #[cfg(feature = "lexers-dalvik")]
        "smali" => Some(&SMALI),
        #[cfg(feature = "lexers-smalltalk")]
        "smalltalk" | "squeak" | "st" => Some(&SMALLTALK),
        #[cfg(feature = "lexers-templates")]
        "smarty" => Some(&SMARTY),
        #[cfg(feature = "lexers-smithy")]
        "smithy" => Some(&SMITHY),
        #[cfg(feature = "lexers-ml")]
        "sml" => Some(&SML),
        #[cfg(feature = "lexers-minecraft")]
        "snbt" => Some(&SNBT),
        #[cfg(feature = "lexers-snobol")]
        "snobol" => Some(&SNOBOL),
        #[cfg(feature = "lexers-dsls")]
        "snowball" => Some(&SNOWBALL),
        #[cfg(feature = "lexers-solidity")]
        "solidity" => Some(&SOLIDITY),
        #[cfg(feature = "lexers-sophia")]
        "sophia" => Some(&SOPHIA),
        #[cfg(feature = "lexers-pawn")]
        "sp" => Some(&SP),
        #[cfg(feature = "lexers-rdf")]
        "sparql" => Some(&SPARQL),
        #[cfg(feature = "lexers-installers")]
        "spec" => Some(&SPEC),
        #[cfg(feature = "lexers-spice")]
        "spice" | "spicelang" => Some(&SPICE),
        #[cfg(feature = "splus")]
        "splus" | "s" | "r" => Some(&SPLUS),
        #[cfg(feature = "sql")]
        "sql" => Some(&SQL),
        #[cfg(feature = "sql+jinja")]
        "sql+jinja" => Some(&SQL_JINJA),
        #[cfg(feature = "lexers-sql")]
        "sqlite3" => Some(&SQLITE3),
        #[cfg(feature = "lexers-configs")]
        "squidconf" | "squid.conf" | "squid" => Some(&SQUIDCONF),
        #[cfg(feature = "lexers-srcinfo")]
        "srcinfo" => Some(&SRCINFO),
        #[cfg(feature = "lexers-templates")]
        "ssp" => Some(&SSP),
        #[cfg(feature = "lexers-modeling")]
        "stan" => Some(&STAN),
        #[cfg(feature = "lexers-stata")]
        "stata" | "do" => Some(&STATA),
        #[cfg(feature = "lexers-supercollider")]
        "supercollider" | "sc" => Some(&SUPERCOLLIDER),
        #[cfg(feature = "swift")]
        "swift" => Some(&SWIFT),
        #[cfg(feature = "lexers-c_like")]
        "swig" => Some(&SWIG),
        #[cfg(feature = "lexers-configs")]
        "systemd" => Some(&SYSTEMD),
        #[cfg(feature = "lexers-hdl")]
        "systemverilog" | "sv" => Some(&SYSTEMVERILOG),
        #[cfg(feature = "lexers-tablegen")]
        "tablegen" | "td" => Some(&TABLEGEN),
        #[cfg(feature = "lexers-tact")]
        "tact" => Some(&TACT),
        #[cfg(feature = "lexers-int_fiction")]
        "tads3" => Some(&TADS3),
        #[cfg(feature = "lexers-tal")]
        "tal" | "uxntal" => Some(&TAL),
        #[cfg(feature = "lexers-testing")]
        "tap" => Some(&TAP),
        #[cfg(feature = "lexers-asm")]
        "tasm" => Some(&TASM),
        #[cfg(feature = "lexers-tcl")]
        "tcl" => Some(&TCL),
        #[cfg(feature = "lexers-shell")]
        "tcsh" | "csh" => Some(&TCSH),
        #[cfg(feature = "lexers-shell")]
        "tcshcon" => Some(&TCSHCON),
        #[cfg(feature = "lexers-templates")]
        "tea" => Some(&TEA),
        #[cfg(feature = "lexers-teal")]
        "teal" => Some(&TEAL),
        #[cfg(feature = "lexers-teraterm")]
        "teratermmacro" | "teraterm" | "ttl" => Some(&TERATERMMACRO),
        #[cfg(feature = "lexers-configs")]
        "termcap" => Some(&TERMCAP),
        #[cfg(feature = "lexers-configs")]
        "terminfo" => Some(&TERMINFO),
        #[cfg(feature = "terraform")]
        "terraform" | "tf" | "hcl" => Some(&TERRAFORM),
        #[cfg(feature = "tex")]
        "tex" | "latex" => Some(&TEX),
        #[cfg(feature = "lexers-dsls")]
        "thrift" => Some(&THRIFT),
        #[cfg(feature = "lexers-thingsdb")]
        "ti" | "thingsdb" => Some(&TI),
        #[cfg(feature = "lexers-markup")]
        "tid" => Some(&TID),
        #[cfg(feature = "lexers-tlb")]
        "tlb" => Some(&TLB),
        #[cfg(feature = "lexers-tls")]
        "tls" => Some(&TLS),
        #[cfg(feature = "lexers-tnt")]
        "tnt" => Some(&TNT),
        #[cfg(feature = "lexers-textfmts")]
        "todotxt" => Some(&TODOTXT),
        #[cfg(feature = "toml")]
        "toml" => Some(&TOML),
        #[cfg(feature = "lexers-markup")]
        "trac-wiki" | "moin" => Some(&TRAC_WIKI),
        #[cfg(feature = "lexers-trafficscript")]
        "trafficscript" | "rts" => Some(&TRAFFICSCRIPT),
        #[cfg(feature = "lexers-parsers")]
        "treetop" => Some(&TREETOP),
        #[cfg(feature = "lexers-sql")]
        "tsql" | "t-sql" => Some(&TSQL),
        #[cfg(feature = "lexers-jsx")]
        "tsx" => Some(&TSX),
        #[cfg(feature = "lexers-rdf")]
        "turtle" => Some(&TURTLE),
        #[cfg(feature = "lexers-templates")]
        "twig" => Some(&TWIG),
        #[cfg(feature = "typescript")]
        "typescript" | "ts" => Some(&TYPESCRIPT),
        #[cfg(feature = "lexers-typoscript")]
        "typoscript" => Some(&TYPOSCRIPT),
        #[cfg(feature = "lexers-typoscript")]
        "typoscriptcssdata" => Some(&TYPOSCRIPTCSSDATA),
        #[cfg(feature = "lexers-typoscript")]
        "typoscripthtmldata" => Some(&TYPOSCRIPTHTMLDATA),
        #[cfg(feature = "lexers-typst")]
        "typst" => Some(&TYPST),
        #[cfg(feature = "lexers-unicon")]
        "ucode" => Some(&UCODE),
        #[cfg(feature = "lexers-ul4")]
        "ul4" => Some(&UL4),
        #[cfg(feature = "lexers-unicon")]
        "unicon" => Some(&UNICON),
        #[cfg(feature = "lexers-configs")]
        "unixconfig" | "linuxconfig" => Some(&UNIXCONFIG),
        #[cfg(feature = "lexers-urbi")]
        "urbiscript" => Some(&URBISCRIPT),
        #[cfg(feature = "lexers-html")]
        "urlencoded" => Some(&URLENCODED),
        #[cfg(feature = "lexers-usd")]
        "usd" | "usda" => Some(&USD),
        #[cfg(feature = "lexers-c_like")]
        "vala" | "vapi" => Some(&VALA),
        #[cfg(feature = "vb.net")]
        "vb.net" | "vbnet" | "lobas" | "oobas" | "sobas" | "visual-basic" | "visualbasic" => Some(&VB_NET),
        #[cfg(feature = "lexers-basic")]
        "vbscript" => Some(&VBSCRIPT),
        #[cfg(feature = "lexers-varnish")]
        "vcl" => Some(&VCL),
        #[cfg(feature = "lexers-varnish")]
        "vclsnippets" | "vclsnippet" => Some(&VCLSNIPPETS),
        #[cfg(feature = "lexers-console")]
        "vctreestatus" => Some(&VCTREESTATUS),
        #[cfg(feature = "lexers-templates")]
        "velocity" => Some(&VELOCITY),
        #[cfg(feature = "lexers-verifpal")]
        "verifpal" => Some(&VERIFPAL),
        #[cfg(feature = "lexers-hdl")]
        "verilog" | "v" => Some(&VERILOG),
        #[cfg(feature = "lexers-dsls")]
        "vgl" => Some(&VGL),
        #[cfg(feature = "lexers-hdl")]
        "vhdl" => Some(&VHDL),
        #[cfg(feature = "lexers-textedit")]
        "vim" => Some(&VIM),
        #[cfg(feature = "lexers-vip")]
        "visualprolog" => Some(&VISUALPROLOG),
        #[cfg(feature = "lexers-vip")]
        "visualprologgrammar" => Some(&VISUALPROLOGGRAMMAR),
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
        #[cfg(feature = "lexers-whiley")]
        "whiley" => Some(&WHILEY),
        #[cfg(feature = "lexers-markup")]
        "wikitext" | "mediawiki" => Some(&WIKITEXT),
        #[cfg(feature = "lexers-wowtoc")]
        "wowtoc" => Some(&WOWTOC),
        #[cfg(feature = "lexers-wren")]
        "wren" => Some(&WREN),
        #[cfg(feature = "lexers-x10")]
        "x10" | "xten" => Some(&X10),
        #[cfg(feature = "xml")]
        "xml" => Some(&XML),
        #[cfg(feature = "lexers-templates")]
        "xml+cheetah" | "xml+spitfire" => Some(&XML_CHEETAH),
        #[cfg(feature = "xml+django")]
        "xml+django" | "xml+jinja" => Some(&XML_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "xml+evoque" => Some(&XML_EVOQUE),
        #[cfg(feature = "lexers-templates")]
        "xml+lasso" => Some(&XML_LASSO),
        #[cfg(feature = "lexers-templates")]
        "xml+mako" => Some(&XML_MAKO),
        #[cfg(feature = "lexers-templates")]
        "xml+myghty" => Some(&XML_MYGHTY),
        #[cfg(feature = "lexers-templates")]
        "xml+php" => Some(&XML_PHP),
        #[cfg(feature = "lexers-templates")]
        "xml+ruby" | "xml+erb" => Some(&XML_RUBY),
        #[cfg(feature = "lexers-templates")]
        "xml+smarty" => Some(&XML_SMARTY),
        #[cfg(feature = "lexers-ul4")]
        "xml+ul4" => Some(&XML_UL4),
        #[cfg(feature = "lexers-templates")]
        "xml+velocity" => Some(&XML_VELOCITY),
        #[cfg(feature = "lexers-xorg")]
        "xorg.conf" => Some(&XORG_CONF),
        #[cfg(feature = "lexers-dotnet")]
        "xpp" | "x++" => Some(&XPP),
        #[cfg(feature = "lexers-webmisc")]
        "xquery" | "xqy" | "xq" | "xql" | "xqm" => Some(&XQUERY),
        #[cfg(feature = "lexers-html")]
        "xslt" => Some(&XSLT),
        #[cfg(feature = "lexers-jvm")]
        "xtend" => Some(&XTEND),
        #[cfg(feature = "lexers-markup")]
        "xul+mozpreproc" => Some(&XUL_MOZPREPROC),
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
        #[cfg(feature = "lexers-php")]
        "zephir" => Some(&ZEPHIR),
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
        #[cfg(feature = "lexers-archetype")]
        "adl" => Some(&ADL),
        #[cfg(feature = "lexers-haskell")]
        "agda" => Some(&AGDA),
        #[cfg(feature = "lexers-esoteric")]
        "aheui" => Some(&AHEUI),
        #[cfg(feature = "lexers-dsls")]
        "alloy" => Some(&ALLOY),
        #[cfg(feature = "lexers-ambient")]
        "ambienttalk" => Some(&AMBIENTTALK),
        #[cfg(feature = "lexers-amdgpu")]
        "amdgpu" => Some(&AMDGPU),
        #[cfg(feature = "lexers-ampl")]
        "ampl" => Some(&AMPL),
        #[cfg(feature = "lexers-soong")]
        "androidbp" => Some(&ANDROIDBP),
        #[cfg(feature = "lexers-apdlexer")]
        "ansys" => Some(&ANSYS),
        #[cfg(feature = "lexers-parsers")]
        "antlr" => Some(&ANTLR),
        #[cfg(feature = "lexers-parsers")]
        "antlr-actionscript" => Some(&ANTLR_ACTIONSCRIPT),
        #[cfg(feature = "lexers-parsers")]
        "antlr-cpp" => Some(&ANTLR_CPP),
        #[cfg(feature = "lexers-parsers")]
        "antlr-csharp" => Some(&ANTLR_CSHARP),
        #[cfg(feature = "lexers-parsers")]
        "antlr-java" => Some(&ANTLR_JAVA),
        #[cfg(feature = "lexers-parsers")]
        "antlr-objc" => Some(&ANTLR_OBJC),
        #[cfg(feature = "lexers-parsers")]
        "antlr-perl" => Some(&ANTLR_PERL),
        #[cfg(feature = "lexers-parsers")]
        "antlr-python" => Some(&ANTLR_PYTHON),
        #[cfg(feature = "lexers-parsers")]
        "antlr-ruby" => Some(&ANTLR_RUBY),
        #[cfg(feature = "lexers-configs")]
        "apacheconf" => Some(&APACHECONF),
        #[cfg(feature = "lexers-apl")]
        "apl" => Some(&APL),
        #[cfg(feature = "lexers-scripting")]
        "applescript" => Some(&APPLESCRIPT),
        #[cfg(feature = "lexers-c_like")]
        "arduino" => Some(&ARDUINO),
        #[cfg(feature = "lexers-arrow")]
        "arrow" => Some(&ARROW),
        #[cfg(feature = "lexers-arturo")]
        "arturo" => Some(&ARTURO),
        #[cfg(feature = "lexers-asc")]
        "asc" => Some(&ASC),
        #[cfg(feature = "lexers-asn1")]
        "asn1" => Some(&ASN1),
        #[cfg(feature = "lexers-jvm")]
        "aspectj" => Some(&ASPECTJ),
        #[cfg(feature = "lexers-dotnet")]
        "aspx-cs" => Some(&ASPX_CS),
        #[cfg(feature = "lexers-dotnet")]
        "aspx-generic" => Some(&ASPX_GENERIC),
        #[cfg(feature = "lexers-dotnet")]
        "aspx-vb" => Some(&ASPX_VB),
        #[cfg(feature = "lexers-graphics")]
        "asymptote" => Some(&ASYMPTOTE),
        #[cfg(feature = "lexers-configs")]
        "augeas" => Some(&AUGEAS),
        #[cfg(feature = "lexers-automation")]
        "autohotkey" => Some(&AUTOHOTKEY),
        #[cfg(feature = "lexers-automation")]
        "autoit" => Some(&AUTOIT),
        #[cfg(feature = "lexers-textedit")]
        "awk" => Some(&AWK),
        #[cfg(feature = "lexers-bare")]
        "bare" => Some(&BARE),
        #[cfg(feature = "basemake")]
        "basemake" => Some(&BASEMAKE),
        #[cfg(feature = "bash")]
        "bash" => Some(&BASH),
        #[cfg(feature = "lexers-shell")]
        "batch" => Some(&BATCH),
        #[cfg(feature = "lexers-basic")]
        "bbcbasic" => Some(&BBCBASIC),
        #[cfg(feature = "lexers-markup")]
        "bbcode" => Some(&BBCODE),
        #[cfg(feature = "lexers-algebra")]
        "bc" => Some(&BC),
        #[cfg(feature = "lexers-bdd")]
        "bdd" => Some(&BDD),
        #[cfg(feature = "lexers-esoteric")]
        "befunge" => Some(&BEFUNGE),
        #[cfg(feature = "lexers-berry")]
        "berry" => Some(&BERRY),
        #[cfg(feature = "bibtex")]
        "bibtex" => Some(&BIBTEX),
        #[cfg(feature = "lexers-bitbake")]
        "bitbake" => Some(&BITBAKE),
        #[cfg(feature = "lexers-basic")]
        "blitzbasic" => Some(&BLITZBASIC),
        #[cfg(feature = "lexers-basic")]
        "blitzmax" => Some(&BLITZMAX),
        #[cfg(feature = "lexers-blueprint")]
        "blueprint" => Some(&BLUEPRINT),
        #[cfg(feature = "lexers-grammar_notation")]
        "bnf" => Some(&BNF),
        #[cfg(feature = "lexers-boa")]
        "boa" => Some(&BOA),
        #[cfg(feature = "lexers-dotnet")]
        "boo" => Some(&BOO),
        #[cfg(feature = "lexers-verification")]
        "boogie" => Some(&BOOGIE),
        #[cfg(feature = "lexers-bqn")]
        "bqn" => Some(&BQN),
        #[cfg(feature = "lexers-esoteric")]
        "brainfuck" => Some(&BRAINFUCK),
        #[cfg(feature = "lexers-bibtex")]
        "bst" => Some(&BST),
        #[cfg(feature = "lexers-modeling")]
        "bugs" => Some(&BUGS),
        #[cfg(feature = "c")]
        "c" => Some(&C),
        #[cfg(feature = "lexers-asm")]
        "c-objdump" => Some(&C_OBJDUMP),
        #[cfg(feature = "lexers-asm")]
        "ca65" => Some(&CA65),
        #[cfg(feature = "lexers-configs")]
        "caddyfile" => Some(&CADDYFILE),
        #[cfg(feature = "lexers-archetype")]
        "cadl" => Some(&CADL),
        #[cfg(feature = "lexers-esoteric")]
        "camkes" => Some(&CAMKES),
        #[cfg(feature = "lexers-esoteric")]
        "capdl" => Some(&CAPDL),
        #[cfg(feature = "lexers-capnproto")]
        "capnp" => Some(&CAPNP),
        #[cfg(feature = "lexers-carbon")]
        "carbon" => Some(&CARBON),
        #[cfg(feature = "lexers-basic")]
        "cbmbas" => Some(&CBMBAS),
        #[cfg(feature = "lexers-cddl")]
        "cddl" => Some(&CDDL),
        #[cfg(feature = "lexers-cel")]
        "cel" => Some(&CEL),
        #[cfg(feature = "lexers-jvm")]
        "ceylon" => Some(&CEYLON),
        #[cfg(feature = "lexers-templates")]
        "cf" => Some(&CF),
        #[cfg(feature = "lexers-templates")]
        "cfc" => Some(&CFC),
        #[cfg(feature = "lexers-configs")]
        "cfengine3" => Some(&CFENGINE3),
        #[cfg(feature = "lexers-templates")]
        "cfm" => Some(&CFM),
        #[cfg(feature = "lexers-templates")]
        "cfs" => Some(&CFS),
        #[cfg(feature = "lexers-scripting")]
        "chaiscript" => Some(&CHAISCRIPT),
        #[cfg(feature = "lexers-chapel")]
        "chapel" => Some(&CHAPEL),
        #[cfg(feature = "lexers-c_like")]
        "charmci" => Some(&CHARMCI),
        #[cfg(feature = "lexers-templates")]
        "cheetah" => Some(&CHEETAH),
        #[cfg(feature = "lexers-templates")]
        "cheetah-python" => Some(&CHEETAH_PYTHON),
        #[cfg(feature = "lexers-webmisc")]
        "cirru" => Some(&CIRRU),
        #[cfg(feature = "lexers-c_like")]
        "clay" => Some(&CLAY),
        #[cfg(feature = "lexers-clean")]
        "clean" => Some(&CLEAN),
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
        #[cfg(feature = "lexers-comal")]
        "comal" => Some(&COMAL),
        #[cfg(feature = "lexers-lisp")]
        "common-lisp" => Some(&COMMON_LISP),
        #[cfg(feature = "lexers-oberon")]
        "componentpascal" => Some(&COMPONENTPASCAL),
        #[cfg(feature = "console")]
        "console" => Some(&CONSOLE),
        #[cfg(feature = "lexers-theorem")]
        "coq" => Some(&COQ),
        #[cfg(feature = "lexers-cplint")]
        "cplint" => Some(&CPLINT),
        #[cfg(feature = "cpp")]
        "cpp" => Some(&CPP),
        #[cfg(feature = "lexers-asm")]
        "cpp-objdump" => Some(&CPP_OBJDUMP),
        #[cfg(feature = "lexers-lisp")]
        "cpsa" => Some(&CPSA),
        #[cfg(feature = "lexers-crystal")]
        "cr" => Some(&CR),
        #[cfg(feature = "lexers-dsls")]
        "crmsh" => Some(&CRMSH),
        #[cfg(feature = "lexers-d")]
        "croc" => Some(&CROC),
        #[cfg(feature = "lexers-haskell")]
        "cryptol" => Some(&CRYPTOL),
        #[cfg(feature = "csharp")]
        "csharp" => Some(&CSHARP),
        #[cfg(feature = "lexers-dotnet")]
        "csharp-unicodelevel-full" => Some(&CSHARP_UNICODELEVEL_FULL),
        #[cfg(feature = "lexers-dotnet")]
        "csharp-unicodelevel-none" => Some(&CSHARP_UNICODELEVEL_NONE),
        #[cfg(feature = "lexers-csound")]
        "csound" => Some(&CSOUND),
        #[cfg(feature = "lexers-csound")]
        "csound-document" => Some(&CSOUND_DOCUMENT),
        #[cfg(feature = "lexers-csound")]
        "csound-score" => Some(&CSOUND_SCORE),
        #[cfg(feature = "css")]
        "css" => Some(&CSS),
        #[cfg(feature = "css+django")]
        "css+django" => Some(&CSS_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "css+genshitext" => Some(&CSS_GENSHITEXT),
        #[cfg(feature = "lexers-templates")]
        "css+lasso" => Some(&CSS_LASSO),
        #[cfg(feature = "lexers-templates")]
        "css+mako" => Some(&CSS_MAKO),
        #[cfg(feature = "lexers-markup")]
        "css+mozpreproc" => Some(&CSS_MOZPREPROC),
        #[cfg(feature = "lexers-templates")]
        "css+myghty" => Some(&CSS_MYGHTY),
        #[cfg(feature = "lexers-templates")]
        "css+php" => Some(&CSS_PHP),
        #[cfg(feature = "lexers-templates")]
        "css+ruby" => Some(&CSS_RUBY),
        #[cfg(feature = "lexers-templates")]
        "css+smarty" => Some(&CSS_SMARTY),
        #[cfg(feature = "lexers-ul4")]
        "css+ul4" => Some(&CSS_UL4),
        #[cfg(feature = "lexers-c_like")]
        "cuda" => Some(&CUDA),
        #[cfg(feature = "lexers-graph")]
        "cypher" => Some(&CYPHER),
        #[cfg(feature = "lexers-python")]
        "cython" => Some(&CYTHON),
        #[cfg(feature = "lexers-d")]
        "d" => Some(&D),
        #[cfg(feature = "lexers-asm")]
        "d-objdump" => Some(&D_OBJDUMP),
        #[cfg(feature = "dart")]
        "dart" => Some(&DART),
        #[cfg(feature = "lexers-asm")]
        "dasm16" => Some(&DASM16),
        #[cfg(feature = "lexers-dax")]
        "dax" => Some(&DAX),
        #[cfg(feature = "lexers-installers")]
        "debcontrol" => Some(&DEBCONTROL),
        #[cfg(feature = "lexers-installers")]
        "debian.sources" => Some(&DEBIAN_SOURCES),
        #[cfg(feature = "lexers-installers")]
        "debsources" => Some(&DEBSOURCES),
        #[cfg(feature = "lexers-pascal")]
        "delphi" => Some(&DELPHI),
        #[cfg(feature = "lexers-configs")]
        "desktop" => Some(&DESKTOP),
        #[cfg(feature = "lexers-devicetree")]
        "devicetree" => Some(&DEVICETREE),
        #[cfg(feature = "lexers-python")]
        "dg" => Some(&DG),
        #[cfg(feature = "diff")]
        "diff" => Some(&DIFF),
        #[cfg(feature = "django")]
        "django" => Some(&DJANGO),
        #[cfg(feature = "docker")]
        "docker" => Some(&DOCKER),
        #[cfg(feature = "lexers-shell")]
        "doscon" => Some(&DOSCON),
        #[cfg(feature = "lexers-diff")]
        "dpatch" => Some(&DPATCH),
        #[cfg(feature = "lexers-html")]
        "dtd" => Some(&DTD),
        #[cfg(feature = "lexers-webmisc")]
        "duel" => Some(&DUEL),
        #[cfg(feature = "lexers-dylan")]
        "dylan" => Some(&DYLAN),
        #[cfg(feature = "lexers-dylan")]
        "dylan-console" => Some(&DYLAN_CONSOLE),
        #[cfg(feature = "lexers-dylan")]
        "dylan-lid" => Some(&DYLAN_LID),
        #[cfg(feature = "lexers-javascript")]
        "earl-grey" => Some(&EARL_GREY),
        #[cfg(feature = "lexers-scripting")]
        "easytrieve" => Some(&EASYTRIEVE),
        #[cfg(feature = "lexers-parsers")]
        "ebnf" => Some(&EBNF),
        #[cfg(feature = "lexers-c_like")]
        "ec" => Some(&EC),
        #[cfg(feature = "lexers-ecl")]
        "ecl" => Some(&ECL),
        #[cfg(feature = "lexers-eiffel")]
        "eiffel" => Some(&EIFFEL),
        #[cfg(feature = "lexers-erlang")]
        "elixir" => Some(&ELIXIR),
        #[cfg(feature = "lexers-elm")]
        "elm" => Some(&ELM),
        #[cfg(feature = "lexers-elpi")]
        "elpi" => Some(&ELPI),
        #[cfg(feature = "lexers-lisp")]
        "emacs-lisp" => Some(&EMACS_LISP),
        #[cfg(feature = "lexers-email")]
        "email" => Some(&EMAIL),
        #[cfg(feature = "lexers-email")]
        "email-header" => Some(&EMAIL_HEADER),
        #[cfg(feature = "lexers-templates")]
        "erb" => Some(&ERB),
        #[cfg(feature = "lexers-erlang")]
        "erl" => Some(&ERL),
        #[cfg(feature = "lexers-erlang")]
        "erlang" => Some(&ERLANG),
        #[cfg(feature = "lexers-templates")]
        "evoque" => Some(&EVOQUE),
        #[cfg(feature = "lexers-shell")]
        "execline" => Some(&EXECLINE),
        #[cfg(feature = "lexers-lisp")]
        "extempore" => Some(&EXTEMPORE),
        #[cfg(feature = "lexers-ezhil")]
        "ezhil" => Some(&EZHIL),
        #[cfg(feature = "lexers-factor")]
        "factor" => Some(&FACTOR),
        #[cfg(feature = "lexers-fantom")]
        "fan" => Some(&FAN),
        #[cfg(feature = "lexers-ruby")]
        "fancy" => Some(&FANCY),
        #[cfg(feature = "lexers-felix")]
        "felix" => Some(&FELIX),
        #[cfg(feature = "lexers-lisp")]
        "fennel" => Some(&FENNEL),
        #[cfg(feature = "lexers-fift")]
        "fift" => Some(&FIFT),
        #[cfg(feature = "lexers-shell")]
        "fish" => Some(&FISH),
        #[cfg(feature = "lexers-dsls")]
        "flatline" => Some(&FLATLINE),
        #[cfg(feature = "lexers-floscript")]
        "floscript" => Some(&FLOSCRIPT),
        #[cfg(feature = "lexers-forth")]
        "forth" => Some(&FORTH),
        #[cfg(feature = "lexers-fortran")]
        "fortran" => Some(&FORTRAN),
        #[cfg(feature = "lexers-fortran")]
        "fortranfixed" => Some(&FORTRANFIXED),
        #[cfg(feature = "lexers-foxpro")]
        "foxpro" => Some(&FOXPRO),
        #[cfg(feature = "lexers-freefem")]
        "freefem" => Some(&FREEFEM),
        #[cfg(feature = "lexers-dotnet")]
        "fsharp" => Some(&FSHARP),
        #[cfg(feature = "lexers-ml")]
        "fstar" => Some(&FSTAR),
        #[cfg(feature = "lexers-func")]
        "func" => Some(&FUNC),
        #[cfg(feature = "lexers-futhark")]
        "futhark" => Some(&FUTHARK),
        #[cfg(feature = "lexers-algebra")]
        "gap" => Some(&GAP),
        #[cfg(feature = "lexers-algebra")]
        "gap-console" => Some(&GAP_CONSOLE),
        #[cfg(feature = "lexers-asm")]
        "gas" => Some(&GAS),
        #[cfg(feature = "lexers-gcodelexer")]
        "gcode" => Some(&GCODE),
        #[cfg(feature = "gdscript")]
        "gdscript" => Some(&GDSCRIPT),
        #[cfg(feature = "lexers-templates")]
        "genshi" => Some(&GENSHI),
        #[cfg(feature = "lexers-templates")]
        "genshi-markup" => Some(&GENSHI_MARKUP),
        #[cfg(feature = "lexers-templates")]
        "genshitext" => Some(&GENSHITEXT),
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
        #[cfg(feature = "lexers-jvm")]
        "golo" => Some(&GOLO),
        #[cfg(feature = "lexers-business")]
        "gooddata-cl" => Some(&GOODDATA_CL),
        #[cfg(feature = "lexers-sql")]
        "googlesql" => Some(&GOOGLESQL),
        #[cfg(feature = "lexers-jvm")]
        "gosu" => Some(&GOSU),
        #[cfg(feature = "lexers-graphql")]
        "graphql" => Some(&GRAPHQL),
        #[cfg(feature = "lexers-graphviz")]
        "graphviz" => Some(&GRAPHVIZ),
        #[cfg(feature = "lexers-markup")]
        "groff" => Some(&GROFF),
        #[cfg(feature = "groovy")]
        "groovy" => Some(&GROOVY),
        #[cfg(feature = "lexers-gsql")]
        "gsql" => Some(&GSQL),
        #[cfg(feature = "lexers-jvm")]
        "gst" => Some(&GST),
        #[cfg(feature = "lexers-html")]
        "haml" => Some(&HAML),
        #[cfg(feature = "handlebars")]
        "handlebars" => Some(&HANDLEBARS),
        #[cfg(feature = "lexers-hare")]
        "hare" => Some(&HARE),
        #[cfg(feature = "lexers-haskell")]
        "haskell" => Some(&HASKELL),
        #[cfg(feature = "lexers-haxe")]
        "haxe" => Some(&HAXE),
        #[cfg(feature = "lexers-haxe")]
        "haxeml" => Some(&HAXEML),
        #[cfg(feature = "lexers-hexdump")]
        "hexdump" => Some(&HEXDUMP),
        #[cfg(feature = "lexers-graphics")]
        "hlsl" => Some(&HLSL),
        #[cfg(feature = "lexers-asm")]
        "hsail" => Some(&HSAIL),
        #[cfg(feature = "lexers-haskell")]
        "hspec" => Some(&HSPEC),
        #[cfg(feature = "html")]
        "html" => Some(&HTML),
        #[cfg(feature = "lexers-templates")]
        "html+cheetah" => Some(&HTML_CHEETAH),
        #[cfg(feature = "html+django")]
        "html+django" => Some(&HTML_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "html+evoque" => Some(&HTML_EVOQUE),
        #[cfg(feature = "lexers-templates")]
        "html+genshi" => Some(&HTML_GENSHI),
        #[cfg(feature = "html+handlebars")]
        "html+handlebars" => Some(&HTML_HANDLEBARS),
        #[cfg(feature = "lexers-templates")]
        "html+lasso" => Some(&HTML_LASSO),
        #[cfg(feature = "lexers-templates")]
        "html+mako" => Some(&HTML_MAKO),
        #[cfg(feature = "lexers-templates")]
        "html+myghty" => Some(&HTML_MYGHTY),
        #[cfg(feature = "lexers-templates")]
        "html+ng2" => Some(&HTML_NG2),
        #[cfg(feature = "lexers-templates")]
        "html+php" => Some(&HTML_PHP),
        #[cfg(feature = "lexers-templates")]
        "html+smarty" => Some(&HTML_SMARTY),
        #[cfg(feature = "lexers-templates")]
        "html+twig" => Some(&HTML_TWIG),
        #[cfg(feature = "lexers-ul4")]
        "html+ul4" => Some(&HTML_UL4),
        #[cfg(feature = "lexers-templates")]
        "html+velocity" => Some(&HTML_VELOCITY),
        #[cfg(feature = "http")]
        "http" => Some(&HTTP),
        #[cfg(feature = "lexers-scripting")]
        "hybris" => Some(&HYBRIS),
        #[cfg(feature = "lexers-lisp")]
        "hylang" => Some(&HYLANG),
        #[cfg(feature = "lexers-int_fiction")]
        "i6t" => Some(&I6T),
        #[cfg(feature = "lexers-unicon")]
        "icon" => Some(&ICON),
        #[cfg(feature = "lexers-idl")]
        "idl" => Some(&IDL),
        #[cfg(feature = "lexers-haskell")]
        "idris" => Some(&IDRIS),
        #[cfg(feature = "lexers-erlang")]
        "iex" => Some(&IEX),
        #[cfg(feature = "lexers-igor")]
        "igor" => Some(&IGOR),
        #[cfg(feature = "lexers-int_fiction")]
        "inform6" => Some(&INFORM6),
        #[cfg(feature = "lexers-int_fiction")]
        "inform7" => Some(&INFORM7),
        #[cfg(feature = "lexers-int_fiction")]
        "inform7-i6t-inline" => Some(&INFORM7_I6T_INLINE),
        #[cfg(feature = "lexers-int_fiction")]
        "inform7-i6t-use-option" => Some(&INFORM7_I6T_USE_OPTION),
        #[cfg(feature = "ini")]
        "ini" => Some(&INI),
        #[cfg(feature = "lexers-iolang")]
        "io" => Some(&IO),
        #[cfg(feature = "lexers-jvm")]
        "ioke" => Some(&IOKE),
        #[cfg(feature = "lexers-textfmts")]
        "irc" => Some(&IRC),
        #[cfg(feature = "lexers-theorem")]
        "isabelle" => Some(&ISABELLE),
        #[cfg(feature = "lexers-j")]
        "j" => Some(&J),
        #[cfg(feature = "lexers-modeling")]
        "jags" => Some(&JAGS),
        #[cfg(feature = "lexers-lisp")]
        "janet" => Some(&JANET),
        #[cfg(feature = "lexers-jvm")]
        "jasmin" => Some(&JASMIN),
        #[cfg(feature = "java")]
        "java" => Some(&JAVA),
        #[cfg(feature = "javascript")]
        "javascript" => Some(&JAVASCRIPT),
        #[cfg(feature = "lexers-templates")]
        "javascript+cheetah" => Some(&JAVASCRIPT_CHEETAH),
        #[cfg(feature = "javascript+django")]
        "javascript+django" => Some(&JAVASCRIPT_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "javascript+lasso" => Some(&JAVASCRIPT_LASSO),
        #[cfg(feature = "lexers-templates")]
        "javascript+mako" => Some(&JAVASCRIPT_MAKO),
        #[cfg(feature = "lexers-markup")]
        "javascript+mozpreproc" => Some(&JAVASCRIPT_MOZPREPROC),
        #[cfg(feature = "lexers-templates")]
        "javascript+myghty" => Some(&JAVASCRIPT_MYGHTY),
        #[cfg(feature = "lexers-templates")]
        "javascript+php" => Some(&JAVASCRIPT_PHP),
        #[cfg(feature = "lexers-templates")]
        "javascript+ruby" => Some(&JAVASCRIPT_RUBY),
        #[cfg(feature = "lexers-templates")]
        "javascript+smarty" => Some(&JAVASCRIPT_SMARTY),
        #[cfg(feature = "lexers-scripting")]
        "jcl" => Some(&JCL),
        #[cfg(feature = "lexers-julia")]
        "jlcon" => Some(&JLCON),
        #[cfg(feature = "lexers-jmespath")]
        "jmespath" => Some(&JMESPATH),
        #[cfg(feature = "lexers-templates")]
        "js+genshitext" => Some(&JS_GENSHITEXT),
        #[cfg(feature = "lexers-ul4")]
        "js+ul4" => Some(&JS_UL4),
        #[cfg(feature = "lexers-grammar_notation")]
        "jsgf" => Some(&JSGF),
        #[cfg(feature = "lexers-jslt")]
        "jslt" => Some(&JSLT),
        #[cfg(feature = "json")]
        "json" => Some(&JSON),
        #[cfg(feature = "lexers-json5")]
        "json5" => Some(&JSON5),
        #[cfg(feature = "lexers-data")]
        "jsonld" => Some(&JSONLD),
        #[cfg(feature = "lexers-jsonnet")]
        "jsonnet" => Some(&JSONNET),
        #[cfg(feature = "lexers-templates")]
        "jsp" => Some(&JSP),
        #[cfg(feature = "lexers-templates")]
        "jsp-root" => Some(&JSP_ROOT),
        #[cfg(feature = "jsx")]
        "jsx" => Some(&JSX),
        #[cfg(feature = "lexers-julia")]
        "julia" => Some(&JULIA),
        #[cfg(feature = "lexers-javascript")]
        "juttle" => Some(&JUTTLE),
        #[cfg(feature = "lexers-q")]
        "k" => Some(&K),
        #[cfg(feature = "lexers-javascript")]
        "kal" => Some(&KAL),
        #[cfg(feature = "lexers-configs")]
        "kconfig" => Some(&KCONFIG),
        #[cfg(feature = "lexers-textfmts")]
        "kmsg" => Some(&KMSG),
        #[cfg(feature = "lexers-haskell")]
        "koka" => Some(&KOKA),
        #[cfg(feature = "kotlin")]
        "kotlin" => Some(&KOTLIN),
        #[cfg(feature = "lexers-kusto")]
        "kql" => Some(&KQL),
        #[cfg(feature = "lexers-kuin")]
        "kuin" => Some(&KUIN),
        #[cfg(feature = "lexers-javascript")]
        "lasso" => Some(&LASSO),
        #[cfg(feature = "lexers-ldap")]
        "ldapconf" => Some(&LDAPCONF),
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
        #[cfg(feature = "lexers-lilypond")]
        "lilypond" => Some(&LILYPOND),
        #[cfg(feature = "lexers-inferno")]
        "limbo" => Some(&LIMBO),
        #[cfg(feature = "lexers-templates")]
        "liquid" => Some(&LIQUID),
        #[cfg(feature = "lexers-haskell")]
        "literate-agda" => Some(&LITERATE_AGDA),
        #[cfg(feature = "lexers-haskell")]
        "literate-cryptol" => Some(&LITERATE_CRYPTOL),
        #[cfg(feature = "lexers-haskell")]
        "literate-haskell" => Some(&LITERATE_HASKELL),
        #[cfg(feature = "lexers-haskell")]
        "literate-idris" => Some(&LITERATE_IDRIS),
        #[cfg(feature = "lexers-javascript")]
        "livescript" => Some(&LIVESCRIPT),
        #[cfg(feature = "lexers-asm")]
        "llvm" => Some(&LLVM),
        #[cfg(feature = "lexers-asm")]
        "llvm-mir" => Some(&LLVM_MIR),
        #[cfg(feature = "lexers-asm")]
        "llvm-mir-body" => Some(&LLVM_MIR_BODY),
        #[cfg(feature = "lexers-objective")]
        "logos" => Some(&LOGOS),
        #[cfg(feature = "lexers-prolog")]
        "logtalk" => Some(&LOGTALK),
        #[cfg(feature = "lexers-scripting")]
        "lsl" => Some(&LSL),
        #[cfg(feature = "lua")]
        "lua" => Some(&LUA),
        #[cfg(feature = "lexers-scripting")]
        "luau" => Some(&LUAU),
        #[cfg(feature = "lexers-macaulay2")]
        "macaulay2" => Some(&MACAULAY2),
        #[cfg(feature = "make")]
        "make" => Some(&MAKE),
        #[cfg(feature = "lexers-templates")]
        "mako" => Some(&MAKO),
        #[cfg(feature = "lexers-maple")]
        "maple" => Some(&MAPLE),
        #[cfg(feature = "lexers-business")]
        "maql" => Some(&MAQL),
        #[cfg(feature = "markdown")]
        "markdown" => Some(&MARKDOWN),
        #[cfg(feature = "lexers-javascript")]
        "mask" => Some(&MASK),
        #[cfg(feature = "lexers-templates")]
        "mason" => Some(&MASON),
        #[cfg(feature = "lexers-algebra")]
        "mathematica" => Some(&MATHEMATICA),
        #[cfg(feature = "matlab")]
        "matlab" => Some(&MATLAB),
        #[cfg(feature = "lexers-matlab")]
        "matlabsession" => Some(&MATLABSESSION),
        #[cfg(feature = "lexers-maxima")]
        "maxima" => Some(&MAXIMA),
        #[cfg(feature = "lexers-minecraft")]
        "mcfunction" => Some(&MCFUNCTION),
        #[cfg(feature = "lexers-minecraft")]
        "mcschema" => Some(&MCSCHEMA),
        #[cfg(feature = "lexers-meson")]
        "meson" => Some(&MESON),
        #[cfg(feature = "lexers-mime")]
        "mime" => Some(&MIME),
        #[cfg(feature = "lexers-d")]
        "minid" => Some(&MINID),
        #[cfg(feature = "lexers-scripting")]
        "miniscript" => Some(&MINISCRIPT),
        #[cfg(feature = "lexers-mips")]
        "mips" => Some(&MIPS),
        #[cfg(feature = "lexers-modeling")]
        "modelica" => Some(&MODELICA),
        #[cfg(feature = "lexers-modula2")]
        "modula2" => Some(&MODULA2),
        #[cfg(feature = "lexers-mojo")]
        "mojo" => Some(&MOJO),
        #[cfg(feature = "lexers-basic")]
        "monkey" => Some(&MONKEY),
        #[cfg(feature = "lexers-monte")]
        "monte" => Some(&MONTE),
        #[cfg(feature = "lexers-scripting")]
        "moocode" => Some(&MOOCODE),
        #[cfg(feature = "lexers-scripting")]
        "moonscript" => Some(&MOONSCRIPT),
        #[cfg(feature = "lexers-mosel")]
        "mosel" => Some(&MOSEL),
        #[cfg(feature = "lexers-markup")]
        "mozhashpreproc" => Some(&MOZHASHPREPROC),
        #[cfg(feature = "lexers-markup")]
        "mozpercentpreproc" => Some(&MOZPERCENTPREPROC),
        #[cfg(feature = "lexers-c_like")]
        "mql" => Some(&MQL),
        #[cfg(feature = "lexers-dsls")]
        "mscgen" => Some(&MSCGEN),
        #[cfg(feature = "lexers-algebra")]
        "mupad" => Some(&MUPAD),
        #[cfg(feature = "lexers-actionscript")]
        "mxml" => Some(&MXML),
        #[cfg(feature = "lexers-templates")]
        "myghty" => Some(&MYGHTY),
        #[cfg(feature = "lexers-sql")]
        "mysql" => Some(&MYSQL),
        #[cfg(feature = "lexers-asm")]
        "nasm" => Some(&NASM),
        #[cfg(feature = "lexers-ncl")]
        "ncl" => Some(&NCL),
        #[cfg(feature = "lexers-dotnet")]
        "nemerle" => Some(&NEMERLE),
        #[cfg(feature = "lexers-dotnet")]
        "nemerle-unicodelevel-full" => Some(&NEMERLE_UNICODELEVEL_FULL),
        #[cfg(feature = "lexers-dotnet")]
        "nemerle-unicodelevel-none" => Some(&NEMERLE_UNICODELEVEL_NONE),
        #[cfg(feature = "lexers-c_like")]
        "nesc" => Some(&NESC),
        #[cfg(feature = "lexers-configs")]
        "nestedtext" => Some(&NESTEDTEXT),
        #[cfg(feature = "lexers-lisp")]
        "newlisp" => Some(&NEWLISP),
        #[cfg(feature = "lexers-smalltalk")]
        "newspeak" => Some(&NEWSPEAK),
        #[cfg(feature = "lexers-templates")]
        "ng2" => Some(&NG2),
        #[cfg(feature = "lexers-configs")]
        "nginx" => Some(&NGINX),
        #[cfg(feature = "lexers-nimrod")]
        "nimrod" => Some(&NIMROD),
        #[cfg(feature = "lexers-nit")]
        "nit" => Some(&NIT),
        #[cfg(feature = "nixos")]
        "nixos" => Some(&NIXOS),
        #[cfg(feature = "lexers-javascript")]
        "nodejsrepl" => Some(&NODEJSREPL),
        #[cfg(feature = "lexers-textfmts")]
        "notmuch" => Some(&NOTMUCH),
        #[cfg(feature = "lexers-installers")]
        "nsis" => Some(&NSIS),
        #[cfg(feature = "lexers-numbair")]
        "numba_ir" => Some(&NUMBA_IR),
        #[cfg(feature = "lexers-python")]
        "numpy" => Some(&NUMPY),
        #[cfg(feature = "lexers-smv")]
        "nusmv" => Some(&NUSMV),
        #[cfg(feature = "lexers-asm")]
        "objdump" => Some(&OBJDUMP),
        #[cfg(feature = "lexers-asm")]
        "objdump-nasm" => Some(&OBJDUMP_NASM),
        #[cfg(feature = "lexers-objective")]
        "objective-c" => Some(&OBJECTIVE_C),
        #[cfg(feature = "lexers-objective")]
        "objective-c++" => Some(&OBJECTIVE_C__),
        #[cfg(feature = "lexers-javascript")]
        "objective-j" => Some(&OBJECTIVE_J),
        #[cfg(feature = "lexers-ml")]
        "ocaml" => Some(&OCAML),
        #[cfg(feature = "lexers-matlab")]
        "octave" => Some(&OCTAVE),
        #[cfg(feature = "lexers-archetype")]
        "odin" => Some(&ODIN),
        #[cfg(feature = "lexers-c_like")]
        "omg-idl" => Some(&OMG_IDL),
        #[cfg(feature = "lexers-ooc")]
        "ooc" => Some(&OOC),
        #[cfg(feature = "lexers-ml")]
        "opa" => Some(&OPA),
        #[cfg(feature = "lexers-business")]
        "openedge" => Some(&OPENEDGE),
        #[cfg(feature = "lexers-openscad")]
        "openscad" => Some(&OPENSCAD),
        #[cfg(feature = "lexers-markup")]
        "org" => Some(&ORG),
        #[cfg(feature = "lexers-configs")]
        "pacmanconf" => Some(&PACMANCONF),
        #[cfg(feature = "lexers-dsls")]
        "pan" => Some(&PAN),
        #[cfg(feature = "lexers-parasail")]
        "parasail" => Some(&PARASAIL),
        #[cfg(feature = "lexers-pawn")]
        "pawn" => Some(&PAWN),
        #[cfg(feature = "lexers-pddl")]
        "pddl" => Some(&PDDL),
        #[cfg(feature = "lexers-grammar_notation")]
        "peg" => Some(&PEG),
        #[cfg(feature = "perl")]
        "perl" => Some(&PERL),
        #[cfg(feature = "lexers-perl")]
        "perl6" => Some(&PERL6),
        #[cfg(feature = "lexers-phix")]
        "phix" => Some(&PHIX),
        #[cfg(feature = "php")]
        "php" => Some(&PHP),
        #[cfg(feature = "lexers-jvm")]
        "pig" => Some(&PIG),
        #[cfg(feature = "lexers-c_like")]
        "pike" => Some(&PIKE),
        #[cfg(feature = "lexers-configs")]
        "pkgconfig" => Some(&PKGCONFIG),
        #[cfg(feature = "lexers-sql")]
        "plpgsql" => Some(&PLPGSQL),
        #[cfg(feature = "lexers-pointless")]
        "pointless" => Some(&POINTLESS),
        #[cfg(feature = "lexers-pony")]
        "pony" => Some(&PONY),
        #[cfg(feature = "lexers-pascal")]
        "portugol" => Some(&PORTUGOL),
        #[cfg(feature = "lexers-sql")]
        "postgres-explain" => Some(&POSTGRES_EXPLAIN),
        #[cfg(feature = "lexers-sql")]
        "postgresql" => Some(&POSTGRESQL),
        #[cfg(feature = "lexers-graphics")]
        "postscript" => Some(&POSTSCRIPT),
        #[cfg(feature = "pot")]
        "pot" => Some(&POT),
        #[cfg(feature = "lexers-graphics")]
        "pov" => Some(&POV),
        #[cfg(feature = "powershell")]
        "powershell" => Some(&POWERSHELL),
        #[cfg(feature = "lexers-praat")]
        "praat" => Some(&PRAAT),
        #[cfg(feature = "lexers-procfile")]
        "procfile" => Some(&PROCFILE),
        #[cfg(feature = "lexers-prolog")]
        "prolog" => Some(&PROLOG),
        #[cfg(feature = "lexers-c_like")]
        "promela" => Some(&PROMELA),
        #[cfg(feature = "lexers-promql")]
        "promql" => Some(&PROMQL),
        #[cfg(feature = "lexers-configs")]
        "properties" => Some(&PROPERTIES),
        #[cfg(feature = "lexers-dsls")]
        "protobuf" => Some(&PROTOBUF),
        #[cfg(feature = "lexers-prql")]
        "prql" => Some(&PRQL),
        #[cfg(feature = "lexers-sql")]
        "psql" => Some(&PSQL),
        #[cfg(feature = "lexers-sql")]
        "psql-regex" => Some(&PSQL_REGEX),
        #[cfg(feature = "lexers-php")]
        "psysh" => Some(&PSYSH),
        #[cfg(feature = "lexers-ptx")]
        "ptx" => Some(&PTX),
        #[cfg(feature = "lexers-html")]
        "pug" => Some(&PUG),
        #[cfg(feature = "lexers-dsls")]
        "puppet" => Some(&PUPPET),
        #[cfg(feature = "lexers-purescript")]
        "purescript" => Some(&PURESCRIPT),
        #[cfg(feature = "lexers-shell")]
        "pwsh-session" => Some(&PWSH_SESSION),
        #[cfg(feature = "lexers-ul4")]
        "py+ul4" => Some(&PY_UL4),
        #[cfg(feature = "lexers-python")]
        "py2tb" => Some(&PY2TB),
        #[cfg(feature = "pycon")]
        "pycon" => Some(&PYCON),
        #[cfg(feature = "pycon")]
        "pycon-base" => Some(&PYCON_BASE),
        #[cfg(feature = "lexers-console")]
        "pypylog" => Some(&PYPYLOG),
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
        #[cfg(feature = "lexers-qlik")]
        "qlik" => Some(&QLIK),
        #[cfg(feature = "lexers-webmisc")]
        "qml" => Some(&QML),
        #[cfg(feature = "lexers-qvt")]
        "qvto" => Some(&QVTO),
        #[cfg(feature = "lexers-lisp")]
        "racket" => Some(&RACKET),
        #[cfg(feature = "lexers-parsers")]
        "ragel" => Some(&RAGEL),
        #[cfg(feature = "lexers-parsers")]
        "ragel-c" => Some(&RAGEL_C),
        #[cfg(feature = "lexers-parsers")]
        "ragel-cpp" => Some(&RAGEL_CPP),
        #[cfg(feature = "lexers-parsers")]
        "ragel-d" => Some(&RAGEL_D),
        #[cfg(feature = "lexers-parsers")]
        "ragel-em" => Some(&RAGEL_EM),
        #[cfg(feature = "lexers-parsers")]
        "ragel-java" => Some(&RAGEL_JAVA),
        #[cfg(feature = "lexers-parsers")]
        "ragel-objc" => Some(&RAGEL_OBJC),
        #[cfg(feature = "lexers-parsers")]
        "ragel-ruby" => Some(&RAGEL_RUBY),
        #[cfg(feature = "lexers-ruby")]
        "rbcon" => Some(&RBCON),
        #[cfg(feature = "lexers-r")]
        "rconsole" => Some(&RCONSOLE),
        #[cfg(feature = "lexers-r")]
        "rd" => Some(&RD),
        #[cfg(feature = "lexers-ml")]
        "reasonml" => Some(&REASONML),
        #[cfg(feature = "lexers-rebol")]
        "rebol" => Some(&REBOL),
        #[cfg(feature = "lexers-rebol")]
        "red" => Some(&RED),
        #[cfg(feature = "lexers-esoteric")]
        "redcode" => Some(&REDCODE),
        #[cfg(feature = "lexers-configs")]
        "registry" => Some(&REGISTRY),
        #[cfg(feature = "lexers-rego")]
        "rego" => Some(&REGO),
        #[cfg(feature = "lexers-rell")]
        "rell" => Some(&RELL),
        #[cfg(feature = "lexers-resource")]
        "resourcebundle" => Some(&RESOURCEBUNDLE),
        #[cfg(feature = "restructuredtext")]
        "restructuredtext" => Some(&RESTRUCTUREDTEXT),
        #[cfg(feature = "lexers-scripting")]
        "rexx" => Some(&REXX),
        #[cfg(feature = "lexers-templates")]
        "rhtml" => Some(&RHTML),
        #[cfg(feature = "lexers-ride")]
        "ride" => Some(&RIDE),
        #[cfg(feature = "lexers-rita")]
        "rita" => Some(&RITA),
        #[cfg(feature = "lexers-rnc")]
        "rng-compact" => Some(&RNG_COMPACT),
        #[cfg(feature = "lexers-roboconf")]
        "roboconf-graph" => Some(&ROBOCONF_GRAPH),
        #[cfg(feature = "lexers-roboconf")]
        "roboconf-instances" => Some(&ROBOCONF_INSTANCES),
        #[cfg(feature = "lexers-robotframework")]
        "robotframework" => Some(&ROBOTFRAMEWORK),
        #[cfg(feature = "lexers-sql")]
        "rql" => Some(&RQL),
        #[cfg(feature = "lexers-dsls")]
        "rsl" => Some(&RSL),
        #[cfg(feature = "ruby")]
        "ruby" => Some(&RUBY),
        #[cfg(feature = "rust")]
        "rust" => Some(&RUST),
        #[cfg(feature = "lexers-jvm")]
        "sarl" => Some(&SARL),
        #[cfg(feature = "lexers-sas")]
        "sas" => Some(&SAS),
        #[cfg(feature = "lexers-css")]
        "sass" => Some(&SASS),
        #[cfg(feature = "lexers-savi")]
        "savi" => Some(&SAVI),
        #[cfg(feature = "lexers-jvm")]
        "scala" => Some(&SCALA),
        #[cfg(feature = "lexers-html")]
        "scaml" => Some(&SCAML),
        #[cfg(feature = "lexers-scdoc")]
        "scdoc" => Some(&SCDOC),
        #[cfg(feature = "lexers-lisp")]
        "scheme" => Some(&SCHEME),
        #[cfg(feature = "lexers-matlab")]
        "scilab" => Some(&SCILAB),
        #[cfg(feature = "lexers-css")]
        "scss" => Some(&SCSS),
        #[cfg(feature = "lexers-textedit")]
        "sed" => Some(&SED),
        #[cfg(feature = "lexers-sgf")]
        "sgf" => Some(&SGF),
        #[cfg(feature = "lexers-lisp")]
        "shen" => Some(&SHEN),
        #[cfg(feature = "lexers-rdf")]
        "shexc" => Some(&SHEXC),
        #[cfg(feature = "lexers-sieve")]
        "sieve" => Some(&SIEVE),
        #[cfg(feature = "lexers-verification")]
        "silver" => Some(&SILVER),
        #[cfg(feature = "lexers-configs")]
        "singularity" => Some(&SINGULARITY),
        #[cfg(feature = "lexers-slash")]
        "slash" => Some(&SLASH),
        #[cfg(feature = "lexers-slash")]
        "slash-language" => Some(&SLASH_LANGUAGE),
        #[cfg(feature = "lexers-webmisc")]
        "slim" => Some(&SLIM),
        #[cfg(feature = "lexers-shell")]
        "slurm" => Some(&SLURM),
        #[cfg(feature = "lexers-dalvik")]
        "smali" => Some(&SMALI),
        #[cfg(feature = "lexers-smalltalk")]
        "smalltalk" => Some(&SMALLTALK),
        #[cfg(feature = "lexers-templates")]
        "smarty" => Some(&SMARTY),
        #[cfg(feature = "lexers-smithy")]
        "smithy" => Some(&SMITHY),
        #[cfg(feature = "lexers-ml")]
        "sml" => Some(&SML),
        #[cfg(feature = "lexers-minecraft")]
        "snbt" => Some(&SNBT),
        #[cfg(feature = "lexers-snobol")]
        "snobol" => Some(&SNOBOL),
        #[cfg(feature = "lexers-dsls")]
        "snowball" => Some(&SNOWBALL),
        #[cfg(feature = "lexers-solidity")]
        "solidity" => Some(&SOLIDITY),
        #[cfg(feature = "lexers-sophia")]
        "sophia" => Some(&SOPHIA),
        #[cfg(feature = "lexers-pawn")]
        "sp" => Some(&SP),
        #[cfg(feature = "lexers-rdf")]
        "sparql" => Some(&SPARQL),
        #[cfg(feature = "lexers-installers")]
        "spec" => Some(&SPEC),
        #[cfg(feature = "lexers-spice")]
        "spice" => Some(&SPICE),
        #[cfg(feature = "splus")]
        "splus" => Some(&SPLUS),
        #[cfg(feature = "sql")]
        "sql" => Some(&SQL),
        #[cfg(feature = "sql+jinja")]
        "sql+jinja" => Some(&SQL_JINJA),
        #[cfg(feature = "lexers-sql")]
        "sqlite3" => Some(&SQLITE3),
        #[cfg(feature = "lexers-configs")]
        "squidconf" => Some(&SQUIDCONF),
        #[cfg(feature = "lexers-srcinfo")]
        "srcinfo" => Some(&SRCINFO),
        #[cfg(feature = "lexers-templates")]
        "ssp" => Some(&SSP),
        #[cfg(feature = "lexers-modeling")]
        "stan" => Some(&STAN),
        #[cfg(feature = "lexers-stata")]
        "stata" => Some(&STATA),
        #[cfg(feature = "lexers-supercollider")]
        "supercollider" => Some(&SUPERCOLLIDER),
        #[cfg(feature = "swift")]
        "swift" => Some(&SWIFT),
        #[cfg(feature = "lexers-c_like")]
        "swig" => Some(&SWIG),
        #[cfg(feature = "lexers-configs")]
        "systemd" => Some(&SYSTEMD),
        #[cfg(feature = "lexers-hdl")]
        "systemverilog" => Some(&SYSTEMVERILOG),
        #[cfg(feature = "lexers-tablegen")]
        "tablegen" => Some(&TABLEGEN),
        #[cfg(feature = "lexers-tact")]
        "tact" => Some(&TACT),
        #[cfg(feature = "lexers-int_fiction")]
        "tads3" => Some(&TADS3),
        #[cfg(feature = "lexers-tal")]
        "tal" => Some(&TAL),
        #[cfg(feature = "lexers-testing")]
        "tap" => Some(&TAP),
        #[cfg(feature = "lexers-asm")]
        "tasm" => Some(&TASM),
        #[cfg(feature = "lexers-tcl")]
        "tcl" => Some(&TCL),
        #[cfg(feature = "lexers-shell")]
        "tcsh" => Some(&TCSH),
        #[cfg(feature = "lexers-shell")]
        "tcshcon" => Some(&TCSHCON),
        #[cfg(feature = "lexers-templates")]
        "tea" => Some(&TEA),
        #[cfg(feature = "lexers-templates")]
        "tea-lang" => Some(&TEA_LANG),
        #[cfg(feature = "lexers-templates")]
        "tea-root" => Some(&TEA_ROOT),
        #[cfg(feature = "lexers-teal")]
        "teal" => Some(&TEAL),
        #[cfg(feature = "lexers-teraterm")]
        "teratermmacro" => Some(&TERATERMMACRO),
        #[cfg(feature = "lexers-configs")]
        "termcap" => Some(&TERMCAP),
        #[cfg(feature = "lexers-configs")]
        "terminfo" => Some(&TERMINFO),
        #[cfg(feature = "terraform")]
        "terraform" => Some(&TERRAFORM),
        #[cfg(feature = "tex")]
        "tex" => Some(&TEX),
        #[cfg(feature = "lexers-dsls")]
        "thrift" => Some(&THRIFT),
        #[cfg(feature = "lexers-thingsdb")]
        "ti" => Some(&TI),
        #[cfg(feature = "lexers-markup")]
        "tid" => Some(&TID),
        #[cfg(feature = "lexers-tlb")]
        "tlb" => Some(&TLB),
        #[cfg(feature = "lexers-tls")]
        "tls" => Some(&TLS),
        #[cfg(feature = "lexers-tnt")]
        "tnt" => Some(&TNT),
        #[cfg(feature = "lexers-textfmts")]
        "todotxt" => Some(&TODOTXT),
        #[cfg(feature = "toml")]
        "toml" => Some(&TOML),
        #[cfg(feature = "lexers-markup")]
        "trac-wiki" => Some(&TRAC_WIKI),
        #[cfg(feature = "lexers-trafficscript")]
        "trafficscript" => Some(&TRAFFICSCRIPT),
        #[cfg(feature = "lexers-parsers")]
        "treetop" => Some(&TREETOP),
        #[cfg(feature = "lexers-parsers")]
        "treetop-base" => Some(&TREETOP_BASE),
        #[cfg(feature = "lexers-sql")]
        "tsql" => Some(&TSQL),
        #[cfg(feature = "lexers-jsx")]
        "tsx" => Some(&TSX),
        #[cfg(feature = "lexers-rdf")]
        "turtle" => Some(&TURTLE),
        #[cfg(feature = "lexers-templates")]
        "twig" => Some(&TWIG),
        #[cfg(feature = "typescript")]
        "typescript" => Some(&TYPESCRIPT),
        #[cfg(feature = "lexers-typoscript")]
        "typoscript" => Some(&TYPOSCRIPT),
        #[cfg(feature = "lexers-typoscript")]
        "typoscriptcssdata" => Some(&TYPOSCRIPTCSSDATA),
        #[cfg(feature = "lexers-typoscript")]
        "typoscripthtmldata" => Some(&TYPOSCRIPTHTMLDATA),
        #[cfg(feature = "lexers-typst")]
        "typst" => Some(&TYPST),
        #[cfg(feature = "lexers-unicon")]
        "ucode" => Some(&UCODE),
        #[cfg(feature = "lexers-ul4")]
        "ul4" => Some(&UL4),
        #[cfg(feature = "lexers-unicon")]
        "unicon" => Some(&UNICON),
        #[cfg(feature = "lexers-configs")]
        "unixconfig" => Some(&UNIXCONFIG),
        #[cfg(feature = "lexers-urbi")]
        "urbiscript" => Some(&URBISCRIPT),
        #[cfg(feature = "lexers-html")]
        "urlencoded" => Some(&URLENCODED),
        #[cfg(feature = "lexers-usd")]
        "usd" => Some(&USD),
        #[cfg(feature = "lexers-c_like")]
        "vala" => Some(&VALA),
        #[cfg(feature = "vb.net")]
        "vb.net" => Some(&VB_NET),
        #[cfg(feature = "lexers-basic")]
        "vbscript" => Some(&VBSCRIPT),
        #[cfg(feature = "lexers-varnish")]
        "vcl" => Some(&VCL),
        #[cfg(feature = "lexers-varnish")]
        "vclsnippets" => Some(&VCLSNIPPETS),
        #[cfg(feature = "lexers-console")]
        "vctreestatus" => Some(&VCTREESTATUS),
        #[cfg(feature = "lexers-templates")]
        "velocity" => Some(&VELOCITY),
        #[cfg(feature = "lexers-verifpal")]
        "verifpal" => Some(&VERIFPAL),
        #[cfg(feature = "lexers-hdl")]
        "verilog" => Some(&VERILOG),
        #[cfg(feature = "lexers-dsls")]
        "vgl" => Some(&VGL),
        #[cfg(feature = "lexers-hdl")]
        "vhdl" => Some(&VHDL),
        #[cfg(feature = "lexers-textedit")]
        "vim" => Some(&VIM),
        #[cfg(feature = "lexers-vip")]
        "visualprolog" => Some(&VISUALPROLOG),
        #[cfg(feature = "lexers-vip")]
        "visualprologgrammar" => Some(&VISUALPROLOGGRAMMAR),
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
        #[cfg(feature = "lexers-whiley")]
        "whiley" => Some(&WHILEY),
        #[cfg(feature = "lexers-markup")]
        "wikitext" => Some(&WIKITEXT),
        #[cfg(feature = "lexers-wowtoc")]
        "wowtoc" => Some(&WOWTOC),
        #[cfg(feature = "lexers-wren")]
        "wren" => Some(&WREN),
        #[cfg(feature = "lexers-x10")]
        "x10" => Some(&X10),
        #[cfg(feature = "xml")]
        "xml" => Some(&XML),
        #[cfg(feature = "lexers-templates")]
        "xml+cheetah" => Some(&XML_CHEETAH),
        #[cfg(feature = "xml+django")]
        "xml+django" => Some(&XML_DJANGO),
        #[cfg(feature = "lexers-templates")]
        "xml+evoque" => Some(&XML_EVOQUE),
        #[cfg(feature = "lexers-templates")]
        "xml+lasso" => Some(&XML_LASSO),
        #[cfg(feature = "lexers-templates")]
        "xml+mako" => Some(&XML_MAKO),
        #[cfg(feature = "lexers-templates")]
        "xml+myghty" => Some(&XML_MYGHTY),
        #[cfg(feature = "lexers-templates")]
        "xml+php" => Some(&XML_PHP),
        #[cfg(feature = "lexers-templates")]
        "xml+ruby" => Some(&XML_RUBY),
        #[cfg(feature = "lexers-templates")]
        "xml+smarty" => Some(&XML_SMARTY),
        #[cfg(feature = "lexers-ul4")]
        "xml+ul4" => Some(&XML_UL4),
        #[cfg(feature = "lexers-templates")]
        "xml+velocity" => Some(&XML_VELOCITY),
        #[cfg(feature = "lexers-xorg")]
        "xorg.conf" => Some(&XORG_CONF),
        #[cfg(feature = "lexers-dotnet")]
        "xpp" => Some(&XPP),
        #[cfg(feature = "lexers-webmisc")]
        "xquery" => Some(&XQUERY),
        #[cfg(feature = "lexers-html")]
        "xslt" => Some(&XSLT),
        #[cfg(feature = "lexers-jvm")]
        "xtend" => Some(&XTEND),
        #[cfg(feature = "lexers-markup")]
        "xul+mozpreproc" => Some(&XUL_MOZPREPROC),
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
        #[cfg(feature = "lexers-php")]
        "zephir" => Some(&ZEPHIR),
        #[cfg(feature = "zig")]
        "zig" => Some(&ZIG),
        #[cfg(feature = "lexers-dns")]
        "zone" => Some(&ZONE),
        _ => None,
    }
}
