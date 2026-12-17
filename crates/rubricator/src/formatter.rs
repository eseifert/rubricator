// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' formatters by name (`get_formatter_by_name`), and its plain
//! ones (`RawTokenFormatter`, `NullFormatter`).

use std::fmt::Write as _;

use crate::html::HtmlFormatter;
use crate::latex::LatexFormatter;
use crate::options::{OptionError, choice};
use crate::output::Output;
use crate::rtf::RtfFormatter;
use crate::svg::SvgFormatter;
use crate::terminal::{Terminal256Formatter, TerminalFormatter, console_code};
use crate::typst::TypstFormatter;
use crate::{Highlighted, Token};

/// A formatter that rubricator has (see [`Formatter::all`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormatterInfo {
    /// Pygments' name (`HTML`; for rubricator's own, `JSON`).
    pub name: &'static str,
    /// The names it is chosen by (`html`).
    pub aliases: &'static [&'static str],
    /// The patterns of the names of the files it writes (`*.html`).
    pub filenames: &'static [&'static str],
    /// What it writes, in a sentence or two (Pygments' words).
    pub description: &'static str,
}

/// A formatter of [`FORMATTERS`] with its kind.
const fn info(
    name: &'static str,
    aliases: &'static [&'static str],
    filenames: &'static [&'static str],
    description: &'static str,
    which: Which,
) -> (FormatterInfo, Which) {
    (
        FormatterInfo {
            name,
            aliases,
            filenames,
            description,
        },
        which,
    )
}

/// The formatters, in the order Pygments lists them by alias.
const FORMATTERS: &[(FormatterInfo, Which)] = &[
    info(
        "HTML",
        &["html"],
        &["*.html", "*.htm"],
        "Format tokens as HTML 4 ``<span>`` tags. By default, the content is enclosed in a ``<pre>`` tag, itself wrapped in a ``<div>`` tag (but see the `nowrap` option). The ``<div>``'s CSS class can be set by the `cssclass` option.",
        Which::Html,
    ),
    info(
        "JSON",
        &["json"],
        &["*.json"],
        "Format tokens as a JSON list of the name of each token's type and its text (rubricator's own; Pygments has none).",
        Which::Json,
    ),
    info(
        "LaTeX",
        &["latex", "tex"],
        &["*.tex"],
        "Format tokens as LaTeX code. This needs the `fancyvrb` and `color` standard packages.",
        Which::Latex,
    ),
    info(
        "RTF",
        &["rtf"],
        &["*.rtf"],
        "Format tokens as RTF markup. This formatter automatically outputs full RTF documents with color information and other useful stuff. Perfect for Copy and Paste into Microsoft(R) Word(R) documents.",
        Which::Rtf,
    ),
    info(
        "SVG",
        &["svg"],
        &["*.svg"],
        "Format tokens as an SVG graphics file.  This formatter is still experimental. Each line of code is a ``<text>`` element with explicit ``x`` and ``y`` coordinates containing ``<tspan>`` elements with the individual token styles.",
        Which::Svg,
    ),
    info(
        "Typst",
        &["typst", "typ"],
        &["*.typ"],
        "Format tokens as Typst code: inline ``raw`` text in the colors of the style, a line break after each line (rubricator's own; Pygments has none).",
        Which::Typst,
    ),
    info(
        "Raw tokens",
        &["raw", "tokens"],
        &["*.raw"],
        "Format tokens as a raw representation for storing token streams.",
        Which::Raw,
    ),
    info(
        "Terminal",
        &["terminal", "console"],
        &[],
        "Format tokens with ANSI color sequences, for output in a text console. Color sequences are terminated at newlines, so that paging the output works correctly.",
        Which::Terminal,
    ),
    info(
        "TerminalTrueColor",
        &["terminal16m", "console16m", "16m"],
        &[],
        "Format tokens with ANSI color sequences, for output in a true-color terminal or console.  Like in `TerminalFormatter` color sequences are terminated at newlines, so that paging the output works correctly.",
        Which::TrueColor,
    ),
    info(
        "Terminal256",
        &["terminal256", "console256", "256"],
        &[],
        "Format tokens with ANSI color sequences, for output in a 256-color terminal or console.  Like in `TerminalFormatter` color sequences are terminated at newlines, so that paging the output works correctly.",
        Which::Terminal256,
    ),
    info(
        "Text only",
        &["text", "null"],
        &["*.txt"],
        "Output the text unchanged without any formatting.",
        Which::Null,
    ),
];

