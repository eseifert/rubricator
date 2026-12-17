// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' SVG formatter (`SvgFormatter`): a `<text>` element per line,
//! with a `<tspan>` per token in its style.

use std::fmt::Write as _;

use crate::Token;
use crate::options::{OptionError, integer, switch};
use crate::output::Output;
use crate::style::Style;

/// Pygments' `SvgFormatter` (`svg`).
#[derive(Debug, Clone)]
pub(crate) struct SvgFormatter {
    style: Style,
    nowrap: bool,
    fontfamily: String,
    fontsize: String,
    xoffset: i64,
    /// Given, or from the font size.
    yoffset: Option<i64>,
    ystep: Option<i64>,
    spacehack: bool,
    linenos: bool,
    linenostart: i64,
    linenostep: i64,
    linenowidth: Option<i64>,
    encoding: String,
    outencoding: String,
}

impl Default for SvgFormatter {
    fn default() -> SvgFormatter {
        SvgFormatter {
            style: Style::default(),
            nowrap: false,
            fontfamily: "monospace".to_owned(),
            fontsize: "14px".to_owned(),
            xoffset: 0,
            yoffset: None,
            ystep: None,
            spacehack: true,
            linenos: false,
            linenostart: 1,
            linenostep: 1,
            linenowidth: None,
            encoding: String::new(),
            outencoding: String::new(),
        }
    }
}

/// A token's text as Pygments writes it into a `<text>`: escaped as
/// Python's `html.escape` does (quotes too), then with `spacehack` its tabs
/// expanded (`expandtabs`: 8 columns, counting the escaped text, a line
/// ending at `\n` and `\r`) and its spaces kept (`&#160;`), into `out`.
fn prepare(text: &str, spacehack: bool, out: &mut String) {
    out.clear();
    if !text.contains('\t') {
        // No columns to count: runs of plain text at once.
        let mut rest = text;
        while let Some(i) = rest
            .bytes()
            .position(|b| matches!(b, b'&' | b'<' | b'>' | b'"' | b'\'' | b' '))
        {
            out.push_str(rest.get(..i).unwrap_or_default());
            out.push_str(match rest.as_bytes().get(i) {
                Some(b'&') => "&amp;",
                Some(b'<') => "&lt;",
                Some(b'>') => "&gt;",
                Some(b'"') => "&quot;",
                Some(b'\'') => "&#x27;",
                _ if spacehack => "&#160;",
                _ => " ",
            });
            rest = rest.get(i + 1..).unwrap_or_default();
        }
        out.push_str(rest);
        return;
    }
    let mut column = 0usize;
    let mut put = |piece: &str, out: &mut String| {
        if !spacehack {
            out.push_str(piece);
            return;
        }
        for c in piece.chars() {
            match c {
                '\t' => {
                    let n = 8 - column % 8;
                    for _ in 0..n {
                        out.push_str("&#160;");
                    }
                    column += n;
                }
                ' ' => {
                    out.push_str("&#160;");
                    column += 1;
                }
                '\n' | '\r' => {
                    out.push(c);
                    column = 0;
                }
                c => {
                    out.push(c);
                    column += 1;
                }
            }
        }
    };
    let mut buffer = [0u8; 4];
    for c in text.chars() {
        let piece = match c {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&#x27;",
            c => c.encode_utf8(&mut buffer),
        };
        put(piece, out);
    }
}

