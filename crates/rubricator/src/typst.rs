// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A Typst formatter, rubricator's own (Pygments has none): code mode that
//! lays the tokens out as inline `raw` text in the colors of a style.
//!
//! ```typst
//! #block(fill: rgb("#f8f8f8"), inset: 0.6em, width: 100%, {
//! text(fill: rgb("#008000"), weight: "bold", raw("def")); raw(" "); ...
//! })
//! ```
//!
//! The text of each run of tokens that look alike is a `raw` element
//! (spaces kept, in the document's font for code), in a `text` with their
//! color, weight and slant,
//! `underline`d and `highlight`ed where its style says so; `linebreak()`
//! ends each line. Tabs are expanded to their columns first, as `raw` would
//! expand them from the start of each token. The text is a Typst string:
//! `\` and `"` are escaped, and control characters written as `\u{...}`.

use std::fmt::Write as _;

use crate::Token;
use crate::options::{OptionError, integer, switch};
use crate::output::Output;
use crate::style::{Style, TokenStyle};

/// The Typst formatter (`typst`, `typ`).
#[derive(Debug, Clone)]
pub(crate) struct TypstFormatter {
    style: Style,
    /// A whole document: a page as large as the code, of its background.
    full: bool,
    nobackground: bool,
    linenos: bool,
    linenostart: i64,
    tabsize: usize,
}

impl Default for TypstFormatter {
    fn default() -> TypstFormatter {
        TypstFormatter {
            style: Style::default(),
            full: false,
            nobackground: false,
            linenos: false,
            linenostart: 1,
            tabsize: 8,
        }
    }
}

/// A Typst color (`rgb("#rrggbb")`) of a color as styles keep it
/// (hexadecimal digits, without `#`).
fn rgb(color: &str) -> String {
    format!("rgb(\"#{color}\")")
}