#[derive(Clone, Copy)]
enum Which {
    Html,
    Latex,
    Json,
    Null,
    Raw,
    Rtf,
    Svg,
    Terminal,
    Terminal256,
    TrueColor,
    Typst,
}

/// One of Pygments' formatters, chosen by name as `pygmentize -f NAME`
/// chooses it, with its options set as `-O NAME=VALUE` sets them: `html`
/// ([`HtmlFormatter`]); `latex` (a `Verbatim` environment of fancyvrb with
/// `\PY` commands, its definitions as the style sheet); `terminal` (16 colors, by a fixed table of token
/// types; `bg=dark` for a dark background), `terminal256` and
/// `terminal16m` (the colors of a style, as the nearest of xterm's 256 or
/// as they are; `nobold`, `noitalic`, `nounderline` leave those out);
/// `raw` (each token's type and text, as Python writes them, a line each;
/// `error_color=NAME` colors error tokens), `rtf` (a whole RTF document,
/// for word processors), `svg` (a `<text>` element per line) and `text`
/// (the text alone).
/// Each writes what Pygments' writes, byte for byte. `json`, which Pygments
/// does not have, writes a JSON list of the tokens, each the name of its
/// type and its text (`["Keyword", "def"]`), one a line; `typst`, which it
/// does not have either, writes Typst code: the tokens as inline `raw`
/// text in the colors of a style, with `style`, `full` (a page as large as
/// the code), `nobackground`, `linenos`, `linenostart` and `tabsize`.
///
/// The terminal formatters, as Pygments', write the code's own control
/// characters (an escape, a carriage return) as they are: code from an
/// untrusted source can then change the terminal (its title, colors,
/// what is shown), as `cat` of the file would. `raw` and `json` escape
/// them, and `html` keeps them as characters.
///
/// ```
/// use rubricator::{Formatter, Lexer};
///
/// let mut formatter = Formatter::by_name("terminal256").unwrap();
/// formatter.set("style", "monokai").unwrap();
/// let python = Lexer::by_name("python").unwrap();
/// let colored = formatter.format(python.tokens("pass").iter());
/// assert_eq!(colored, "\x1b[38;5;81mpass\x1b[39m\n");
/// let json = Formatter::by_name("json").unwrap().format(python.tokens("pass").iter());
/// assert_eq!(json, "[\n[\"Keyword\", \"pass\"],\n[\"Text.Whitespace\", \"\\n\"]\n]\n");
/// ```
#[derive(Debug, Clone)]
pub struct Formatter {
    kind: Kind,
    info: FormatterInfo,
}

#[derive(Debug, Clone)]
enum Kind {
    Html(Box<HtmlFormatter>),
    Latex(Box<LatexFormatter>),
    Json,
    Null,
    Raw(Raw),
    Rtf(Box<RtfFormatter>),
    Svg(Box<SvgFormatter>),
    Terminal(TerminalFormatter),
    Terminal256(Terminal256Formatter),
    Typst(Box<TypstFormatter>),
}

impl Formatter {
    /// The formatter of this name or alias (`get_formatter_by_name`), with
    /// its defaults; none for a formatter of Pygments that rubricator does
    /// not have (`latex`, `rtf`, `svg`, images, ...).
    pub fn by_name(name: &str) -> Option<Formatter> {
        let &(info, which) = FORMATTERS
            .iter()
            .find(|(info, _)| info.aliases.contains(&name))?;
        Some(Formatter::of(info, which))
    }

    /// The formatter for a file of this name (`get_formatter_for_filename`:
    /// HTML for `*.html`), if there is one.
    pub fn for_filename(path: &str) -> Option<Formatter> {
        let name: Vec<char> = path
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(path)
            .chars()
            .collect();
        let &(info, which) = FORMATTERS.iter().find(|(info, _)| {
            info.filenames.iter().any(|p| {
                let p: Vec<char> = p.chars().collect();
                crate::fnmatch(&p, &name)
            })
        })?;
        Some(Formatter::of(info, which))
    }

