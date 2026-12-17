// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' RTF formatter (`RtfFormatter`): a whole RTF document, the
//! style's colors in its color table.

use std::fmt::Write as _;

use crate::Token;
use crate::custom::is_space;
use crate::options::{OptionError, integer, switch};
use crate::output::Output;
use crate::style::{Style, TokenStyle};

/// Pygments' `RtfFormatter` (`rtf`).
#[derive(Debug, Clone)]
pub(crate) struct RtfFormatter {
    style: Style,
    fontface: String,
    fontsize: i64,
    linenos: bool,
    lineno_fontsize: Option<i64>,
    lineno_padding: i64,
    linenostart: u64,
    linenostep: u64,
    hl_linenostart: bool,
    hl_color: String,
    /// As given (`hl_lines`): applied with `hl_linenostart` when formatting.
    hl_lines: Vec<i64>,
    lineno_color: String,
}

impl Default for RtfFormatter {
    fn default() -> RtfFormatter {
        RtfFormatter {
            style: Style::default(),
            fontface: String::new(),
            fontsize: 0,
            linenos: false,
            lineno_fontsize: None,
            lineno_padding: 2,
            linenostart: 1,
            linenostep: 1,
            hl_linenostart: false,
            hl_color: String::new(),
            hl_lines: Vec::new(),
            lineno_color: String::new(),
        }
    }
}

/// `_escape`: `\`, `{` and `}`.
fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('{', "\\{")
        .replace('}', "\\}")
}

/// `_escape_text`: escaped, characters beyond ASCII as `{\uN}` (two of them
/// for characters beyond 16 bits), line ends as `\par`.
fn escape_text(text: &str, out: &mut Output) {
    for c in text.chars() {
        let n = u32::from(c);
        match c {
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '\n' => out.push_str("\\par"),
            _ if n < 0x80 => out.push(c),
            _ if n < 0x1_0000 => {
                let _ = write!(out, "{{\\u{n}}}");
            }
            _ => {
                let high = 0xd7c0 + (n >> 10);
                let low = 0xdc00 + (n & 0x3ff);
                let _ = write!(out, "{{\\u{high}}}{{\\u{low}}}");
            }
        }
    }
}

/// `hex_to_rtf_color`: a color (`#ff8000` or `ff8000`) in the color table.
fn rtf_color(color: &str) -> String {
    let hex = color.strip_prefix('#').unwrap_or(color);
    let part = |i: usize| {
        hex.get(i..i + 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok())
            .unwrap_or(0)
    };
    format!("\\red{}\\green{}\\blue{};", part(0), part(2), part(4))
}