impl SvgFormatter {
    pub(crate) fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            "style" => self.style = crate::style::by_option(value)?,
            "nowrap" => self.nowrap = switch(name, value)?,
            "fontfamily" => value.clone_into(&mut self.fontfamily),
            "fontsize" => value.clone_into(&mut self.fontsize),
            "xoffset" => self.xoffset = integer(name, value)?,
            "yoffset" => self.yoffset = Some(integer(name, value)?),
            "ystep" => self.ystep = Some(integer(name, value)?),
            "spacehack" => self.spacehack = switch(name, value)?,
            "linenos" => self.linenos = switch(name, value)?,
            "linenostart" => self.linenostart = integer(name, value)?,
            "linenostep" => {
                self.linenostep = integer(name, value)?;
                if self.linenostep == 0 {
                    return Err(OptionError("linenostep must not be 0".to_owned()));
                }
            }
            "linenowidth" => self.linenowidth = Some(integer(name, value)?),
            "encoding" => value.clone_into(&mut self.encoding),
            "outencoding" => value.clone_into(&mut self.outencoding),
            _ => {}
        }
        Ok(())
    }

    /// The font size as a number of pixels (`int`, 20 if it is none).
    fn font_pixels(&self) -> i64 {
        let fs = self.fontsize.trim();
        let fs = fs.strip_suffix("px").map_or(fs, str::trim);
        integer("fontsize", fs).unwrap_or(20)
    }

    /// The attributes of a token type's style (`_get_style`): those of the
    /// type or its nearest parent the style has.
    fn attributes(&self, token: &str) -> String {
        let (_, style) = self.style.nearest(token);
        let mut out = String::new();
        if let Some(color) = style.color {
            let _ = write!(out, " fill=\"#{color}\"");
        }
        if style.bold {
            out.push_str(" font-weight=\"bold\"");
        }
        if style.italic {
            out.push_str(" font-style=\"italic\"");
        }
        out
    }

    pub(crate) fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        let pixels = self.font_pixels();
        let x = self.xoffset;
        let mut y = self.yoffset.unwrap_or(pixels);
        let ystep = self.ystep.unwrap_or(pixels.saturating_add(5));
        let width = self.linenowidth.unwrap_or(ystep.saturating_mul(3));
        let mut out = Output::default();
        if !self.nowrap {
            match crate::formatter::output_encoding(&self.encoding, &self.outencoding) {
                "" => out.push_str("<?xml version=\"1.0\"?>\n"),
                e => {
                    let _ = writeln!(out, "<?xml version=\"1.0\" encoding=\"{e}\"?>");
                }
            }
            out.push_str("<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.0//EN\" \"http://www.w3.org/TR/2001/REC-SVG-20010904/DTD/svg10.dtd\">\n");
            out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\">\n");
            let _ = writeln!(
                out,
                "<g font-family=\"{}\" font-size=\"{}\">",
                self.fontfamily, self.fontsize
            );
        }
        let mut counter = i128::from(self.linenostart);
        let step = i128::from(self.linenostep);
        let numbered = |counter: i128| self.linenos && counter % step == 0;
        let counter_style = self.attributes("Comment");
        let mut line_x = i128::from(x);
        let number_x = i128::from(x) + i128::from(width);
        if self.linenos {
            if numbered(counter) {
                let _ = write!(
                    out,
                    "<text x=\"{number_x}\" y=\"{y}\" {counter_style} text-anchor=\"end\">{counter}</text>"
                );
            }
            line_x += i128::from(width) + i128::from(ystep);
            counter += 1;
        }
        let _ = write!(
            out,
            "<text x=\"{line_x}\" y=\"{y}\" xml:space=\"preserve\">"
        );
        let mut spans: Vec<Option<String>> = Vec::new();
        let mut prepared = String::new();
        for (token, value) in tokens {
            let i = token as usize;
            if spans.len() <= i {
                spans.resize(i + 1, None);
            }
            // The opening `<tspan ...>` of the type (none for no style).
            let open = match spans.get_mut(i) {
                Some(Some(a)) => a.as_str(),
                Some(slot) => {
                    let attributes = self.attributes(token.name());
                    let open = if attributes.is_empty() {
                        attributes
                    } else {
                        format!("<tspan{attributes}>")
                    };
                    slot.insert(open).as_str()
                }
                None => "",
            };
            let close = if open.is_empty() { "" } else { "</tspan>" };
            prepare(value, self.spacehack, &mut prepared);
            let mut parts = prepared.split('\n');
            let last = parts.next_back().unwrap_or_default();
            for part in parts {
                out.push_str(open);
                out.push_str(part);
                out.push_str(close);
                y = y.saturating_add(ystep);
                out.push_str("</text>\n");
                if numbered(counter) {
                    let _ = write!(
                        out,
                        "<text x=\"{number_x}\" y=\"{y}\" text-anchor=\"end\" {counter_style}>{counter}</text>"
                    );
                }
                counter += 1;
                let _ = write!(
                    out,
                    "<text x=\"{line_x}\" y=\"{y}\" xml:space=\"preserve\">"
                );
            }
            out.push_str(open);
            out.push_str(last);
            out.push_str(close);
        }
        out.push_str("</text>");
        if !self.nowrap {
            out.push_str("</g></svg>\n");
        }
        out.into()
    }
}