/// The digits of a color of a style's own (`#f8f8f8`, `#fff`), none for
/// CSS's words (`inherit`, `transparent`) and anything else.
fn hex(color: &str) -> Option<&str> {
    let digits = color.strip_prefix('#')?;
    (matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then_some(digits)
}

/// `text` as a Typst string, quotes included, into `out`.
fn string(text: &str, out: &mut Output) {
    out.push('"');
    let mut rest = text;
    while let Some(i) = rest
        .bytes()
        .position(|b| b == b'\\' || b == b'"' || b < 0x20 || b == 0x7f)
    {
        out.push_str(rest.get(..i).unwrap_or_default());
        match rest.as_bytes().get(i) {
            Some(b'\\') => out.push_str("\\\\"),
            Some(b'"') => out.push_str("\\\""),
            Some(&b) => {
                let _ = write!(out, "\\u{{{b:x}}}");
            }
            None => {}
        }
        rest = rest.get(i + 1..).unwrap_or_default();
    }
    out.push_str(rest);
    out.push('"');
}

/// What comes before and after a token's `raw(...)` in its style: the
/// calls it is in, innermost last (`highlight(...)`, `underline(...)`,
/// `text(...)`), and their closing parentheses.
fn wrapping(style: TokenStyle) -> (String, String) {
    let mut before = String::new();
    let mut calls = 0;
    if let Some(bg) = style.bgcolor {
        let _ = write!(before, "highlight(fill: {}, ", rgb(bg));
        calls += 1;
    }
    if style.underline {
        before.push_str("underline(");
        calls += 1;
    }
    let mut text = Vec::new();
    if let Some(color) = style.color {
        text.push(format!("fill: {}", rgb(color)));
    }
    if style.bold {
        text.push("weight: \"bold\"".to_owned());
    }
    if style.italic {
        text.push("style: \"italic\"".to_owned());
    }
    if !text.is_empty() {
        let _ = write!(before, "text({}, ", text.join(", "));
        calls += 1;
    }
    (before, ")".repeat(calls))
}

impl TypstFormatter {
    pub(crate) fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            "style" => self.style = crate::style::by_option(value)?,
            "full" => self.full = switch(name, value)?,
            "nobackground" => self.nobackground = switch(name, value)?,
            "linenos" => self.linenos = switch(name, value)?,
            "linenostart" => self.linenostart = integer(name, value)?,
            "tabsize" => {
                let n = integer(name, value)?;
                self.tabsize = usize::try_from(n)
                    .ok()
                    .filter(|&n| n > 0 && n <= 64)
                    .ok_or_else(|| OptionError(format!("tabsize must be 1 to 64, not {n}")))?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        let mut out = Output::default();
        let background = hex(self.style.background_color()).filter(|_| !self.nobackground);
        if self.full {
            out.push_str("#set page(width: auto, height: auto, margin: 1em");
            if let Some(bg) = background {
                let _ = write!(out, ", fill: {}", rgb(bg));
            }
            out.push_str(")\n#{\n");
        } else if let Some(bg) = background {
            let _ = writeln!(
                out,
                "#block(fill: {}, inset: 0.6em, width: 100%, {{",
                rgb(bg)
            );
        } else {
            out.push_str("#{\n");
        }
        // The distinct wrappings, and for each token type the number of its
        // own, made once: tokens of one wrapping in a row are one `raw`.
        let mut styles: Vec<(String, String)> = Vec::new();
        let mut wrappings: Vec<Option<usize>> = Vec::new();
        let mut lines = Lines::new(self);
        for (token, value) in tokens {
            let i = token as usize;
            if wrappings.len() <= i {
                wrappings.resize(i + 1, None);
            }
            let style = match wrappings.get_mut(i) {
                Some(Some(n)) => *n,
                Some(slot) => {
                    let w = wrapping(self.style.nearest(token.name()).1);
                    let n = styles.iter().position(|s| *s == w).unwrap_or_else(|| {
                        styles.push(w);
                        styles.len() - 1
                    });
                    *slot.insert(n)
                }
                None => 0,
            };
            let mut parts = value.split('\n');
            lines.piece(parts.next().unwrap_or_default(), style, &styles, &mut out);
            for part in parts {
                lines.end(&styles, &mut out);
                lines.piece(part, style, &styles, &mut out);
            }
        }
        lines.flush(&styles, &mut out);
        if lines.open {
            out.push('\n');
        }
        out.push_str(if background.is_some() && !self.full {
            "})\n"
        } else {
            "}\n"
        });
        out.into()
    }
}

/// The lines as they are written: where the current one is.
struct Lines<'f> {
    formatter: &'f TypstFormatter,
    /// The number of the current line.
    number: i64,
    /// The column the next text starts at (for tabs).
    column: usize,
    /// Whether the current line has begun (its number written, if any).
    open: bool,
    /// The wrapping of line numbers (made at the first).
    numbers: Option<(String, String)>,
    /// The text not written yet, of the wrapping `run`, tabs expanded.
    run: Option<usize>,
    text: String,
}

impl<'f> Lines<'f> {
    fn new(formatter: &'f TypstFormatter) -> Self {
        Lines {
            formatter,
            number: formatter.linenostart,
            column: 0,
            open: false,
            numbers: None,
            run: None,
            text: String::new(),
        }
    }

    /// Begins the line if it has not begun.
    fn begin(&mut self, out: &mut Output) {
        if self.open {
            return;
        }
        self.open = true;
        if !self.formatter.linenos {
            return;
        }
        let (before, after) = self.numbers.get_or_insert_with(|| {
            let style = self.formatter.style;
            wrapping(TokenStyle {
                color: hex(style.line_number_color()),
                ..TokenStyle::default()
            })
        });
        out.push_str(before);
        let _ = write!(out, "raw(\"{:>4} \")", self.number);
        out.push_str(after);
        out.push_str("; ");
    }

    /// A piece of a token within a line, in the wrapping `style`: added to
    /// the run if it is of the same.
    fn piece(&mut self, text: &str, style: usize, styles: &[(String, String)], out: &mut Output) {
        if text.is_empty() {
            return;
        }
        self.begin(out);
        if self.run != Some(style) {
            self.flush(styles, out);
            self.run = Some(style);
        }
        self.expand(text);
    }