impl RtfFormatter {
    pub(crate) fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            "style" => self.style = crate::style::by_option(value)?,
            "fontface" => value.clone_into(&mut self.fontface),
            "fontsize" => self.fontsize = integer(name, value)?,
            "linenos" => self.linenos = switch(name, value)?,
            "lineno_fontsize" => self.lineno_fontsize = Some(integer(name, value)?),
            "lineno_padding" => self.lineno_padding = integer(name, value)?,
            "linenostart" => self.linenostart = integer(name, value)?.unsigned_abs(),
            "linenostep" => {
                self.linenostep = integer(name, value)?.unsigned_abs();
                if self.linenostep == 0 {
                    return Err(OptionError("linenostep must not be 0".to_owned()));
                }
            }
            "hl_linenostart" => self.hl_linenostart = switch(name, value)?,
            "hl_color" => value.clone_into(&mut self.hl_color),
            // `get_list_opt`, without what `int` does not take.
            "hl_lines" => {
                self.hl_lines = value
                    .split(is_space)
                    .filter(|n| !n.is_empty())
                    .filter_map(|n| integer(name, n).ok())
                    .collect();
            }
            "lineno_color" => value.clone_into(&mut self.lineno_color),
            _ => {}
        }
        Ok(())
    }

    /// The color of line numbers: given, else the style's (bright black
    /// where it inherits).
    fn lineno_color(&self) -> &str {
        if !self.lineno_color.is_empty() {
            &self.lineno_color
        } else if self.style.line_number_color() == "inherit" {
            "555555"
        } else {
            self.style.line_number_color()
        }
    }

    /// The color of highlighted lines: given, else the style's.
    fn hl_color(&self) -> &str {
        if self.hl_color.is_empty() {
            self.style.highlight_color()
        } else {
            &self.hl_color
        }
    }

    /// The lines to highlight, counted from 1 (or from `linenostart`).
    fn hl_lines(&self) -> Vec<i128> {
        self.hl_lines
            .iter()
            .map(|&n| {
                let n = i128::from(n);
                if self.hl_linenostart {
                    n - i128::from(self.linenostart) + 1
                } else {
                    n
                }
            })
            .collect()
    }

    /// The colors of the color table, each once, in Pygments' order
    /// (`_create_color_mapping`).
    fn colors(&self, hl: bool) -> Vec<String> {
        let mut colors: Vec<String> = Vec::new();
        let mut add = |c: &str| {
            if !c.is_empty() && !colors.iter().any(|x| x == c) {
                colors.push(c.to_owned());
            }
        };
        if self.linenos {
            add(self.lineno_color());
        }
        if hl {
            add(self.hl_color());
        }
        for &name in self.style.types() {
            let s = self.style.resolve(name);
            for c in [s.color, s.bgcolor, s.border].into_iter().flatten() {
                add(c);
            }
        }
        colors
    }

    /// The style of a token type: that of the type or its nearest parent
    /// the style has.
    fn token_style(&self, token: Token) -> TokenStyle {
        self.style.nearest(token.name()).1
    }

    /// The opening of a token's group (`{\cf1\b `), empty for none.
    fn opening(style: TokenStyle, index: &impl Fn(&str) -> usize) -> String {
        let mut s = String::new();
        if let Some(c) = style.bgcolor {
            let _ = write!(s, "\\cb{}", index(c));
        }
        if let Some(c) = style.color {
            let _ = write!(s, "\\cf{}", index(c));
        }
        if style.bold {
            s.push_str("\\b");
        }
        if style.italic {
            s.push_str("\\i");
        }
        if style.underline {
            s.push_str("\\ul");
        }
        if let Some(c) = style.border {
            let _ = write!(s, "\\chbrdr\\chcfpat{}", index(c));
        }
        s
    }

    pub(crate) fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        let hl_lines = self.hl_lines();
        let colors = self.colors(!hl_lines.is_empty());
        let index = |c: &str| colors.iter().position(|x| x == c).map_or(0, |i| i + 1);
        let mut out = Output::default();
        out.push_str("{\\rtf1\\ansi\\uc0\\deff0{\\fonttbl{\\f0\\fmodern\\fprq1\\fcharset0");
        if !self.fontface.is_empty() {
            out.push(' ');
            out.push_str(&escape(&self.fontface));
        }
        out.push_str(";}}\n{\\colortbl;\n");
        for c in &colors {
            out.push_str(&rtf_color(c));
            out.push('\n');
        }
        out.push_str("}\n\\f0\\sa0\n");
        if self.fontsize != 0 {
            let _ = writeln!(out, "\\fs{}", self.fontsize);
        }
        out.push_str("\\dntblnsbdb\n");
        // Tokens split at line ends (`_split_tokens_on_newlines`; an empty
        // one stays), all of them first where line numbers need their
        // count.
        let split = tokens.into_iter().flat_map(|(token, value)| {
            value
                .split_inclusive('\n')
                .chain(value.is_empty().then_some(value))
                .map(move |part| (token, part))
        });
        let start = i128::from(self.linenostart);
        let (lines, width): (Box<dyn Iterator<Item = (Token, &str)>>, usize) = if self.linenos {
            let all: Vec<(Token, &str)> = split.collect();
            let count = all.iter().filter(|(_, v)| v.ends_with('\n')).count();
            let width = (count as i128 + start - 1).to_string().len();
            (Box::new(all.into_iter()), width)
        } else {
            (Box::new(split), 0)
        };
        let lineno_fontsize = self.lineno_fontsize.unwrap_or(self.fontsize);
        let padding = " ".repeat(usize::try_from(self.lineno_padding).unwrap_or(0));
        let lineno_index = index(self.lineno_color());
        let hl_index = index(self.hl_color());
        let mut openings: Vec<Option<String>> = Vec::new();
        let mut lineno: i128 = 1;
        let mut new_line = true;
        for (token, value) in lines {
            if new_line && hl_lines.contains(&lineno) {
                let _ = write!(out, "{{\\highlight{hl_index} ");
            }
            if new_line && self.linenos {
                let shown = if (lineno - start + 1) % i128::from(self.linenostep) == 0 {
                    format!("{:>width$}", lineno + start - 1)
                } else {
                    " ".repeat(width)
                };
                if lineno_fontsize == self.fontsize {
                    let _ = write!(out, "{{\\cf{lineno_index} {shown}{padding}}}");
                } else {
                    let _ = write!(
                        out,
                        "{{\\fs{lineno_fontsize} \\cf{lineno_index} {shown}{padding}}}"
                    );
                }
            }
            let i = token as usize;
            if openings.len() <= i {
                openings.resize(i + 1, None);
            }
            let opening = match openings.get_mut(i) {
                Some(Some(o)) => o.as_str(),
                Some(slot) => slot
                    .insert(Self::opening(self.token_style(token), &index))
                    .as_str(),
                None => "",
            };
            if !opening.is_empty() {
                let _ = write!(out, "{{{opening} ");
            }
            escape_text(value, &mut out);
            if !opening.is_empty() {
                out.push('}');
            }
            new_line = false;
            if value.ends_with('\n') {
                if hl_lines.contains(&lineno) {
                    out.push('}');
                }
                out.push('\n');
                new_line = true;
                lineno += 1;
            }
        }
        out.push_str("}\n");
        out.into()
    }
}
