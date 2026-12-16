// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' formatters by name (`get_formatter_by_name`), and its plain
//! ones (`RawTokenFormatter`, `NullFormatter`).

use std::fmt::Write as _;

use crate::Token;
use crate::html::HtmlFormatter;
use crate::options::{OptionError, choice};
use crate::terminal::{Terminal256Formatter, TerminalFormatter, console_code};

/// The formatters: Pygments' name, aliases and kind.
const FORMATTERS: &[(&str, &[&str], Which)] = &[
    ("HTML", &["html"], Which::Html),
    ("Text only", &["text", "null"], Which::Null),
    ("Raw tokens", &["raw", "tokens"], Which::Raw),
    ("Terminal", &["terminal", "console"], Which::Terminal),
    (
        "Terminal256",
        &["terminal256", "console256", "256"],
        Which::Terminal256,
    ),
    (
        "TerminalTrueColor",
        &["terminal16m", "console16m", "16m"],
        Which::TrueColor,
    ),
];

#[derive(Clone, Copy)]
enum Which {
    Html,
    Null,
    Raw,
    Terminal,
    Terminal256,
    TrueColor,
}

/// One of Pygments' formatters, chosen by name as `pygmentize -f NAME`
/// chooses it, with its options set as `-O NAME=VALUE` sets them: `html`
/// ([`HtmlFormatter`]); `terminal` (16 colors, by a fixed table of token
/// types; `bg=dark` for a dark background), `terminal256` and
/// `terminal16m` (the colors of a style, as the nearest of xterm's 256 or
/// as they are; `nobold`, `noitalic`, `nounderline` leave those out);
/// `raw` (each token's type and text, as Python writes them, a line each;
/// `error_color=NAME` colors error tokens) and `text` (the text alone).
/// Each writes what Pygments' writes, byte for byte.
///
/// The terminal formatters, as Pygments', write the code's own control
/// characters (an escape, a carriage return) as they are: code from an
/// untrusted source can then change the terminal (its title, colors,
/// what is shown), as `cat` of the file would. `raw` escapes them, and
/// `html` keeps them as characters.
///
/// ```
/// use rubricator::{Formatter, Lexer};
///
/// let mut formatter = Formatter::by_name("terminal256").unwrap();
/// formatter.set("style", "monokai").unwrap();
/// let python = Lexer::by_name("python").unwrap();
/// let colored = formatter.format(python.tokens("pass").iter());
/// assert_eq!(colored, "\x1b[38;5;81mpass\x1b[39m\n");
/// ```
#[derive(Debug, Clone)]
pub struct Formatter(Kind);

#[derive(Debug, Clone)]
enum Kind {
    Html(Box<HtmlFormatter>),
    Null,
    Raw(Raw),
    Terminal(TerminalFormatter),
    Terminal256(Terminal256Formatter),
}

impl Formatter {
    /// The formatter of this name or alias (`get_formatter_by_name`), with
    /// its defaults; none for a formatter of Pygments that rubricator does
    /// not have (`latex`, `rtf`, `svg`, images, ...).
    pub fn by_name(name: &str) -> Option<Formatter> {
        let &(_, _, which) = FORMATTERS
            .iter()
            .find(|(_, aliases, _)| aliases.contains(&name))?;
        Some(Formatter(match which {
            Which::Html => Kind::Html(Box::default()),
            Which::Null => Kind::Null,
            Which::Raw => Kind::Raw(Raw::default()),
            Which::Terminal => Kind::Terminal(TerminalFormatter::default()),
            Which::Terminal256 => Kind::Terminal256(Terminal256Formatter::new(false)),
            Which::TrueColor => Kind::Terminal256(Terminal256Formatter::new(true)),
        }))
    }

    /// The formatters rubricator has: Pygments' name of each and its
    /// aliases (`pygmentize -L formatters`).
    pub fn all() -> impl Iterator<Item = (&'static str, &'static [&'static str])> {
        FORMATTERS.iter().map(|&(name, aliases, _)| (name, aliases))
    }

    /// Sets the option `name` to `value`, given as text as `pygmentize -O`
    /// gives it. Options the formatter does not take are ignored, as
    /// Pygments' formatters ignore them.
    ///
    /// # Errors
    ///
    /// If the value is not one the option takes.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match &mut self.0 {
            Kind::Html(f) => f.set(name, value),
            Kind::Null => Ok(()),
            Kind::Raw(f) => f.set(name, value),
            Kind::Terminal(f) => f.set(name, value),
            Kind::Terminal256(f) => f.set(name, value),
        }
    }

    /// The tokens (as [`crate::Lexer::tokens`] gives them) as the formatter
    /// writes them.
    pub fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        match &self.0 {
            Kind::Html(f) => f.format(tokens),
            Kind::Null => tokens.into_iter().map(|(_, text)| text).collect(),
            Kind::Raw(f) => f.format(tokens),
            Kind::Terminal(f) => f.format(tokens),
            Kind::Terminal256(f) => f.format(tokens),
        }
    }

    /// The style sheet of the formatter (`get_style_defs`): the HTML
    /// formatter's ([`HtmlFormatter::style_defs`]), none for the others.
    pub fn style_defs(&self, selectors: Option<&[&str]>) -> String {
        match &self.0 {
            Kind::Html(f) => f.style_defs(selectors),
            _ => String::new(),
        }
    }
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
        let mut out = String::new();
        for (token, value) in tokens {
            let colored = self
                .error_color
                .as_deref()
                .filter(|_| token == Token::Error);
            if let Some(color) = colored {
                out.push_str(color);
            }
            let _ = write!(out, "Token.{}\t", token.name());
            python_ascii(value, &mut out);
            out.push('\n');
            if colored.is_some() {
                out.push_str(&console_code("reset").unwrap_or_default());
            }
        }
        out
    }
}

/// Python's `ascii(text)`: the text quoted, with `\`, the quote and what is
/// not printable ASCII escaped.
fn python_ascii(text: &str, out: &mut String) {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    out.push(quote);
    for c in text.chars() {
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
    out.push(quote);
}

#[cfg(test)]
mod tests {
    use super::python_ascii;

    #[test]
    fn as_python_writes_it() {
        for (text, want) in [
            ("a'b", "\"a'b\""),
            ("a'b\"", "'a\\'b\"'"),
            ("é\u{2028}😀\x7f\x1b", "'\\xe9\\u2028\\U0001f600\\x7f\\x1b'"),
            ("\\\t\n\r", "'\\\\\\t\\n\\r'"),
        ] {
            let mut out = String::new();
            python_ascii(text, &mut out);
            assert_eq!(out, want);
        }
    }
}