    /// Writes the run.
    fn flush(&mut self, styles: &[(String, String)], out: &mut Output) {
        let Some(style) = self.run.take() else {
            return;
        };
        let (before, after) = styles
            .get(style)
            .map_or(("", ""), |(b, a)| (b.as_str(), a.as_str()));
        out.push_str(before);
        out.push_str("raw(");
        string(&self.text, out);
        out.push(')');
        out.push_str(after);
        out.push_str("; ");
        self.text.clear();
    }

    /// Ends the line.
    fn end(&mut self, styles: &[(String, String)], out: &mut Output) {
        self.begin(out);
        self.flush(styles, out);
        out.push_str("linebreak()\n");
        self.open = false;
        self.column = 0;
        self.number = self.number.saturating_add(1);
    }

    /// Adds `text` to the run, its tabs expanded from the current column.
    fn expand(&mut self, text: &str) {
        let size = self.formatter.tabsize;
        if !text.contains('\t') {
            self.column += text.chars().count();
            self.text.push_str(text);
            return;
        }
        for c in text.chars() {
            if c == '\t' {
                let n = size - self.column % size;
                self.text.extend(std::iter::repeat_n(' ', n));
                self.column += n;
            } else {
                self.text.push(c);
                self.column += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TypstFormatter, wrapping};
    use crate::Token;
    use crate::style::TokenStyle;

    #[test]
    fn writes_typst_code() {
        let mut f = TypstFormatter::default();
        f.set("nobackground", "True").unwrap();
        let tokens = [
            (Token::Keyword, "def"),
            (Token::Text, " "),
            (Token::NameFunction, "f\"\\\x1b"),
            (Token::Text, "\n\tx\n"),
        ];
        assert_eq!(
            f.format(tokens),
            "#{\ntext(fill: rgb(\"#008000\"), weight: \"bold\", raw(\"def\")); raw(\" \"); \
             text(fill: rgb(\"#0000FF\"), raw(\"f\\\"\\\\\\u{1b}\")); linebreak()\n\
             raw(\"        x\"); linebreak()\n}\n"
        );
    }

    #[test]
    fn joins_tokens_that_look_alike() {
        let mut f = TypstFormatter::default();
        f.set("nobackground", "True").unwrap();
        let tokens = [
            (Token::Name, "f"),
            (Token::Punctuation, "("),
            (Token::Text, ")"),
        ];
        assert_eq!(f.format(tokens), "#{\nraw(\"f()\"); \n}\n");
    }

    #[test]
    fn numbers_lines_and_fills_the_page() {
        let mut f = TypstFormatter::default();
        f.set("full", "True").unwrap();
        f.set("linenos", "True").unwrap();
        f.set("linenostart", "9").unwrap();
        let tokens = [(Token::Name, "a\n\nb\n")];
        assert_eq!(
            f.format(tokens),
            "#set page(width: auto, height: auto, margin: 1em, fill: rgb(\"#f8f8f8\"))\n#{\n\
             raw(\"   9 \"); raw(\"a\"); linebreak()\n\
             raw(\"  10 \"); linebreak()\n\
             raw(\"  11 \"); raw(\"b\"); linebreak()\n}\n"
        );
        f.set("full", "False").unwrap();
        f.set("linenos", "False").unwrap();
        assert!(
            f.format(tokens)
                .starts_with("#block(fill: rgb(\"#f8f8f8\"), inset: 0.6em, width: 100%, {\n")
        );
        assert!(f.format(tokens).ends_with("})\n"));
    }

    #[test]
    fn wraps_text_as_its_style_says() {
        let style = TokenStyle {
            color: Some("ff0000"),
            bgcolor: Some("000000"),
            italic: true,
            underline: true,
            ..TokenStyle::default()
        };
        assert_eq!(
            wrapping(style),
            (
                "highlight(fill: rgb(\"#000000\"), underline(text(fill: rgb(\"#ff0000\"), style: \"italic\", ".to_owned(),
                ")))".to_owned()
            )
        );
        assert_eq!(super::hex("#fff"), Some("fff"));
        assert_eq!(super::hex("inherit"), None);
        assert_eq!(super::hex("#ggg"), None);
    }
}
