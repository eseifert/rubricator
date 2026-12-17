// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' HTML formatter (`HtmlFormatter`).

use std::fmt::Write as _;

use crate::Token;
use crate::custom::is_space;
use crate::options::{OptionError, integer, switch};
use crate::output::Output;
use crate::style::{Style, TokenStyle, class, is_standard, parent};

/// Pygments' HTML formatter (`HtmlFormatter`), with the options it takes
/// as `pygmentize -f html -O NAME=VALUE` takes them. It writes the tokens
/// as Pygments' `highlight(code, lexer, HtmlFormatter(...))` does, byte for
/// byte: their text escaped (`&`, `<` and `>`), in `span`s with the
/// classes of their types (or the styles, with `noclasses`), within a `pre`
/// and a `div`.
///
/// | Option | Default | What it does |
/// |---|---|---|
/// | `style` | `default` | the style (see [`Style`]) |
/// | `cssclass` | `highlight` | the class of the `div` around the code, before the classes of the style sheet if given |
/// | `classprefix` | none | text before each class of a token type |
/// | `noclasses` | off | each token's style in its `span`, not a class |
/// | `nobackground` | off | leaves the style's background out (of the style sheet, and of the `div` with `noclasses`) |
/// | `nowrap` | off | only the lines of tokens, without `pre`, `div`, line numbers, anchors |
/// | `full` | off | a whole HTML document, with the style sheet in it |
/// | `title` | none | the title of that document |
/// | `encoding`, `outencoding` | none | the encoding the document says it has (the output is text all the same) |
/// | `cssfile` | none | the style sheet that document links to, in place of its own (the library does not write it) |
/// | `cssstyles` | none | the CSS of the `div` |
/// | `prestyles` | none | the CSS of the `pre` |
/// | `filename` | none | a file name above the code |
/// | `wrapcode` | off | the code within a `code` in the `pre` |
/// | `linenos` | none | line numbers: `inline`, or in a table (any other text) |
/// | `linenostart` | 1 | the first line's number |
/// | `linenostep` | 1 | only every so many numbers are written (not 0) |
/// | `linenospecial` | 0 | if more than 0, every so many numbers are special |
/// | `hl_lines` | none | the lines to highlight, numbers from 1 (space between them) |
/// | `lineseparator` | line end | what ends each line |
/// | `lineanchors` | none | an anchor before each line, of this name, a hyphen and its number |
/// | `linespans` | none | each line in a `span` with such an `id` |
/// | `anchorlinenos` | off | line numbers link to those anchors |
/// | `debug_token_types` | off | each `span` has the token type's name as its `title` |
///
/// Pygments writes the values of `title`, `prestyles`, `classprefix` and
/// `cssfile` into the HTML as they are, and so does rubricator: they must
/// come from someone trusted. The others are escaped; the code always is.
/// `tagsfile` and `tagurlformat` (ctags) are not taken.
///
/// ```
/// use rubricator::{HtmlFormatter, Lexer};
///
/// let lexer = Lexer::by_name("python").unwrap();
/// let html = HtmlFormatter::new().format(lexer.tokens("x < 1").iter());
/// assert_eq!(
///     html,
///     "<div class=\"highlight\"><pre><span></span><span class=\"n\">x</span> \
///      <span class=\"o\">&lt;</span> <span class=\"mi\">1</span>\n</pre></div>\n"
/// );
///
/// let mut sheet = HtmlFormatter::new();
/// sheet.set("style", "monokai").unwrap();
/// let css = sheet.style_defs(Some(&[".highlight"]));
/// assert!(css.contains(".highlight .k { color: #66D9EF } /* Keyword */"));
/// ```
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the switches of Pygments' HtmlFormatter"
)]
pub struct HtmlFormatter {
    style: Style,
    /// The class of the `div` (escaped), and whether it was given.
    cssclass: String,
    cssclass_given: bool,
    classprefix: String,
    noclasses: bool,
    nobackground: bool,
    nowrap: bool,
    full: bool,
    title: String,
    encoding: String,
    outencoding: String,
    cssfile: String,
    /// Escaped.
    cssstyles: String,
    prestyles: String,
    /// Escaped.
    filename: String,
    wrapcode: bool,
    linenos: Numbers,
    linenostart: u64,
    linenostep: u64,
    linenospecial: u64,
    /// Sorted.
    hl_lines: Vec<i64>,
    /// Escaped.
    lineseparator: String,
    /// Escaped.
    lineanchors: String,
    /// Escaped.
    linespans: String,
    anchorlinenos: bool,
    debug_token_types: bool,
}