    /// The formatter of a kind, with its defaults.
    fn of(info: FormatterInfo, which: Which) -> Formatter {
        let kind = match which {
            Which::Html => Kind::Html(Box::default()),
            Which::Latex => Kind::Latex(Box::default()),
            Which::Json => Kind::Json,
            Which::Null => Kind::Null,
            Which::Raw => Kind::Raw(Raw::default()),
            Which::Rtf => Kind::Rtf(Box::default()),
            Which::Svg => Kind::Svg(Box::default()),
            Which::Terminal => Kind::Terminal(TerminalFormatter::default()),
            Which::Terminal256 => Kind::Terminal256(Terminal256Formatter::new(false)),
            Which::TrueColor => Kind::Terminal256(Terminal256Formatter::new(true)),
            Which::Typst => Kind::Typst(Box::default()),
        };
        Formatter { kind, info }
    }

    /// Which formatter it is: its name, aliases and the like.
    pub fn info(&self) -> FormatterInfo {
        self.info
    }

    /// The formatters rubricator has (`pygmentize -L formatters`).
    pub fn all() -> impl Iterator<Item = FormatterInfo> {
        FORMATTERS.iter().map(|&(info, _)| info)
    }

    /// Sets the option `name` to `value`, given as text as `pygmentize -O`
    /// gives it. Options the formatter does not take are ignored, as
    /// Pygments' formatters ignore them.
    ///
    /// # Errors
    ///
    /// If the value is not one the option takes.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match &mut self.kind {
            Kind::Html(f) => f.set(name, value),
            Kind::Latex(f) => f.set(name, value),
            Kind::Json | Kind::Null => Ok(()),
            Kind::Raw(f) => f.set(name, value),
            Kind::Rtf(f) => f.set(name, value),
            Kind::Svg(f) => f.set(name, value),
            Kind::Terminal(f) => f.set(name, value),
            Kind::Terminal256(f) => f.set(name, value),
            Kind::Typst(f) => f.set(name, value),
        }
    }

    /// The tokens (as [`crate::Lexer::tokens`] gives them) as the formatter
    /// writes them.
    pub fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        match &self.kind {
            Kind::Html(f) => f.format(tokens),
            Kind::Latex(f) => f.format(tokens),
            Kind::Json => json(tokens),
            Kind::Null => text(tokens),
            Kind::Raw(f) => f.format(tokens),
            Kind::Rtf(f) => f.format(tokens),
            Kind::Svg(f) => f.format(tokens),
            Kind::Terminal(f) => f.format(tokens),
            Kind::Terminal256(f) => f.format(tokens),
            Kind::Typst(f) => f.format(tokens),
        }
    }

    /// The output of [`Formatter::format`] for code as [`crate::Lexer::tokens`]
    /// gives it: the same, written faster where knowing the tokens are
    /// pieces of one text helps (the plain formatter copies the text whole).
    pub fn format_highlighted(&self, highlighted: &Highlighted<'_>) -> String {
        match &self.kind {
            Kind::Null => highlighted.covered().to_owned(),
            _ => self.format(highlighted.iter()),
        }
    }

    /// The style sheet of the formatter (`get_style_defs`): the HTML
    /// formatter's ([`HtmlFormatter::style_defs`]), the LaTeX formatter's
    /// commands (which take no selectors), none for the others.
    pub fn style_defs(&self, selectors: Option<&[&str]>) -> String {
        match &self.kind {
            Kind::Html(f) => f.style_defs(selectors),
            Kind::Latex(f) => f.style_defs(),
            _ => String::new(),
        }
    }
}

/// The encoding a formatter's output says it has (Pygments' `Formatter`):
/// `outencoding` over `encoding`, `guess` and `chardet` UTF-8; empty for
/// none.
pub(crate) fn output_encoding<'a>(encoding: &'a str, outencoding: &'a str) -> &'a str {
    match (outencoding, encoding) {
        ("", "guess" | "chardet") => "utf-8",
        ("", e) | (e, _) => e,
    }
}

/// The text of the tokens.
fn text<'a>(tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
    let mut out = Output::default();
    for (_, text) in tokens {
        out.push_str(text);
    }
    out.into()
}

