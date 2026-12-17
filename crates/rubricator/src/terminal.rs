// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' terminal formatters (`TerminalFormatter`,
//! `Terminal256Formatter`, `TerminalTrueColorFormatter`): tokens with ANSI
//! escape sequences, reset at the end of each line.

use std::fmt::Write as _;

use crate::Token;
use crate::options::{OptionError, choice};
use crate::output::Output;
use crate::style::{Style, TokenStyle, parent};

/// `TERMINAL_COLORS`: the colors of token types (and their children) on a
/// light and a dark background, as `ansiformat` takes them (`*x*` bold,
/// `_x_` underlined).
const TERMINAL_COLORS: &[(&str, &str, &str)] = &[
    ("Token", "", ""),
    ("Text.Whitespace", "gray", "brightblack"),
    ("Comment", "gray", "brightblack"),
    ("Comment.Preproc", "cyan", "brightcyan"),
    ("Keyword", "blue", "brightblue"),
    ("Keyword.Type", "cyan", "brightcyan"),
    ("Operator.Word", "magenta", "brightmagenta"),
    ("Name.Builtin", "cyan", "brightcyan"),
    ("Name.Function", "green", "brightgreen"),
    ("Name.Namespace", "_cyan_", "_brightcyan_"),
    ("Name.Class", "_green_", "_brightgreen_"),
    ("Name.Exception", "cyan", "brightcyan"),
    ("Name.Decorator", "brightblack", "gray"),
    ("Name.Variable", "red", "brightred"),
    ("Name.Constant", "red", "brightred"),
    ("Name.Attribute", "cyan", "brightcyan"),
    ("Name.Tag", "brightblue", "brightblue"),
    ("Literal.String", "yellow", "yellow"),
    ("Literal.Number", "blue", "brightblue"),
    ("Generic.Deleted", "brightred", "brightred"),
    ("Generic.Inserted", "green", "brightgreen"),
    ("Generic.Heading", "**", "**"),
    ("Generic.Subheading", "*magenta*", "*brightmagenta*"),
    ("Generic.Prompt", "**", "**"),
    ("Generic.Error", "brightred", "brightred"),
    ("Error", "_brightred_", "_brightred_"),
];

/// The escape sequence of a name of `pygments.console` (`codes`), if it
/// has one.
pub(crate) fn console_code(name: &str) -> Option<String> {
    const COLORS: [(&str, &str); 8] = [
        ("black", "brightblack"),
        ("red", "brightred"),
        ("green", "brightgreen"),
        ("yellow", "brightyellow"),
        ("blue", "brightblue"),
        ("magenta", "brightmagenta"),
        ("cyan", "brightcyan"),
        ("gray", "white"),
    ];
    let code = match name {
        "" => return Some(String::new()),
        "reset" => "39;49;00",
        // `white` is bold, as Pygments overwrites it.
        "bold" | "white" => "01",
        "faint" => "02",
        "standout" => "03",
        "underline" => "04",
        "blink" => "05",
        "overline" => "06",
        _ => {
            let (i, bright) = COLORS.iter().enumerate().find_map(|(i, (dark, light))| {
                (*dark == name)
                    .then_some((i, false))
                    .or_else(|| (*light == name).then_some((i, true)))
            })?;
            let code = 30 + i + if bright { 60 } else { 0 };
            return Some(format!("\x1b[{code}m"));
        }
    };
    Some(format!("\x1b[{code}m"))
}

/// The sequence `ansiformat` writes before text of `attr` (after it comes
/// [`RESET`]).
fn ansi_opening(attr: &str) -> String {
    let mut attr = attr;
    let mut out = String::new();
    for (mark, code) in [('+', "blink"), ('*', "bold"), ('_', "underline")] {
        if attr.len() >= 2 && attr.starts_with(mark) && attr.ends_with(mark) {
            out.push_str(&console_code(code).unwrap_or_default());
            attr = attr.get(1..attr.len() - 1).unwrap_or_default();
        }
    }
    out.push_str(&console_code(attr).unwrap_or_default());
    out
}

/// `codes['reset']`, which ends each piece of colored text.
const RESET: &str = "\x1b[39;49;00m";

/// Python's `str.splitlines(True)`: the lines with their ends (`\n`,
/// `\r`, `\r\n`, `\v`, `\f`, `\x1c` to `\x1e`, `\x85`, `\u2028`, `\u2029`).
fn split_lines(s: &str) -> impl Iterator<Item = &str> {
    let mut rest = s;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let ends = [
            '\n', '\r', '\x0b', '\x0c', '\x1c', '\x1d', '\x1e', '\u{85}', '\u{2028}', '\u{2029}',
        ];
        let end = match rest.find(ends) {
            Some(i) if rest.get(i..).is_some_and(|r| r.starts_with("\r\n")) => i + 2,
            Some(i) => {
                i + rest
                    .get(i..)
                    .and_then(|r| r.chars().next())
                    .map_or(1, char::len_utf8)
            }
            None => rest.len(),
        };
        let line = rest.get(..end).unwrap_or_default();
        rest = rest.get(end..).unwrap_or_default();
        Some(line)
    })
}