/// Where line numbers go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Numbers {
    None,
    Table,
    Inline,
}

impl Default for HtmlFormatter {
    fn default() -> HtmlFormatter {
        HtmlFormatter::new()
    }
}

impl HtmlFormatter {
    /// The formatter with Pygments' defaults.
    pub fn new() -> HtmlFormatter {
        HtmlFormatter {
            style: Style::default(),
            cssclass: "highlight".to_owned(),
            cssclass_given: false,
            classprefix: String::new(),
            noclasses: false,
            nobackground: false,
            nowrap: false,
            full: false,
            title: String::new(),
            encoding: String::new(),
            outencoding: String::new(),
            cssfile: String::new(),
            cssstyles: String::new(),
            prestyles: String::new(),
            filename: String::new(),
            wrapcode: false,
            linenos: Numbers::None,
            linenostart: 1,
            linenostep: 1,
            linenospecial: 0,
            hl_lines: Vec::new(),
            lineseparator: "\n".to_owned(),
            lineanchors: String::new(),
            linespans: String::new(),
            anchorlinenos: false,
            debug_token_types: false,
        }
    }

    /// Sets the option `name` to `value`, given as text as Pygments takes
    /// it from the command line (a switch as `1`/`0`, `yes`/`no`,
    /// `true`/`false` or `on`/`off`, ignoring case; a number in decimal
    /// digits). Options rubricator does not know are ignored, as Pygments'
    /// formatters ignore them.
    ///
    /// # Errors
    ///
    /// If the value is not one the option takes, or the style does not
    /// exist. A `linenostep` of 0, which Pygments fails on only when it
    /// writes line numbers, fails here.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        let number = |value: &str| integer(name, value).map(i64::unsigned_abs);
        match name {
            "style" => self.style = crate::style::by_option(value)?,
            "cssclass" => {
                self.cssclass = escape(value, true);
                self.cssclass_given = true;
            }
            "classprefix" => value.clone_into(&mut self.classprefix),
            "noclasses" => self.noclasses = switch(name, value)?,
            "nobackground" => self.nobackground = switch(name, value)?,
            "nowrap" => self.nowrap = switch(name, value)?,
            "full" => self.full = switch(name, value)?,
            "title" => value.clone_into(&mut self.title),
            "encoding" => value.clone_into(&mut self.encoding),
            "outencoding" => value.clone_into(&mut self.outencoding),
            "cssfile" => value.clone_into(&mut self.cssfile),
            "cssstyles" => self.cssstyles = escape(value, true),
            "prestyles" => value.clone_into(&mut self.prestyles),
            "filename" => self.filename = escape(value, true),
            "wrapcode" => self.wrapcode = switch(name, value)?,
            "linenos" => {
                self.linenos = match value {
                    "" => Numbers::None,
                    "inline" => Numbers::Inline,
                    _ => Numbers::Table,
                };
            }
            "linenostart" => self.linenostart = number(value)?,
            "linenostep" => {
                self.linenostep = number(value)?;
                if self.linenostep == 0 {
                    return Err(OptionError("linenostep must not be 0".to_owned()));
                }
            }
            "linenospecial" => self.linenospecial = number(value)?,
            // Pygments' `get_list_opt`, with what `int` does not take left
            // out.
            "hl_lines" => {
                self.hl_lines = value
                    .split(is_space)
                    .filter(|n| !n.is_empty())
                    .filter_map(|n| integer(name, n).ok())
                    .collect();
                // Searched for each line.
                self.hl_lines.sort_unstable();
                self.hl_lines.dedup();
            }
            "lineseparator" => self.lineseparator = escape(value, true),
            "lineanchors" => self.lineanchors = escape(value, true),
            "linespans" => self.linespans = escape(value, true),
            "anchorlinenos" => self.anchorlinenos = switch(name, value)?,
            "debug_token_types" => self.debug_token_types = switch(name, value)?,
            _ => {}
        }
        Ok(())
    }

    /// The HTML of these tokens (as [`crate::Lexer::tokens`] gives them),
    /// as Pygments' `format` writes it.
    pub fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        let mut lines = self.lines(tokens);
        if self.nowrap {
            if !self.hl_lines.is_empty() {
                lines = self.highlight_lines(lines);
            }
            return lines.text.into();
        }
        if self.linenos == Numbers::Inline {
            lines = self.inline_numbers(lines);
        }
        if !self.hl_lines.is_empty() {
            lines = self.highlight_lines(lines);
        }
        if !self.lineanchors.is_empty() {
            let s = &self.lineanchors;
            lines = lines.map(|i, line, out| {
                let n = self.line_number(i);
                let _ = write!(out, "<a id=\"{s}-{n}\" name=\"{s}-{n}\"");
                if self.linenos == Numbers::None {
                    let _ = write!(out, " href=\"#{s}-{n}\"");
                }
                out.push_str("></a>");
                out.push_str(line);
            });
        }
        if !self.linespans.is_empty() {
            let s = &self.linespans;
            lines = lines.map(|i, line, out| {
                let n = self.line_number(i);
                let _ = write!(out, "<span id=\"{s}-{n}\">{line}</span>");
            });
        }
        // What comes before the lines, put in front of them in place (so
        // that the lines are not copied to a buffer of their own).
        let mut out = Output::default();
        if self.full {
            out.push_str(&self.document_header());
        }
        out.push_str("<div");
        if !self.cssclass.is_empty() {
            let _ = write!(out, " class=\"{}\"", self.cssclass);
        }
        let mut div = Vec::new();
        if self.noclasses && !self.nobackground {
            div.push(format!("background: {}", self.style.background_color()));
        }
        if !self.cssstyles.is_empty() {
            div.push(self.cssstyles.clone());
        }
        if !div.is_empty() {
            let _ = write!(out, " style=\"{}\"", div.join("; "));
        }
        out.push('>');
        if self.linenos == Numbers::Table {
            self.table_start(&mut out, lines.ends.len());
        }
        if !self.filename.is_empty() && self.linenos != Numbers::Table {
            let _ = write!(out, "<span class=\"filename\">{}</span>", self.filename);
        }
        let mut pre = Vec::new();
        if !self.prestyles.is_empty() {
            pre.push(self.prestyles.as_str());
        }
        if self.noclasses {
            pre.push("line-height: 125%;");
        }
        if pre.is_empty() {
            out.push_str("<pre><span></span>");
        } else {
            let _ = write!(out, "<pre style=\"{}\"><span></span>", pre.join("; "));
        }
        if self.wrapcode {
            out.push_str("<code>");
        }
        let head = out;
        let mut out = lines.text;
        out.insert_str(0, &head);
        if self.wrapcode {
            out.push_str("</code>");
        }
        out.push_str("</pre>");
        if self.linenos == Numbers::Table {
            out.push_str("</div></td></tr></table>");
        }
        out.push_str("</div>\n");
        if self.full {
            out.push_str(DOCUMENT_FOOTER);
        }
        out.into()
    }

    /// The lines of the tokens, each with its line separator, as
    /// `_format_lines` makes them: the text escaped, in a `span` of its
    /// type's class or style, a `span` that goes on across tokens of the
    /// same type and is closed at the end of a line.
    fn lines<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> Lines {
        let lsep = self.lineseparator.as_str();
        // The distinct openings of `span`s (the first: none), and for each
        // token type the number of its opening, made once: spans compare
        // by their numbers.
        let mut spans: Vec<String> = vec![String::new()];
        let mut openers: Vec<Option<usize>> = Vec::new();
        // The classes and their styles, for `noclasses` (made once).
        let sheet = if self.noclasses {
            self.classes()
        } else {
            Vec::new()
        };
        let mut lines = Lines::default();
        let out = &mut lines.text;
        // The `span` open in the line, and whether a line has begun.
        let mut lspan = 0;
        let mut open = false;
        let close = |span: usize| if span == 0 { "" } else { "</span>" };
        for (token, value) in tokens {
            let i = token as usize;
            if openers.len() <= i {
                openers.resize(i + 1, None);
            }
            let cspan = match openers.get_mut(i) {
                Some(Some(span)) => *span,
                Some(slot) => {
                    let opener = self.opener(token, &sheet);
                    let n = spans.iter().position(|s| *s == opener).unwrap_or_else(|| {
                        spans.push(opener);
                        spans.len() - 1
                    });
                    *slot.insert(n)
                }
                None => 0,
            };
            let opening = spans.get(cspan).map_or("", String::as_str);
            // Most tokens are short and have no line end.
            let (whole, last) = match value.bytes().rposition(|b| b == b'\n') {
                Some(end) => (
                    value.get(..end).unwrap_or_default(),
                    value.get(end + 1..).unwrap_or_default(),
                ),
                None => ("", value),
            };
            let parts = value.len() > last.len();
            for part in whole.split('\n').filter(|_| parts) {
                if open {
                    if lspan != cspan && !part.is_empty() {
                        out.push_str(close(lspan));
                        out.push_str(opening);
                        escape_into(out, part);
                        out.push_str(close(cspan));
                    } else {
                        escape_into(out, part);
                        out.push_str(close(lspan));
                    }
                    open = false;
                } else if !part.is_empty() {
                    out.push_str(opening);
                    escape_into(out, part);
                    out.push_str(close(cspan));
                }
                out.push_str(lsep);
                lines.ends.push(out.len());
            }
            if last.is_empty() {
                continue;
            }
            if !open || lspan != cspan {
                if open {
                    out.push_str(close(lspan));
                }
                out.push_str(opening);
                lspan = cspan;
                open = true;
            }
            escape_into(out, last);
        }
        if open {
            out.push_str(close(lspan));
            out.push_str(lsep);
            lines.ends.push(out.len());
        }
        lines
    }

    /// The opening tag of the `span` of a token type (none for plain text).
    fn opener(&self, token: Token, sheet: &[(String, &'static str, String)]) -> String {
        let title = if self.debug_token_types {
            format!(" title=\"{}\"", token.name())
        } else {
            String::new()
        };
        if self.noclasses {
            let css = self.inline_style(token.name(), sheet);
            if css.is_empty() {
                String::new()
            } else {
                format!("<span style=\"{css}\"{title}>")
            }
        } else {
            let classes = self.css_classes(token.name());
            if classes.is_empty() {
                String::new()
            } else {
                format!("<span class=\"{classes}\"{title}>")
            }
        }
    }

    /// The class of a token type with the prefix (`_get_css_class`), none
    /// for plain text.
    fn css_class(&self, name: &str) -> String {
        let short = class(name);
        if short.is_empty() {
            short
        } else {
            format!("{}{short}", self.classprefix)
        }
    }

    /// The classes of a token type: its own, after those of its parents up
    /// to a standard type (`_get_css_classes`).
    fn css_classes(&self, name: &str) -> String {
        let mut classes = self.css_class(name);
        let mut name = name;
        while !is_standard(name) {
            let Some(p) = parent(name) else { break };
            name = p;
            classes = format!("{} {classes}", self.css_class(name));
        }
        classes
    }

    /// The CSS of a token type with `noclasses`: that of the class of its
    /// nearest type (itself or a parent) that the style colors, if that
    /// class is not empty (`_get_css_inline_styles`).
    fn inline_style(&self, name: &str, sheet: &[(String, &'static str, String)]) -> String {
        let mut name = name;
        loop {
            if let Some(class) = self.styled_class(name) {
                return sheet
                    .iter()
                    .find(|(c, ..)| *c == class)
                    .map(|(.., css)| css.clone())
                    .unwrap_or_default();
            }
            match parent(name) {
                Some(p) => name = p,
                None => return String::new(),
            }
        }
    }

    /// The class of a type the style colors (Pygments' `ttype2class`), if
    /// it does.
    fn styled_class(&self, name: &str) -> Option<String> {
        let &name = self.style.types().iter().find(|t| **t == name)?;
        (!css(self.style.resolve(name)).is_empty()).then(|| self.css_class(name))
    }

    /// The number of the line at this index (from `linenostart`).
    fn line_number(&self, index: usize) -> u128 {
        u128::from(self.linenostart) + index as u128
    }

    /// A line number as Pygments writes it: right-aligned to `width`, or
    /// spaces where the step leaves it out.
    fn number(&self, n: u128, width: usize) -> String {
        if self.printed(n) {
            format!("{n:>width$}")
        } else {
            " ".repeat(width)
        }
    }

    /// [`HtmlFormatter::number`], written into `out`.
    fn write_number(&self, out: &mut Output, n: u128, width: usize) {
        if !self.printed(n) {
            for _ in 0..width {
                out.push(' ');
            }
        } else if let Ok(n) = u64::try_from(n) {
            // Faster to write than a `u128`.
            let _ = write!(out, "{n:>width$}");
        } else {
            let _ = write!(out, "{n:>width$}");
        }
    }

    /// Whether a line number is written (every `linenostep`th).
    fn printed(&self, n: u128) -> bool {
        n.is_multiple_of(u128::from(self.linenostep.max(1)))
    }

    /// Whether a line number is special.
    fn special(&self, n: u128) -> bool {
        self.linenospecial != 0 && n.is_multiple_of(u128::from(self.linenospecial))
    }

    /// The width of the numbers of `count` lines.
    fn width(&self, count: usize) -> usize {
        (i128::from(self.linenostart) + count as i128 - 1)
            .to_string()
            .len()
    }

    /// The CSS of line numbers with `noclasses`.
    fn number_style(&self, special: bool) -> String {
        let (color, background) = if special {
            (
                self.style.line_number_special_color(),
                self.style.line_number_special_background_color(),
            )
        } else {
            (
                self.style.line_number_color(),
                self.style.line_number_background_color(),
            )
        };
        format!(
            "color: {color}; background-color: {background}; padding-left: 5px; padding-right: 5px;"
        )
    }

    /// Line numbers before each line (`_wrap_inlinelinenos`).
    fn inline_numbers(&self, lines: Lines) -> Lines {
        let width = self.width(lines.ends.len());
        let anchor = self.anchor();
        // The opening of a number's `span`, plain and special, made once.
        let opening = |special| {
            if self.noclasses {
                format!("<span style=\"{}\">", self.number_style(special))
            } else if special {
                "<span class=\"linenos special\">".to_owned()
            } else {
                "<span class=\"linenos\">".to_owned()
            }
        };
        let (plain, special) = (opening(false), opening(true));
        lines.map(|i, line, out| {
            let n = self.line_number(i);
            if self.anchorlinenos {
                let _ = write!(out, "<a href=\"#{anchor}-{n}\">");
            }
            out.push_str(if self.special(n) { &special } else { &plain });
            self.write_number(out, n, width);
            out.push_str("</span>");
            if self.anchorlinenos {
                out.push_str("</a>");
            }
            out.push_str(line);
        })
    }

    /// The name of the anchors that line numbers link to.
    fn anchor(&self) -> &str {
        if self.lineanchors.is_empty() {
            &self.linespans
        } else {
            &self.lineanchors
        }
    }

    /// The lines of `hl_lines` (numbered from 1) in a `span` of the class
    /// `hll`, or with the style's color with `noclasses`
    /// (`_highlight_lines`).
    fn highlight_lines(&self, lines: Lines) -> Lines {
        lines.map(|i, line, out| {
            let n = i64::try_from(i).map_or(i64::MAX, |i| i.saturating_add(1));
            if self.hl_lines.binary_search(&n).is_err() {
                out.push_str(line);
            } else if self.noclasses {
                let color = self.style.highlight_color();
                let _ = write!(
                    out,
                    "<span style=\"background-color: {color}\">{line}</span>"
                );
            } else {
                let _ = write!(out, "<span class=\"hll\">{line}</span>");
            }
        })
    }

    /// The start of the table with the line numbers of `count` lines beside
    /// the code, up to the code (`_wrap_tablelinenos`).
    fn table_start(&self, out: &mut Output, count: usize) {
        let width = self.width(count);
        let anchor = self.anchor();
        let _ = write!(out, "<table class=\"{}table\">", self.cssclass);
        if !self.filename.is_empty() {
            let _ = write!(
                out,
                "<tr><th colspan=\"2\" class=\"filename\"><span class=\"filename\">{}</span></th></tr>",
                self.filename
            );
        }
        out.push_str("<tr><td class=\"linenos\"><div class=\"linenodiv\"><pre>");
        for i in 0..count {
            let n = self.line_number(i);
            if i > 0 {
                out.push('\n');
            }
            let special = self.special(n);
            if self.noclasses {
                let _ = write!(out, "<span style=\"{}\">", self.number_style(special));
            } else if special {
                out.push_str("<span class=\"special\">");
            } else {
                out.push_str("<span class=\"normal\">");
            }
            let number = self.number(n, width);
            if self.anchorlinenos && self.printed(n) {
                let _ = write!(out, "<a href=\"#{anchor}-{n}\">{number}</a>");
            } else {
                out.push_str(&number);
            }
            out.push_str("</span>");
        }
        out.push_str("</pre></div></td><td class=\"code\"><div>");
    }

    /// The start of a whole document (`DOC_HEADER`, or
    /// `DOC_HEADER_EXTERNALCSS` with `cssfile`).
    fn document_header(&self) -> String {
        let title = &self.title;
        let encoding = match crate::formatter::output_encoding(&self.encoding, &self.outencoding) {
            "" => "None",
            e => e,
        };
        let doctype = "<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01//EN\"\n   \"http://www.w3.org/TR/html4/strict.dtd\">\n";
        let head = format!(
            "<html>\n<head>\n  <title>{title}</title>\n  <meta http-equiv=\"content-type\" content=\"text/html; charset={encoding}\">\n"
        );
        let body = format!("</head>\n<body>\n<h2>{title}</h2>\n\n");
        if self.cssfile.is_empty() {
            format!(
                "{doctype}<!--\n{NOTICE}-->\n{head}  <style type=\"text/css\">\n/*\n{NOTICE}*/\n{}\n\n  </style>\n{body}",
                self.style_defs(Some(&["body"]))
            )
        } else {
            format!(
                "{doctype}\n{head}  <link rel=\"stylesheet\" href=\"{}\" type=\"text/css\">\n{body}",
                self.cssfile
            )
        }
    }

    /// The style sheet of the style (`get_style_defs`, as `pygmentize -S
    /// STYLE -f html` writes it with `-a SELECTOR`): the rules of line
    /// numbers, of the background and of highlighted lines, and of each
    /// class of a token type the style colors, from the most general type
    /// on. Each class follows each of the `selectors`; none: the `cssclass`
    /// option's class if it is given, else nothing (Pygments' `arg=None`).
    /// The background's rule is there only with selectors, not if they are
    /// one empty selector (Pygments' `''`).
    pub fn style_defs(&self, selectors: Option<&[&str]>) -> String {
        let style = self.style;
        let line_numbers = |color: &str, background: &str| {
            format!(
                "{{ color: {color}; background-color: {background}; padding-left: 5px; padding-right: 5px; }}"
            )
        };
        let normal = line_numbers(
            style.line_number_color(),
            style.line_number_background_color(),
        );
        let special = line_numbers(
            style.line_number_special_color(),
            style.line_number_special_background_color(),
        );
        let mut lines = vec![
            "pre { line-height: 125%; }".to_owned(),
            format!("td.linenos .normal {normal}"),
            format!("span.linenos {normal}"),
            format!("td.linenos .special {special}"),
            format!("span.linenos.special {special}"),
        ];
        // Pygments tests its `arg` as given, not the class it falls back to.
        let any =
            selectors.is_some_and(|s| s.len() > 1 || s.first().is_some_and(|s| !s.is_empty()));
        let own = if self.cssclass_given {
            format!(".{}", self.cssclass)
        } else {
            String::new()
        };
        let own = [own.as_str()];
        let selectors = selectors.unwrap_or(&own);
        let prefix = |class: &str| {
            let class = if class.is_empty() {
                String::new()
            } else {
                format!(".{class}")
            };
            let all: Vec<String> = selectors
                .iter()
                .map(|s| {
                    if s.is_empty() {
                        class.clone()
                    } else {
                        format!("{s} {class}")
                    }
                })
                .collect();
            all.join(", ")
        };
        lines.push(format!(
            "{} {{ background-color: {} }}",
            prefix("hll"),
            style.highlight_color()
        ));
        if any && !self.nobackground {
            // With the rule of `Text`, whose class is none.
            let text = css(style.resolve("Text"));
            let text = if text.is_empty() {
                text
            } else {
                format!(" {text}")
            };
            lines.push(format!(
                "{}{{ background: {};{text} }}",
                prefix(""),
                style.background_color()
            ));
        }
        // From the most general type on: Pygments sorts by the number of
        // parts of the name, then by the parts, which is the order of the
        // names, as `.` comes before the characters of names.
        let mut rules = self.classes();
        rules.sort_unstable_by_key(|&(_, name, _)| (name.matches('.').count(), name));
        for (class, name, css) in rules {
            lines.push(format!("{} {{ {css} }} /* {name} */", prefix(&class)));
        }
        lines.join("\n")
    }

    /// The classes of the token types the style has a rule for, with the
    /// type's name and the rule (`_create_stylesheet`; a class that several
    /// types have gets the rule of the last).
    fn classes(&self) -> Vec<(String, &'static str, String)> {
        let mut classes: Vec<(String, &'static str, String)> = Vec::new();
        for &name in self.style.types() {
            let css = css(self.style.resolve(name));
            let short = class(name);
            // `Token` and `Text` have no class.
            if css.is_empty() || short.is_empty() {
                continue;
            }
            let class = format!("{}{short}", self.classprefix);
            classes.retain(|(other, ..)| *other != class);
            classes.push((class, name, css));
        }
        classes
    }
}

/// Pygments' notice in the documents it writes.
const NOTICE: &str = "generated by Pygments <https://pygments.org/>\nCopyright 2006-present by the Pygments team.\nLicensed under the BSD license, see LICENSE for details.\n";

/// The end of a whole document (`DOC_FOOTER`).
const DOCUMENT_FOOTER: &str = "</body>\n</html>\n";

/// Lines of HTML in one text, and where each ends.
#[derive(Default)]
struct Lines {
    text: Output,
    ends: Vec<usize>,
}

impl Lines {
    /// The lines, each in place of the one before, written by `line`
    /// (given its index and the line).
    fn map(self, mut line: impl FnMut(usize, &str, &mut Output)) -> Lines {
        let mut out = Lines {
            text: Output::with_capacity(self.text.len() + 32 * self.ends.len()),
            ends: Vec::with_capacity(self.ends.len()),
        };
        let mut start = 0;
        for (i, &end) in self.ends.iter().enumerate() {
            line(
                i,
                self.text.get(start..end).unwrap_or_default(),
                &mut out.text,
            );
            out.ends.push(out.text.len());
            start = end;
        }
        out
    }
}

/// `text` escaped as Python's `html.escape(text, quote=False)` escapes it
/// (`&`, `<` and `>`), added to `out`.
fn escape_into(out: &mut Output, text: &str) {
    let mut rest = text;
    while let Some(i) = rest.bytes().position(|b| matches!(b, b'&' | b'<' | b'>')) {
        out.push_str(rest.get(..i).unwrap_or_default());
        out.push_str(match rest.as_bytes().get(i) {
            Some(b'&') => "&amp;",
            Some(b'<') => "&lt;",
            _ => "&gt;",
        });
        rest = rest.get(i + 1..).unwrap_or_default();
    }
    out.push_str(rest);
}

/// Text escaped for HTML as Python's `html.escape` does: `&`, `<` and `>`,
/// and with `quote` also `"` and `'`.
fn escape(text: &str, quote: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if quote => out.push_str("&quot;"),
            '\'' if quote => out.push_str("&#x27;"),
            c => out.push(c),
        }
    }
    out
}

/// The CSS of a token type's style (`_create_stylesheet`).
fn css(style: TokenStyle) -> String {
    let mut parts = Vec::new();
    if let Some(color) = style.color {
        parts.push(format!("color: {}", webify(color)));
    }
    if style.bold {
        parts.push("font-weight: bold".to_owned());
    }
    if style.italic {
        parts.push("font-style: italic".to_owned());
    }
    if style.underline {
        parts.push("text-decoration: underline".to_owned());
    }
    if let Some(color) = style.bgcolor {
        parts.push(format!("background-color: {}", webify(color)));
    }
    if let Some(color) = style.border {
        parts.push(format!("border: 1px solid {}", webify(color)));
    }
    parts.join("; ")
}

/// A color for CSS (`webify`): `#` and the digits in upper case, three if
/// each pair of the six is the same digit twice.
fn webify(color: &str) -> String {
    if color == "transparent" || color.starts_with("calc") || color.starts_with("var") {
        return color.to_owned();
    }
    let upper = color.to_ascii_uppercase();
    let b = upper.as_bytes();
    if let [r1, r2, g1, g2, b1, b2] = b
        && r1 == r2
        && g1 == g2
        && b1 == b2
    {
        format!("#{}{}{}", char::from(*r1), char::from(*g1), char::from(*b1))
    } else {
        format!("#{upper}")
    }
}

#[cfg(test)]
mod tests {
    use super::webify;

    #[test]
    fn colors_as_pygments_writes_them() {
        assert_eq!(webify("ffcc00"), "#FC0");
        assert_eq!(webify("3d7b7b"), "#3D7B7B");
        assert_eq!(webify("transparent"), "transparent");
    }
}