/// The tokens as a JSON list, one a line: `["Keyword", "def"]`.
fn json<'a>(tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
    let mut out = Output::default();
    out.push('[');
    for (i, (token, text)) in tokens.into_iter().enumerate() {
        out.push_str(if i == 0 { "\n[\"" } else { ",\n[\"" });
        out.push_str(token.name());
        out.push_str("\", \"");
        for c in text.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                // Other control characters, and the line ends that
                // JavaScript does not take in strings.
                c if c < ' ' || c == '\u{2028}' || c == '\u{2029}' => {
                    let _ = write!(out, "\\u{:04x}", u32::from(c));
                }
                c => out.push(c),
            }
        }
        out.push_str("\"]");
    }
    out.push_str("\n]\n");
    out.into()
}

/// Pygments' `RawTokenFormatter`.
#[derive(Debug, Clone, Default)]
struct Raw {
    /// The escape sequence that starts an error token's line, if any.
    error_color: Option<String>,
}

impl Raw {
    fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            // Given without a value (`-O error_color`), red.
            "error_color" => {
                let color = if value == "True" { "red" } else { value };
                self.error_color =
                    Some(console_code(color).ok_or_else(|| {
                        OptionError(format!("Invalid color {value:?} specified"))
                    })?);
            }
            "compress" => {
                // Pygments compresses with gzip or bzip2, which rubricator
                // does not.
                if !matches!(
                    choice(name, value, &["", "none", "gz", "bz2"], false)?,
                    "" | "none"
                ) {
                    return Err(OptionError(format!("compress={value} is not supported")));
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        let mut out = Output::default();
        for (token, value) in tokens {
            let colored = self
                .error_color
                .as_deref()
                .filter(|_| token == Token::Error);
            if let Some(color) = colored {
                out.push_str(color);
            }
            out.push_str("Token.");
            out.push_str(token.name());
            out.push('\t');
            python_ascii(value, &mut out);
            out.push('\n');
            if colored.is_some() {
                out.push_str(&console_code("reset").unwrap_or_default());
            }
        }
        out.into()
    }
}

/// Python's `ascii(text)`: the text quoted, with `\`, the quote and what is
/// not printable ASCII escaped.
fn python_ascii(text: &str, out: &mut Output) {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    out.push(quote);
    // Runs of printable ASCII but `\` and the quote at once.
    let plain = |b: u8| (b' '..=b'~').contains(&b) && b != b'\\' && char::from(b) != quote;
    let mut rest = text;
    while let Some(i) = rest.bytes().position(|b| !plain(b)) {
        out.push_str(rest.get(..i).unwrap_or_default());
        let tail = rest.get(i..).unwrap_or_default();
        let c = tail.chars().next().unwrap_or_default();
        rest = tail.get(c.len_utf8()..).unwrap_or_default();
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            ' '..='~' => out.push(c),
            c => {
                let n = u32::from(c);
                let _ = match n {
                    0..=0xff => write!(out, "\\x{n:02x}"),
                    0x100..=0xffff => write!(out, "\\u{n:04x}"),
                    _ => write!(out, "\\U{n:08x}"),
                };
            }
        }
    }
    out.push_str(rest);
    out.push(quote);
}

#[cfg(test)]
mod tests {
    use super::{Output, json, python_ascii};
    use crate::Token;

    #[test]
    fn json_escapes_what_it_must() {
        let tokens = [
            (Token::Text, "a\"\\\n\x1b\u{2028}é"),
            (Token::Keyword, "if"),
        ];
        assert_eq!(
            json(tokens),
            "[\n[\"Text\", \"a\\\"\\\\\\n\\u001b\\u2028é\"],\n[\"Keyword\", \"if\"]\n]\n"
        );
        assert_eq!(json([]), "[\n]\n");
    }

    #[test]
    fn as_python_writes_it() {
        for (text, want) in [
            ("a'b", "\"a'b\""),
            ("a'b\"", "'a\\'b\"'"),
            ("é\u{2028}😀\x7f\x1b", "'\\xe9\\u2028\\U0001f600\\x7f\\x1b'"),
            ("\\\t\n\r", "'\\\\\\t\\n\\r'"),
        ] {
            let mut out = Output::default();
            python_ascii(text, &mut out);
            assert_eq!(out.as_str(), want);
        }
    }
}