/// Line numbers as the terminal formatters write them: `0001: ` before
/// each line, the line end before all but the first.
#[derive(Default)]
struct Numbers(u64);

impl Numbers {
    fn write(&mut self, out: &mut Output) {
        self.0 += 1;
        if self.0 != 1 {
            out.push('\n');
        }
        let _ = write!(out, "{:04}: ", self.0);
    }
}

/// Whether an option given as text is on as Pygments' terminal formatters
/// take `linenos` (`options.get('linenos', False)`): any text but none.
fn given(value: &str) -> bool {
    !value.is_empty()
}

/// Pygments' `TerminalFormatter` (`terminal`, `console`): 16 colors, by a
/// fixed table of token types.
#[derive(Debug, Clone, Default)]
pub(crate) struct TerminalFormatter {
    dark: bool,
    linenos: bool,
}

impl TerminalFormatter {
    pub(crate) fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            "bg" => self.dark = choice(name, value, &["light", "dark"], false)? == "dark",
            "linenos" => self.linenos = given(value),
            _ => {}
        }
        Ok(())
    }

    /// The color of a token type: that of the type or its nearest parent in
    /// the table (`_get_color`).
    fn color(&self, token: Token) -> &'static str {
        let mut name = token.name();
        loop {
            if let Some(&(_, light, dark)) = TERMINAL_COLORS.iter().find(|(n, ..)| *n == name) {
                return if self.dark { dark } else { light };
            }
            match parent(name) {
                Some(p) => name = p,
                None => return "",
            }
        }
    }

    pub(crate) fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        let mut out = Output::default();
        let mut numbers = Numbers::default();
        if self.linenos {
            numbers.write(&mut out);
        }
        // The opening sequence of each token type (none: plain), made once.
        let mut openings: Vec<Option<Option<String>>> = Vec::new();
        for (token, value) in tokens {
            let i = token as usize;
            if openings.len() <= i {
                openings.resize(i + 1, None);
            }
            let opening = match openings.get_mut(i) {
                Some(Some(o)) => o.as_deref(),
                Some(slot) => {
                    let color = self.color(token);
                    slot.insert((!color.is_empty()).then(|| ansi_opening(color)))
                        .as_deref()
                }
                None => None,
            };
            for line in split_lines(value) {
                let text = line.trim_end_matches('\n');
                if let Some(opening) = opening {
                    out.push_str(opening);
                    out.push_str(text);
                    out.push_str(RESET);
                } else {
                    out.push_str(text);
                }
                if line.ends_with('\n') {
                    if self.linenos {
                        numbers.write(&mut out);
                    } else {
                        out.push('\n');
                    }
                }
            }
        }
        if self.linenos {
            out.push('\n');
        }
        out.into()
    }
}

/// The 256 colors of xterm: 16 basic ones, a 6×6×6 cube, 24 grays.
fn xterm_colors() -> impl Iterator<Item = (i32, i32, i32)> {
    const BASIC: [(i32, i32, i32); 16] = [
        (0x00, 0x00, 0x00),
        (0xcd, 0x00, 0x00),
        (0x00, 0xcd, 0x00),
        (0xcd, 0xcd, 0x00),
        (0x00, 0x00, 0xee),
        (0xcd, 0x00, 0xcd),
        (0x00, 0xcd, 0xcd),
        (0xe5, 0xe5, 0xe5),
        (0x7f, 0x7f, 0x7f),
        (0xff, 0x00, 0x00),
        (0x00, 0xff, 0x00),
        (0xff, 0xff, 0x00),
        (0x5c, 0x5c, 0xff),
        (0xff, 0x00, 0xff),
        (0x00, 0xff, 0xff),
        (0xff, 0xff, 0xff),
    ];
    const STEPS: [i32; 6] = [0x00, 0x5f, 0x87, 0xaf, 0xd7, 0xff];
    let step = |i: usize| STEPS.get(i % 6).copied().unwrap_or(0);
    let cube = (0..216).map(move |i| (step(i / 36), step(i / 6), step(i)));
    let grays = (0..24).map(|i| (8 + i * 10, 8 + i * 10, 8 + i * 10));
    BASIC.into_iter().chain(cube).chain(grays)
}

/// The red, green and blue of a color as Pygments keeps it (six hex
/// digits), if it is one.
fn rgb(color: &str) -> Option<(i32, i32, i32)> {
    let v = i32::from_str_radix(color, 16).ok()?;
    Some(((v >> 16) & 0xff, (v >> 8) & 0xff, v & 0xff))
}

/// The index of the xterm color nearest a color (`_closest_color`; 0 for
/// a color that is not one of hex digits, as Pygments takes it).
fn closest(color: &str) -> usize {
    let (r, g, b) = rgb(color).unwrap_or((0, 0, 0));
    let mut best = (257 * 257 * 3, 0);
    for (i, (xr, xg, xb)) in xterm_colors().enumerate() {
        let d = (r - xr).pow(2) + (g - xg).pow(2) + (b - xb).pow(2);
        if d < best.0 {
            best = (d, i);
        }
    }
    best.1
}

