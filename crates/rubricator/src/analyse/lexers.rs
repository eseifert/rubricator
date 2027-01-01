// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: BSD-2-Clause

//! The analysers of Pygments' lexers (`analyse_text`), ported: each gives
//! what Pygments' gives before `make_analysator` makes it a score (`True`
//! is 1, `None` and `False` 0); a pattern `CLASS.N` is the `N`th of the
//! analyser in `grammars/analysers.toml`. Python's arithmetic is kept as it
//! is, in its order, so that the scores are the same floats.
//!
//! Left out because they always give 0: those that return nothing or 0
//! (`ActionScriptLexer`, `OctaveLexer`, `VCLSnippetLexer`), those that take
//! `self` besides the text, which Pygments calls with the text alone, so
//! that they raise (`Ca65Lexer`, `BddLexer`, `GherkinLexer`, `SqlLexer`),
//! `NasmLexer`'s (which returns `False` either way), and those of the ANTLR
//! lexers: `AntlrLexer`'s
//! returns a match object, which `make_analysator` cannot make a float of
//! and scores 0, so that the others, which build on it, give 0 too.

use super::{
    Text, clamp, found_groups, html_doctype, is_alnum, lines, looks_like_xml, shebang, strip, words,
};

/// An analyser: what the Python function returns, as a float.
pub(super) type Analyser = fn(Text<'_>) -> f64;

/// The analyser of a lexer class (that of the class it inherits it from).
// A table.
#[allow(clippy::too_many_lines)]
pub(super) fn analyser(class: &str) -> Option<Analyser> {
    Some(match class {
        "ActionScript3Lexer" => actionscript3,
        "AscLexer" => asc,
        "BBCBasicLexer" => bbcbasic,
        "BashLexer" | "SlurmBashLexer" => bash,
        "BrainfuckLexer" => brainfuck,
        "BugsLexer" => bugs,
        "CLexer" | "ECLexer" | "NesCLexer" | "OmgIdlLexer" | "PromelaLexer" => c,
        "CMakeLexer" => cmake,
        "CSharpAspxLexer" => csharp_aspx,
        "CarbonLexer" => carbon,
        "CbmBasicV2Lexer" => cbmbasic,
        "CommonLispLexer" => common_lisp,
        "ComponentPascalLexer" => component_pascal,
        "CppLexer" | "ArduinoLexer" | "CharmciLexer" | "CudaLexer" | "FreeFemLexer"
        | "MqlLexer" | "PikeLexer" => cpp,
        "CssDjangoLexer" => |t| clamp(django(t)) - 0.05,
        "CssErbLexer" => |t| clamp(erb(t)) - 0.05,
        "CssGenshiLexer" => |t| clamp(genshi(t)) - 0.05,
        "CssPhpLexer" => |t| clamp(php(t)) - 0.05,
        "CssSmartyLexer" => |t| clamp(smarty(t)) - 0.05,
        "DesktopLexer" => desktop,
        "DiffLexer" => diff,
        "DjangoLexer" => django,
        "DnsZoneLexer" => |t| f(t.starts("$ORIGIN")),
        "DtdLexer" => dtd,
        "ECLLexer" => ecl,
        "EasytrieveLexer" => easytrieve,
        "ErbLexer" => erb,
        "EvoqueHtmlLexer" | "EvoqueXmlLexer" => |t| clamp(evoque(t)),
        "EvoqueLexer" => evoque,
        "ExeclineLexer" => |t| f(shebang(t, "ExeclineLexer.0")),
        "EzhilLexer" => |t| {
            if t.count("EzhilLexer.0") > 10 {
                0.25
            } else {
                0.0
            }
        },
        "FSharpLexer" => fsharp,
        "ForthLexer" => |t| if t.search("ForthLexer.0") { 0.3 } else { 0.0 },
        "GAPConsoleLexer" => |t| {
            if t.search("GAPConsoleLexer.0") {
                0.9
            } else {
                0.0
            }
        },
        "GAPLexer" => gap,
        "GDScriptLexer" => gdscript,
        "GasLexer" => gas,
        "GenshiLexer" => genshi,
        "GoogleSqlLexer" => googlesql,
        "GroffLexer" => groff,
        "GroovyLexer" => |t| f(shebang(t, "GroovyLexer.0")),
        "HaxeLexer" => haxe,
        "HtmlDjangoLexer" => |t| with_html_doctype(t, clamp(django(t)) - 0.01),
        "HtmlGenshiLexer" => html_genshi,
        "HtmlLexer" | "VueLexer" => html,
        "HtmlPhpLexer" => |t| with_html_doctype(t, clamp(php(t)) - 0.01),
        "HtmlSmartyLexer" => |t| with_html_doctype(t, clamp(smarty(t)) - 0.01),
        "HttpLexer" => |t| f(t.search("HttpLexer.0") || t.search("HttpLexer.1")),
        "HyLexer" => |t| {
            if t.has("(import ") || t.has("(defn ") {
                0.9
            } else {
                0.0
            }
        },
        "HybrisLexer" => hybris,
        "IDLLexer" => idl,
        "Inform6Lexer" => inform6,
        "IniLexer" => ini,
        "JagsLexer" => jags,
        "JasminLexer" => jasmin,
        "JavascriptDjangoLexer" => |t| clamp(django(t)) - 0.05,
        "JavascriptErbLexer" => |t| clamp(erb(t)) - 0.05,
        "JavascriptGenshiLexer" => |t| clamp(genshi(t)) - 0.05,
        "JavascriptPhpLexer" => |t| clamp(php(t)),
        "JavascriptSmartyLexer" => |t| clamp(smarty(t)) - 0.05,
        "JclLexer" => jcl,
        // `JavaLexer.analyse_text` is Pygments' default: 0.
        "JspLexer" => |t| with_template_tags(t, with_xml(t, 0.0 - 0.01, 0.4)),
        "JuliaLexer" => |t| f(shebang(t, "JuliaLexer.0")),
        "LassoCssLexer" => lasso_css,
        "LassoHtmlLexer" => |t| with_html_doctype(t, clamp(lasso(t)) - 0.01),
        "LassoJavascriptLexer" => |t| clamp(lasso(t)) - 0.05,
        "LassoLexer" => lasso,
        "LassoXmlLexer" => |t| with_xml(t, clamp(lasso(t)) - 0.01, 0.4),
        "Lean3Lexer" => |t| if t.search("Lean3Lexer.0") { 0.1 } else { 0.0 },
        "Lean4Lexer" => |t| if t.search("Lean4Lexer.0") { 0.1 } else { 0.0 },
        "LimboLexer" => |t| if t.search("LimboLexer.0") { 0.7 } else { 0.0 },
        "LogosLexer" => |t| if t.search("LogosLexer.0") { 1.0 } else { 0.0 },
        "LogtalkLexer" => logtalk,
        "MakefileLexer" => |t| {
            if t.search("MakefileLexer.0") {
                0.1
            } else {
                0.0
            }
        },
        "MapleLexer" => |t| if t.has(":=") { 0.1 } else { 0.0 },
        "MasonLexer" => mason,
        "MatlabLexer" => matlab,
        "MaximaLexer" => maxima,
        "Modula2Lexer" => modula2,
        "MojoLexer" => mojo,
        "MySqlLexer" => mysql,
        "NemerleLexer" => |t| if t.has("@if") { 0.1 } else { 0.0 },
        "NixLexer" => nix,
        "NotmuchLexer" => |t| f(t.starts("\x0cmessage{")),
        "NumPyLexer" => numpy,
        "ObjectiveCLexer" => |t| objective_c(t, "ObjectiveCLexer"),
        "ObjectiveCppLexer" => |t| objective_c(t, "ObjectiveCppLexer"),
        "ObjectiveJLexer" => |t| f(t.search("ObjectiveJLexer.0")),
        "OpenEdgeLexer" => openedge,
        "PawnLexer" => |t| if t.has("tagof") { 0.01 } else { 0.0 },
        "Perl6Lexer" => perl6,
        "PerlLexer" => perl,
        "PhpLexer" => php,
        "PovrayLexer" => povray,
        "PrologLexer" | "CplintLexer" => |t| if t.has(":-") { 0.5 } else { 0.0 },
        "Python2Lexer" => |t| f(shebang(t, "Python2Lexer.0")),
        "PythonLexer" => |t| f(shebang(t, "PythonLexer.0") || t.prefix(1000).has("import ")),
        "QBasicLexer" => |t| {
            if t.has("$DYNAMIC") || t.has("$STATIC") {
                0.9
            } else {
                0.0
            }
        },
        "RagelCLexer" => |t| f(t.has("@LANG: c")),
        "RagelCppLexer" => |t| f(t.has("@LANG: c++")),
        "RagelDLexer" => |t| f(t.has("@LANG: d")),
        "RagelEmbeddedLexer" => |t| f(t.has("@LANG: indep")),
        "RagelJavaLexer" => |t| f(t.has("@LANG: java")),
        "RagelObjectiveCLexer" => |t| f(t.has("@LANG: objc")),
        "RagelRubyLexer" => |t| f(t.has("@LANG: ruby")),
        "RebolLexer" => rebol,
        "RegeditLexer" => |t| f(t.starts("Windows Registry Editor")),
        "ResourceLexer" => |t| f(t.starts("root:table")),
        "RexxLexer" => rexx,
        "RhtmlLexer" => |t| with_html_doctype(t, clamp(erb(t)) - 0.01),
        "RocqLexer" => |t| f(t.has("Qed") && t.has("Proof")),
        "RslLexer" => |t| f(t.search("RslLexer.0")),
        "RstLexer" => rst,
        "RubyLexer" => |t| f(shebang(t, "RubyLexer.0")),
        "SLexer" => |t| if t.search("SLexer.0") { 0.11 } else { 0.0 },
        "ScdocLexer" => scdoc,
        "ScilabLexer" => scilab,
        "SingularityLexer" => singularity,
        "SmaliLexer" => smali,
        "SmartyLexer" => smarty,
        "SourcesListLexer" => sources_list,
        "SqlJinjaLexer" => sql_jinja,
        "SspLexer" => ssp,
        "StanLexer" => |t| f(t.search("StanLexer.0")),
        "SuperColliderLexer" => supercollider,
        "SwigLexer" => swig,
        "SystemdLexer" => systemd,
        "Tads3Lexer" => tads3,
        "TalLexer" => |t| f(t.prefix(500).has("|0100")),
        "TasmLexer" => |t| f(t.search("TasmLexer.0")),
        "TclLexer" => |t| f(shebang(t, "TclLexer.0")),
        // `TeaLangLexer.analyse_text` is Pygments' default: 0.
        "TeaTemplateLexer" => |t| with_template_tags(t, with_xml(t, 0.0 - 0.01, 0.4)),
        "TeraTermLexer" => |t| {
            if t.search("TeraTermLexer.0") {
                0.01
            } else {
                0.0
            }
        },
        "TexLexer" => tex,
        // Its priority.
        "TextLexer" => |_| 0.01,
        "TransactSqlLexer" => transact_sql,
        "TurtleLexer" => turtle,
        "UcodeLexer" => ucode,
        "UrbiscriptLexer" => urbiscript,
        "VCLLexer" => vcl,
        "VbNetAspxLexer" => vbnet_aspx,
        "VbNetLexer" => |t| if t.search("VbNetLexer.0") { 0.5 } else { 0.0 },
        "VelocityLexer" => velocity,
        "VelocityXmlLexer" => |t| with_xml(t, clamp(velocity(t)) - 0.01, 0.4),
        "VerilogLexer" => verilog,
        "VisualPrologGrammarLexer" => |t| {
            if t.search("VisualPrologGrammarLexer.0") {
                0.98
            } else {
                0.0
            }
        },
        "VisualPrologLexer" => |t| {
            if t.search("VisualPrologLexer.0") {
                0.98
            } else {
                0.0
            }
        },
        "WoWTocLexer" => wowtoc,
        "XmlDjangoLexer" => |t| with_xml(t, clamp(django(t)) - 0.01, 0.4),
        "XmlErbLexer" => |t| with_xml(t, clamp(erb(t)) - 0.01, 0.4),
        "XmlLexer" => |t| if looks_like_xml(t) { 0.45 } else { 0.0 },
        "XmlPhpLexer" => |t| with_xml(t, clamp(php(t)) - 0.01, 0.4),
        "XmlSmartyLexer" => |t| with_xml(t, clamp(smarty(t)) - 0.01, 0.4),
        "XsltLexer" => |t| {
            if looks_like_xml(t) && t.has("<xsl") {
                0.8
            } else {
                0.0
            }
        },
        _ => return None,
    })
}

/// A truth value as a float (`True` is 1).
fn f(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

/// The sum of the weights of the words the text contains, in order.
fn sum_of(t: Text<'_>, weighted: &[(&str, f64)]) -> f64 {
    weighted
        .iter()
        .fold(0.0, |sum, &(s, w)| if t.has(s) { sum + w } else { sum })
}

/// The sum of the weights of the patterns that match, in order.
fn sum_of_patterns(t: Text<'_>, weighted: &[(&str, f64)]) -> f64 {
    weighted
        .iter()
        .fold(0.0, |sum, &(p, w)| if t.search(p) { sum + w } else { sum })
}

/// `rv + 0.5` if the text has HTML's document type (`rv += 0.5`).
fn with_html_doctype(t: Text<'_>, rv: f64) -> f64 {
    if html_doctype(t) { rv + 0.5 } else { rv }
}

/// `rv + plus` if the text looks like XML.
fn with_xml(t: Text<'_>, rv: f64, plus: f64) -> f64 {
    if looks_like_xml(t) { rv + plus } else { rv }
}

/// `rv + 0.1` if the text has `<%` and `%>`.
fn with_template_tags(t: Text<'_>, rv: f64) -> f64 {
    if t.has("<%") && t.has("%>") {
        rv + 0.1
    } else {
        rv
    }
}

fn actionscript3(t: Text<'_>) -> f64 {
    if t.search("ActionScript3Lexer.0") {
        0.2
    } else {
        0.0
    }
}

fn asc(t: Text<'_>) -> f64 {
    f(t.search("AscLexer.0"))
}

fn bbcbasic(t: Text<'_>) -> f64 {
    if t.starts("10REM >") || t.starts("REM >") {
        0.9
    } else {
        0.0
    }
}

fn bash(t: Text<'_>) -> f64 {
    if shebang(t, "BashLexer.0") {
        1.0
    } else if t.starts("$ ") {
        0.2
    } else {
        0.0
    }
}

// Counts convert exactly (below 2⁵³), as Python compares them with floats.
#[allow(clippy::cast_precision_loss)]
fn brainfuck(t: Text<'_>) -> f64 {
    // `range_to_check` is at least the length: all of the text.
    let range = t.0.chars().count().max(256) as f64;
    let (mut plus_minus, mut greater_less) = (0u64, 0u64);
    for c in t.0.chars() {
        plus_minus += u64::from(c == '+' || c == '-');
        greater_less += u64::from(c == '<' || c == '>');
    }
    if plus_minus as f64 > 0.25 * range || greater_less as f64 > 0.25 * range {
        return 1.0;
    }
    if t.has("[-]") { 0.5 } else { 0.0 }
}

fn bugs(t: Text<'_>) -> f64 {
    if t.search("BugsLexer.0") { 0.7 } else { 0.0 }
}

fn c(t: Text<'_>) -> f64 {
    if t.search("CLexer.0") || t.search("CLexer.1") {
        0.1
    } else {
        0.0
    }
}

fn cmake(t: Text<'_>) -> f64 {
    if t.search("CMakeLexer.0") { 0.8 } else { 0.0 }
}

fn csharp_aspx(t: Text<'_>) -> f64 {
    if t.search("CSharpAspxLexer.0") {
        0.2
    } else if t.search("CSharpAspxLexer.1") {
        0.15
    } else {
        0.0
    }
}

fn carbon(t: Text<'_>) -> f64 {
    let words = [
        "forall",
        "type",
        "Self",
        "observe",
        "package",
        "library",
        "choice",
        "addr",
        "constraint",
        "impl",
    ];
    words
        .iter()
        .fold(0.0, |sum, w| if t.has(w) { sum + 0.1 } else { sum })
}

fn cbmbasic(t: Text<'_>) -> f64 {
    if t.search("CbmBasicV2Lexer.0") {
        0.2
    } else {
        0.0
    }
}

fn common_lisp(t: Text<'_>) -> f64 {
    if t.search("CommonLispLexer.0") {
        0.8
    } else {
        0.0
    }
}

fn component_pascal(t: Text<'_>) -> f64 {
    sum_of(
        t,
        &[
            ("BEGIN", 0.01),
            ("END", 0.01),
            ("PROCEDURE", 0.01),
            ("MODULE", 0.01),
        ],
    )
}

fn cpp(t: Text<'_>) -> f64 {
    if t.search("CppLexer.0") {
        0.2
    } else if t.search("CppLexer.1") {
        0.4
    } else {
        0.0
    }
}

fn desktop(t: Text<'_>) -> f64 {
    if t.starts("[Desktop Entry]") {
        1.0
    } else if t.prefix(500).search("DesktopLexer.0") {
        0.9
    } else {
        0.0
    }
}

fn diff(t: Text<'_>) -> f64 {
    if t.starts("Index: ") || t.starts("diff ") {
        1.0
    } else if t.starts("--- ") {
        0.9
    } else {
        0.0
    }
}

fn django(t: Text<'_>) -> f64 {
    sum_of_patterns(
        t,
        &[
            ("DjangoLexer.0", 0.4),
            ("DjangoLexer.1", 0.1),
            ("DjangoLexer.2", 0.1),
        ],
    )
}

fn dtd(t: Text<'_>) -> f64 {
    if !looks_like_xml(t) && (t.has("<!ELEMENT") || t.has("<!ATTLIST") || t.has("<!ENTITY")) {
        0.8
    } else {
        0.0
    }
}

fn ecl(t: Text<'_>) -> f64 {
    sum_of(t, &[("->", 0.01), ("BEGIN", 0.01), ("END", 0.01)])
}

fn easytrieve(t: Text<'_>) -> f64 {
    let mut lines: Vec<&str> = t.0.split('\n').collect();
    // Empty lines and comments first (`isCommentLine` looks at the first
    // line, which it is given anyway).
    let mut header_comment = false;
    let mut skip = 0;
    for line in &lines {
        let empty = strip(line).is_empty();
        if !empty && !super::find(line, "EasytrieveLexer.0", &mut []) {
            break;
        }
        header_comment |= !empty;
        skip += 1;
    }
    lines.drain(..skip);
    // None left: `lines[0]` raises, which scores 0.
    let Some(first) = lines.first() else {
        return 0.0;
    };
    if super::find(first, "EasytrieveLexer.1", &mut []) {
        return if header_comment { 0.4 + 0.4 } else { 0.4 };
    }
    let (mut end_proc, mut file, mut job, mut proc, mut parm, mut report) =
        (false, false, false, false, false, false);
    for line in &lines {
        let mut w = words(line);
        let (Some(first_word), Some(_)) = (w.next(), w.next()) else {
            continue;
        };
        if !report {
            if !job {
                if !file {
                    if !parm && first_word == "PARM" {
                        parm = true;
                    }
                    if first_word == "FILE" {
                        file = true;
                    }
                }
                if first_word == "JOB" {
                    job = true;
                }
            } else if first_word == "PROC" {
                proc = true;
            } else if first_word == "END-PROC" {
                end_proc = true;
            } else if first_word == "REPORT" {
                report = true;
            }
        }
    }
    let mut result = 0.0;
    if job && proc == end_proc {
        if header_comment {
            result += 0.1;
        }
        if parm {
            result += if proc { 0.8 } else { 0.5 };
        } else {
            result += 0.11;
            if file {
                result += 0.01;
            }
            if report {
                result += 0.01;
            }
        }
    }
    // `assert 0.0 <= result <= 1.0`: a failure scores 0.
    if (0.0..=1.0).contains(&result) {
        result
    } else {
        0.0
    }
}

fn erb(t: Text<'_>) -> f64 {
    if t.has("<%") && t.has("%>") { 0.4 } else { 0.0 }
}

fn evoque(t: Text<'_>) -> f64 {
    f(t.has("$evoque"))
}

fn fsharp(t: Text<'_>) -> f64 {
    sum_of(t, &[("|>", 0.05), ("<|", 0.05)])
}

fn gap(t: Text<'_>) -> f64 {
    sum_of_patterns(t, &[("GAPLexer.0", 0.7), ("GAPLexer.1", 0.7)]).min(1.0)
}

fn gdscript(t: Text<'_>) -> f64 {
    sum_of_patterns(
        t,
        &[
            ("GDScriptLexer.0", 0.8),
            ("GDScriptLexer.1", 0.4),
            ("GDScriptLexer.2", 0.2),
        ],
    )
    .min(1.0)
}

fn gas(t: Text<'_>) -> f64 {
    if t.search("GasLexer.0") {
        1.0
    } else if t.search("GasLexer.1") {
        0.1
    } else {
        0.0
    }
}

fn genshi(t: Text<'_>) -> f64 {
    let rv = sum_of_patterns(t, &[("GenshiLexer.0", 0.2), ("GenshiLexer.1", 0.2)]);
    let xml = if looks_like_xml(t) { 0.45 } else { 0.0 };
    rv + xml - 0.01
}

// Counts convert exactly (below 2⁵³), as Python multiplies them.
#[allow(clippy::cast_precision_loss)]
fn googlesql(t: Text<'_>) -> f64 {
    let Some(identifiers) = crate::generated::ANALYSERS
        .grammar()
        .and_then(|g| g.words.first())
    else {
        return 0.0;
    };
    let n = words(t.0)
        .filter(|w| identifiers.contains(w.as_bytes()))
        .count();
    0.001 * n as f64
}

fn groff(t: Text<'_>) -> f64 {
    if !t.starts(".") {
        return 0.0;
    }
    if t.starts(".\\\"") || t.starts(".TH ") {
        return 1.0;
    }
    let c: Vec<char> = t.0.chars().take(4).collect();
    let pair = c.get(1..3.min(c.len())).unwrap_or_default();
    if !pair.is_empty() && pair.iter().all(|&c| is_alnum(c)) {
        // `text[3]` raises if there is none, which scores 0.
        return match c.get(3) {
            Some(&c) if crate::custom::is_space(c) => 0.9,
            _ => 0.0,
        };
    }
    0.0
}

fn haxe(t: Text<'_>) -> f64 {
    let mut rv: f64 = 0.0;
    for (p, w) in [
        ("HaxeLexer.0", 0.2),
        ("HaxeLexer.1", 0.1),
        ("HaxeLexer.2", 0.05),
    ] {
        if t.search(p) {
            rv = rv.max(w);
        }
    }
    rv
}

fn html(t: Text<'_>) -> f64 {
    if html_doctype(t) { 0.5 } else { 0.0 }
}

fn html_genshi(t: Text<'_>) -> f64 {
    let rv = sum_of_patterns(t, &[("HtmlGenshiLexer.0", 0.2), ("HtmlGenshiLexer.1", 0.2)]);
    rv + html(t) - 0.01
}

fn hybris(t: Text<'_>) -> f64 {
    if t.search("HybrisLexer.0") { 0.01 } else { 0.0 }
}

fn idl(t: Text<'_>) -> f64 {
    sum_of(t, &[("endelse", 0.2), ("endswitch", 0.01)])
}

fn inform6(t: Text<'_>) -> f64 {
    if t.search("Inform6Lexer.0") {
        0.05
    } else {
        0.0
    }
}

fn ini(t: Text<'_>) -> f64 {
    // The first line has at least 3 characters.
    let Some(end) = t.0.find('\n') else {
        return 0.0;
    };
    let line = t.0.get(..end).unwrap_or_default();
    if line.chars().count() < 3 {
        return 0.0;
    }
    if line.starts_with('[') && line.ends_with(']') {
        0.8
    } else {
        0.0
    }
}

fn jags(t: Text<'_>) -> f64 {
    if !t.search("JagsLexer.0") {
        0.0
    } else if t.search("JagsLexer.1") || t.search("JagsLexer.2") {
        0.9
    } else {
        0.3
    }
}

fn jasmin(t: Text<'_>) -> f64 {
    let mut score = 0.0;
    if t.search("JasminLexer.0") {
        score += 0.5;
        if t.search("JasminLexer.1") {
            score += 0.3;
        }
    }
    if t.search("JasminLexer.2") {
        score += 0.6;
    }
    f64::min(score, 1.0)
}

fn jcl(t: Text<'_>) -> f64 {
    let first = t.0.split('\n').next().unwrap_or_default();
    f(super::find(first, "JclLexer.0", &mut []))
}

fn lasso(t: Text<'_>) -> f64 {
    let mut rv = 0.0;
    if t.has("bin/lasso9") {
        rv += 0.8;
    }
    for p in ["LassoLexer.0", "LassoLexer.1"] {
        if t.search(p) {
            rv += 0.4;
        }
    }
    rv
}

fn lasso_css(t: Text<'_>) -> f64 {
    let mut rv = clamp(lasso(t)) - 0.05;
    if has_declaration(t.0) {
        rv += 0.1;
    }
    if t.has("padding:") {
        rv += 0.1;
    }
    rv
}

/// Whether the text has a match of `\w:[^;]{1,100};` (`LassoCssLexer.0`),
/// in one pass: a `;` ends one if the 100 characters before it, back to the
/// `;` before, have a `:` (or the one before them is one) that follows a word
/// character and is not next to the `;`. (A search for the pattern checks
/// its bound by backtracking, from the start of the text.)
fn has_declaration(text: &str) -> bool {
    let mut pieces = text.split(';');
    // What follows the last `;`.
    pieces.next_back();
    pieces.any(|piece| {
        let place = |(i, _)| i;
        let last = piece.char_indices().next_back().map_or(0, place);
        let from = piece.char_indices().nth_back(100).map_or(0, place);
        let colons = piece.get(from..last).unwrap_or_default();
        colons.match_indices(':').any(|(i, _)| {
            let before = piece.get(..from + i).and_then(|s| s.chars().next_back());
            crate::engine::word(before.map(u32::from), false)
        })
    })
}

fn logtalk(t: Text<'_>) -> f64 {
    if t.has(":- object(") || t.has(":- protocol(") || t.has(":- category(") {
        1.0
    } else if t.search("LogtalkLexer.0") {
        0.9
    } else {
        0.0
    }
}

fn mason(t: Text<'_>) -> f64 {
    if t.search("MasonLexer.0") {
        1.0
    } else if t.search("MasonLexer.1") {
        0.11
    } else {
        0.0
    }
}

fn matlab(t: Text<'_>) -> f64 {
    // The first line, unless the text starts with a comment (Pygments
    // tests the text where it means the line).
    let first = if t.search("MatlabLexer.0") {
        ""
    } else {
        lines(t.0).next().unwrap_or_default()
    };
    let first = strip(first);
    if first.starts_with("function") && !first.contains('{') {
        1.0
    } else if t.search("MatlabLexer.1") || t.search("MatlabLexer.2") {
        0.2
    } else {
        0.0
    }
}

fn maxima(t: Text<'_>) -> f64 {
    let mut strength = 0.0;
    if t.search("MaximaLexer.0") {
        strength += 0.05;
    }
    if t.has(":=") {
        strength += 0.02;
    }
    strength
}

fn modula2(t: Text<'_>) -> f64 {
    if !(t.has("(*") && t.has("*)") && t.has(":=")) {
        return 0.0;
    }
    let mut result = 0.0;
    if t.search("Modula2Lexer.0") {
        result += 0.6;
    }
    if t.search("Modula2Lexer.1") {
        result = 0.0;
    }
    result
}

fn mojo(t: Text<'_>) -> f64 {
    if shebang(t, "MojoLexer.0") {
        1.0
    } else if t.prefix(1000).has("import ") {
        0.9
    } else {
        0.0
    }
}

/// The ratings of MySQL and T-SQL by names in backticks and in brackets:
/// `rating` if one kind is at least twice the other (and some), less if
/// more or some.
fn dialect(mine: usize, other: usize) -> f64 {
    if mine + other >= 1 && mine >= 2 * other {
        0.5
    } else if mine > other {
        0.2
    } else if mine > 0 {
        0.1
    } else {
        0.0
    }
}

fn mysql(t: Text<'_>) -> f64 {
    let backticks = t.count("MySqlLexer.0");
    let brackets = t.count("MySqlLexer.1");
    0.0 + dialect(backticks, brackets)
}

fn nix(t: Text<'_>) -> f64 {
    sum_of_patterns(
        t,
        &[
            ("NixLexer.0", 0.4),
            ("NixLexer.1", 0.4),
            ("NixLexer.2", 0.4),
            ("NixLexer.3", 0.1),
        ],
    )
}

fn numpy(t: Text<'_>) -> f64 {
    let start = t.prefix(1000);
    f((shebang(t, "NumPyLexer.0") || start.has("import "))
        && (start.has("import numpy") || start.has("from numpy import")))
}

fn objective_c(t: Text<'_>, class: &str) -> f64 {
    let p = |n: usize| format!("{class}.{n}");
    if t.search(&p(0)) {
        1.0
    } else if t.has("@\"") {
        0.8
    } else if t.search(&p(1)) {
        0.7
    } else if t.search(&p(2)) {
        0.8
    } else {
        0.0
    }
}

fn openedge(t: Text<'_>) -> f64 {
    sum_of(
        t,
        &[("END.", 0.05), ("END PROCEDURE.", 0.05), ("ELSE DO:", 0.05)],
    )
}

fn perl6(t: Text<'_>) -> f64 {
    // The lines without POD.
    let mut kept = Vec::new();
    let mut in_pod = false;
    for line in lines(t.0) {
        if super::find(line, "Perl6Lexer.0", &mut []) {
            in_pod = false;
        } else if super::find(line, "Perl6Lexer.1", &mut []) {
            in_pod = true;
        } else if !in_pod {
            kept.push(line);
        }
    }
    let text = kept.join("\n");
    let t = Text(&text, None);
    if shebang(t, "Perl6Lexer.2") {
        return 1.0;
    }
    let (mut rating, mut saw_perl_decl) = (0.0, false);
    if t.search("Perl6Lexer.3") {
        rating = 0.8;
        saw_perl_decl = true;
    }
    for line in &kept {
        // Without a comment (`re.sub('#.*', '', line)`: to the end of the
        // line, as the lines have no line ends but `\r` within).
        let line = line.split('#').next().unwrap_or_default();
        if super::find(line, "Perl6Lexer.4", &mut []) {
            continue;
        }
        if super::find(line, "Perl6Lexer.5", &mut []) {
            return 1.0;
        }
        let mut groups = [usize::MAX; 4];
        if super::find(line, "Perl6Lexer.6", &mut groups) {
            if saw_perl_decl || groups[2] != usize::MAX {
                return 1.0;
            }
            rating = 0.05;
            continue;
        }
        break;
    }
    if t.has(":=") {
        rating /= 2.0;
    }
    rating
}

fn perl(t: Text<'_>) -> f64 {
    if shebang(t, "PerlLexer.0") {
        return 1.0;
    }
    let mut result = 0.0;
    if t.search("PerlLexer.1") {
        result += 0.9;
    }
    if t.has(":=") {
        result /= 2.0;
    }
    result
}

fn php(t: Text<'_>) -> f64 {
    if shebang(t, "PhpLexer.0") {
        1.0
    } else if t.search("PhpLexer.1") {
        0.0 + 0.3
    } else {
        0.0
    }
}

fn povray(t: Text<'_>) -> f64 {
    sum_of(
        t,
        &[
            ("#version", 0.05),
            ("#declare", 0.05),
            ("camera", 0.05),
            ("light_source", 0.1),
        ],
    )
}

fn rebol(t: Text<'_>) -> f64 {
    if t.search("RebolLexer.0") {
        1.0
    } else if t.search("RebolLexer.1") {
        0.5
    } else {
        0.0
    }
}

fn rexx(t: Text<'_>) -> f64 {
    if t.search("RexxLexer.0") {
        return 1.0;
    }
    if !t.starts("/*") {
        return 0.0;
    }
    let lower = t.0.to_lowercase();
    let result = sum_of_patterns(
        Text(&lower, None),
        &[
            ("RexxLexer.1", 0.2),
            ("RexxLexer.2", 0.05),
            ("RexxLexer.3", 0.1),
            ("RexxLexer.4", 0.1),
            ("RexxLexer.5", 0.1),
            ("RexxLexer.6", 0.5),
            ("RexxLexer.7", 0.2),
        ],
    ) + 0.01;
    f64::min(result, 1.0)
}

fn rst(t: Text<'_>) -> f64 {
    let c: Vec<char> = t.0.chars().take(3).collect();
    if c.get(..2) == Some(&['.', '.']) && c.get(2) != Some(&'.') {
        return 0.3;
    }
    // Two lines, the second as long as the first and of `-` or `=` (its
    // first and last character the same).
    let mut lines = t.0.split('\n');
    let (Some(first), Some(second), Some(_)) = (lines.next(), lines.next(), lines.next()) else {
        return 0.0;
    };
    let mut chars = second.chars();
    match (chars.next(), chars.next_back()) {
        (Some(a), Some(b))
            if (a == '-' || a == '=')
                && a == b
                && first.chars().count() == second.chars().count() =>
        {
            0.5
        }
        // A line of one character: its first is its last.
        (Some(a), None) if (a == '-' || a == '=') && first.chars().count() == 1 => 0.5,
        _ => 0.0,
    }
}

fn scdoc(t: Text<'_>) -> f64 {
    let mut result = sum_of(t, &[("*", 0.01), ("_", 0.01)]);
    let first = t.0.split('\n').next().unwrap_or_default();
    if Text(first, None).search("ScdocLexer.0") {
        result += 0.5;
    }
    result
}

fn scilab(t: Text<'_>) -> f64 {
    sum_of_patterns(t, &[("ScilabLexer.0", 0.1), ("ScilabLexer.1", 0.1)]).min(1.0)
}

fn singularity(t: Text<'_>) -> f64 {
    sum_of_patterns(
        t,
        &[("SingularityLexer.0", 0.5), ("SingularityLexer.1", 0.49)],
    )
}

fn smali(t: Text<'_>) -> f64 {
    let mut score = 0.0;
    if t.search("SmaliLexer.0") {
        score += 0.5;
        if t.search("SmaliLexer.1") {
            score += 0.3;
        }
    }
    if t.search("SmaliLexer.2") {
        score += 0.6;
    }
    score
}

fn smarty(t: Text<'_>) -> f64 {
    let mut rv = 0.0;
    if t.search("SmartyLexer.0") && t.has("{/if}") {
        rv += 0.15;
    }
    if t.search("SmartyLexer.1") {
        rv += 0.15;
    }
    if t.search("SmartyLexer.2") && t.has("{/foreach}") {
        rv += 0.15;
    }
    if t.search("SmartyLexer.3") {
        rv += 0.01;
    }
    rv
}

fn sources_list(t: Text<'_>) -> f64 {
    f(lines(t.0)
        .map(strip)
        .any(|line| line.starts_with("deb ") || line.starts_with("deb-src ")))
}

fn sql_jinja(t: Text<'_>) -> f64 {
    sum_of_patterns(
        t,
        &[
            ("SqlJinjaLexer.0", 0.4),
            ("SqlJinjaLexer.1", 0.25),
            ("SqlJinjaLexer.2", 0.15),
        ],
    )
}

fn ssp(t: Text<'_>) -> f64 {
    let mut rv = 0.0;
    if t.search("SspLexer.0") {
        rv += 0.6;
    }
    with_template_tags(t, with_xml(t, rv, 0.2))
}

fn supercollider(t: Text<'_>) -> f64 {
    if t.has("SinOsc") || t.has("thisFunctionDef") {
        0.1
    } else {
        0.0
    }
}

fn swig(t: Text<'_>) -> f64 {
    let found = found_groups(t.0, "SwigLexer.0");
    if found.is_empty() {
        return 0.0;
    }
    let directives = crate::generated::ANALYSERS
        .grammar()
        .and_then(|g| g.words.get(1));
    if found
        .iter()
        .any(|m| directives.is_some_and(|d| d.contains(m.as_bytes())))
    {
        0.98
    } else {
        0.91
    }
}

fn systemd(t: Text<'_>) -> f64 {
    if t.starts("[Unit]") {
        1.0
    } else if t.prefix(500).search("SystemdLexer.0") {
        0.9
    } else {
        0.0
    }
}

fn tads3(t: Text<'_>) -> f64 {
    let mut result = 0.0;
    if t.has("__TADS") || t.has("GameMainDef") {
        result += 0.2;
    }
    if t.has("versionInfo") && t.has("IFID") {
        result += 0.1;
    }
    result
}

fn tex(t: Text<'_>) -> f64 {
    f(["\\documentclass", "\\input", "\\documentstyle", "\\relax"]
        .iter()
        .any(|s| t.starts(s)))
}

fn transact_sql(t: Text<'_>) -> f64 {
    if t.search("TransactSqlLexer.0") {
        return 1.0;
    }
    let backticks = t.count("TransactSqlLexer.1");
    let brackets = t.count("TransactSqlLexer.2");
    let mut rating = 0.0 + dialect(brackets, backticks);
    if t.search("TransactSqlLexer.3") {
        rating += 0.1;
    }
    if t.search("TransactSqlLexer.4") {
        rating += 0.1;
    }
    rating
}

fn turtle(t: Text<'_>) -> f64 {
    if (0..4).any(|n| t.search(&format!("TurtleLexer.{n}"))) {
        0.80
    } else {
        0.0
    }
}

fn ucode(t: Text<'_>) -> f64 {
    let mut result = sum_of(t, &[("endsuspend", 0.1), ("endrepeat", 0.1), (":=", 0.01)]);
    if t.has("procedure") && t.has("end") {
        result += 0.01;
    }
    if t.has("\\self") && t.has("/self") {
        result += 0.5;
    }
    result
}

fn urbiscript(t: Text<'_>) -> f64 {
    sum_of(t, &[("freezeif", 0.05), ("waituntil", 0.05)])
}

fn vcl(t: Text<'_>) -> f64 {
    if t.starts("vcl 4.0;") {
        1.0
    } else if t.prefix(1000).has("\nvcl 4.0;") {
        0.9
    } else {
        0.0
    }
}

fn vbnet_aspx(t: Text<'_>) -> f64 {
    if t.search("VbNetAspxLexer.0") {
        0.2
    } else if t.search("VbNetAspxLexer.1") {
        0.15
    } else {
        0.0
    }
}

fn velocity(t: Text<'_>) -> f64 {
    sum_of_patterns(
        t,
        &[
            ("VelocityLexer.0", 0.25),
            ("VelocityLexer.1", 0.15),
            ("VelocityLexer.2", 0.15),
            ("VelocityLexer.3", 0.01),
        ],
    )
}

fn verilog(t: Text<'_>) -> f64 {
    sum_of(t, &[("reg", 0.1), ("wire", 0.1), ("assign", 0.1)])
}

fn wowtoc(t: Text<'_>) -> f64 {
    let mut result = 0.0;
    // Group 7 of the interface's line: its version.
    let mut groups = [usize::MAX; 16];
    if super::find(t.0, "WoWTocLexer.0", &mut groups)
        && let Some(version) = t.0.get(groups[14]..groups[15])
        && super::find(version, "WoWTocLexer.1", &mut [])
    {
        result += 0.8;
    }
    // `.lua` and `.xml` in the case-folded text: no other character folds
    // to these letters.
    let folded = t.0.to_ascii_lowercase();
    if folded.contains(".lua") {
        result += 0.1;
    }
    if folded.contains(".xml") {
        result += 0.05;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{Text, has_declaration};

    /// The same as a search for the pattern, on texts of few characters
    /// (pseudorandom) and with runs as long as the bound.
    #[test]
    fn declarations_are_what_the_pattern_finds() {
        let mut seed = 1u32;
        let mut next = |n: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) % n
        };
        let pieces = [
            "a".to_owned(),
            "\u{e9}".to_owned(),
            ":".to_owned(),
            ";".to_owned(),
            " ".to_owned(),
            "-".to_owned(),
            " ".repeat(97),
            "\u{2014}".repeat(99),
            "\n".repeat(100),
        ];
        let mut found = 0;
        for _ in 0..20_000 {
            let text: String = (0..next(24))
                .map(|_| pieces[next(9) as usize].as_str())
                .collect();
            let expected = Text(&text, None).search("LassoCssLexer.0");
            assert_eq!(has_declaration(&text), expected, "{text:?}");
            found += u32::from(expected);
        }
        assert!((500..19_500).contains(&found), "{found} have one");
    }
}