/// Pygments' `Terminal256Formatter` (`terminal256`, `console256`, `256`)
/// and `TerminalTrueColorFormatter` (`terminal16m`, `console16m`, `16m`):
/// the colors of a style, as the nearest of xterm's 256 or as they are.
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the switches of Pygments' Terminal256Formatter"
)]
pub(crate) struct Terminal256Formatter {
    true_color: bool,
    style: Style,
    bold: bool,
    underline: bool,
    italic: bool,
    linenos: bool,
}

impl Terminal256Formatter {
    pub(crate) fn new(true_color: bool) -> Terminal256Formatter {
        Terminal256Formatter {
            true_color,
            style: Style::default(),
            bold: true,
            underline: true,
            italic: true,
            linenos: false,
        }
    }

    pub(crate) fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            "style" => self.style = crate::style::by_option(value)?,
            // Given at all, whatever the value (`'nobold' not in options`).
            "nobold" => self.bold = false,
            "nounderline" => self.underline = false,
            "noitalic" => self.italic = false,
            "linenos" => self.linenos = given(value),
            _ => {}
        }
        Ok(())
    }

    /// The sequences that start and end a token of a style
    /// (`EscapeSequence`: `color_string` or `true_color_string`, and
    /// `reset_string`).
    fn sequences(&self, style: TokenStyle) -> (String, String) {
        let mut on: Vec<String> = Vec::new();
        let mut off: Vec<&str> = Vec::new();
        let mut color =
            |c: Option<&str>, layer: &str, reset: &'static str, on: &mut Vec<String>| {
                let Some(c) = c else { return };
                if !self.true_color {
                    on.extend([layer.to_owned(), "5".to_owned(), closest(c).to_string()]);
                    off.push(reset);
                } else if let Some((r, g, b)) = rgb(c) {
                    // None where the color is not one of hex digits.
                    on.extend([
                        layer.to_owned(),
                        "2".to_owned(),
                        r.to_string(),
                        g.to_string(),
                        b.to_string(),
                    ]);
                    off.push(reset);
                }
            };
        color(style.color, "38", "39", &mut on);
        color(style.bgcolor, "48", "49", &mut on);
        let (bold, underline, italic) = (
            self.bold && style.bold,
            self.underline && style.underline,
            self.italic && style.italic,
        );
        for (on_it, code) in [(bold, "01"), (underline, "04"), (italic, "03")] {
            if on_it {
                on.push(code.to_owned());
            }
        }
        if bold || underline || italic {
            off.push("00");
        }
        let escape = |attrs: &[&str]| {
            if attrs.is_empty() {
                String::new()
            } else {
                format!("\x1b[{}m", attrs.join(";"))
            }
        };
        let on: Vec<&str> = on.iter().map(String::as_str).collect();
        (escape(&on), escape(&off))
    }

    /// The sequences of a token type: those of the type or of its nearest
    /// parent the style has (the root not counted), if any.
    fn of(&self, token: Token) -> Option<(String, String)> {
        let (name, style) = self.style.nearest(token.name());
        (name != "Token").then(|| self.sequences(style))
    }

    pub(crate) fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        let mut out = Output::default();
        let mut numbers = Numbers::default();
        if self.linenos {
            numbers.write(&mut out);
        }
        // The sequences of each type, made once.
        let mut sequences: Vec<Option<Option<(String, String)>>> = Vec::new();
        for (token, value) in tokens {
            let i = token as usize;
            if sequences.len() <= i {
                sequences.resize(i + 1, None);
            }
            let found = match sequences.get_mut(i) {
                Some(Some(found)) => found,
                Some(slot) => slot.insert(self.of(token)),
                None => continue,
            };
            let Some((on, off)) = found else {
                out.push_str(value);
                continue;
            };
            let mut parts = value.split('\n');
            let last = parts.next_back().unwrap_or_default();
            for part in parts {
                if !part.is_empty() {
                    out.push_str(on);
                    out.push_str(part);
                    out.push_str(off);
                }
                if self.linenos {
                    numbers.write(&mut out);
                } else {
                    out.push('\n');
                }
            }
            if !last.is_empty() {
                out.push_str(on);
                out.push_str(last);
                out.push_str(off);
            }
        }
        if self.linenos {
            out.push('\n');
        }
        out.into()
    }
}

#[cfg(test)]
mod tests {
    use super::{closest, console_code, split_lines};

    #[test]
    fn as_pygments_does() {
        assert_eq!(closest("ff0000"), 9);
        assert_eq!(closest("000000"), 0);
        assert_eq!(closest("5f87af"), 67);
        assert_eq!(console_code("brightred").as_deref(), Some("\x1b[91m"));
        assert_eq!(console_code("gray").as_deref(), Some("\x1b[37m"));
        assert_eq!(console_code("white").as_deref(), Some("\x1b[01m"));
        let lines: Vec<&str> = split_lines("a\r\nb\x0cc\u{2028}d").collect();
        assert_eq!(lines, ["a\r\n", "b\x0c", "c\u{2028}", "d"]);
    }
}
