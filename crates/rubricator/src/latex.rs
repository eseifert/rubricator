// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' LaTeX formatter (`LatexFormatter`): tokens as `\PY{classes}{text}`
//! in a `Verbatim` environment of fancyvrb, with the style as commands.

use std::fmt::Write as _;

use crate::Token;
use crate::options::{OptionError, integer, switch};
use crate::output::Output;
use crate::style::{Style, TokenStyle, parent};
use crate::styles::STANDARD_TYPES;

/// The characters that LaTeX escapes, and the names of their commands, in
/// the order Pygments replaces them.
const ESCAPES: [(char, &str); 15] = [
    ('\\', "Zbs"),
    ('{', "Zob"),
    ('}', "Zcb"),
    ('^', "Zca"),
    ('_', "Zus"),
    ('&', "Zam"),
    ('<', "Zlt"),
    ('>', "Zgt"),
    ('#', "Zsh"),
    ('%', "Zpc"),
    ('$', "Zdl"),
    ('-', "Zhy"),
    ('\'', "Zsq"),
    ('"', "Zdq"),
    ('~', "Zti"),
];

/// `escape_tex`: the characters LaTeX gives a meaning as commands
/// (`\PYZbs{}`), added to `out`.
fn escape(text: &str, prefix: &str, out: &mut String) {
    if prefix.chars().all(|c| c.is_ascii_alphanumeric()) {
        // The commands have none of the characters: one pass does what
        // Pygments' replacements one after the other do.
        let mut rest = text;
        while let Some(i) = rest.bytes().position(|b| {
            matches!(
                b,
                b'\\'
                    | b'{'
                    | b'}'
                    | b'^'
                    | b'_'
                    | b'&'
                    | b'<'
                    | b'>'
                    | b'#'
                    | b'%'
                    | b'$'
                    | b'-'
                    | b'\''
                    | b'"'
                    | b'~'
            )
        }) {
            out.push_str(rest.get(..i).unwrap_or_default());
            let c = rest
                .get(i..)
                .and_then(|r| r.chars().next())
                .unwrap_or_default();
            if let Some((_, name)) = ESCAPES.iter().find(|&&(e, _)| e == c) {
                out.push('\\');
                out.push_str(prefix);
                out.push_str(name);
                out.push_str("{}");
            }
            rest = rest.get(i + c.len_utf8()..).unwrap_or_default();
        }
        out.push_str(rest);
        return;
    }
    // Pygments' replacements in order: the later ones also change the
    // commands of the earlier ones (`\`, `{` and `}` first held back).
    let mut text = text
        .replace('\\', "\0")
        .replace('{', "\x01")
        .replace('}', "\x02");
    for (c, name) in ESCAPES {
        let command = format!("\\{prefix}{name}{{}}");
        text = match c {
            '\\' => text.replace('\0', &command),
            '{' => text.replace('\x01', &command),
            '}' => text.replace('\x02', &command),
            c => text.replace(c, &command),
        };
    }
    out.push_str(&text);
}

/// The name of a token type's class (`_get_ttype_name`): Pygments' short
/// name of its nearest standard type, and the further parts of its name.
fn class(name: &str) -> String {
    let mut base = name;
    let mut rest = String::new();
    loop {
        if let Some((_, short)) = STANDARD_TYPES.iter().find(|(n, _)| *n == base) {
            return format!("{short}{rest}");
        }
        let (p, last) = base.rsplit_once('.').unwrap_or(("Token", base));
        rest.insert_str(0, last);
        base = p;
    }
}

/// A color for LaTeX's `rgb` model (`rgbcolor`): three fractions, or white.
fn rgb(color: Option<&str>) -> String {
    let Some(color) = color else {
        return "1,1,1".to_owned();
    };
    let part = |i: usize| {
        let v = color
            .get(i..i + 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok())
            .map_or(0.0, f64::from);
        format!("{:.2}", v / 255.0)
    };
    format!("{},{},{}", part(0), part(2), part(4))
}

/// The command that sets a style (`_create_stylesheet`), empty for none.
fn definition(style: TokenStyle) -> String {
    let mut d = String::new();
    if style.bold {
        d.push_str("\\let\\$$@bf=\\textbf");
    }
    if style.italic {
        d.push_str("\\let\\$$@it=\\textit");
    }
    if style.underline {
        d.push_str("\\let\\$$@ul=\\underline");
    }
    if style.roman {
        d.push_str("\\let\\$$@ff=\\textrm");
    }
    // Pygments takes sans serif for both.
    if style.sans || style.mono {
        d.push_str("\\let\\$$@ff=\\textsf");
    }
    if style.color.is_some() {
        let _ = write!(
            d,
            "\\def\\$$@tc##1{{\\textcolor[rgb]{{{}}}{{##1}}}}",
            rgb(style.color)
        );
    }
    if style.border.is_some() {
        let _ = write!(
            d,
            "\\def\\$$@bc##1{{{{\\setlength{{\\fboxsep}}{{\\string -\\fboxrule}}\\fcolorbox[rgb]{{{}}}{{{}}}{{\\strut ##1}}}}}}",
            rgb(style.border),
            rgb(style.bgcolor)
        );
    } else if style.bgcolor.is_some() {
        let _ = write!(
            d,
            "\\def\\$$@bc##1{{{{\\setlength{{\\fboxsep}}{{0pt}}\\colorbox[rgb]{{{}}}{{\\strut ##1}}}}}}",
            rgb(style.bgcolor)
        );
    }
    d
}

/// How a token type's text is written: escaped, as a comment (where
/// `texcomments`, `mathescape` and `escapeinside` let parts of it through)
/// or as it is (`Token.Escape`).
#[derive(Debug, Clone, Copy)]
enum Kind {
    Code,
    Comment,
    Escape,
}

/// Pygments' `LatexFormatter` (`latex`, `tex`).
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the switches of Pygments' LatexFormatter"
)]
pub(crate) struct LatexFormatter {
    style: Style,
    nowrap: bool,
    full: bool,
    title: String,
    encoding: String,
    outencoding: String,
    docclass: String,
    preamble: String,
    linenos: bool,
    linenostart: u64,
    linenostep: u64,
    verboptions: String,
    commandprefix: String,
    texcomments: bool,
    mathescape: bool,
    /// The two delimiters of `escapeinside`, if given.
    escapeinside: Option<(char, char)>,
    envname: String,
}

impl Default for LatexFormatter {
    fn default() -> LatexFormatter {
        LatexFormatter {
            style: Style::default(),
            nowrap: false,
            full: false,
            title: String::new(),
            encoding: String::new(),
            outencoding: String::new(),
            docclass: "article".to_owned(),
            preamble: String::new(),
            linenos: false,
            linenostart: 1,
            linenostep: 1,
            verboptions: String::new(),
            commandprefix: "PY".to_owned(),
            texcomments: false,
            mathescape: false,
            escapeinside: None,
            envname: "Verbatim".to_owned(),
        }
    }
}

impl LatexFormatter {
    pub(crate) fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            "style" => self.style = crate::style::by_option(value)?,
            "nowrap" => self.nowrap = switch(name, value)?,
            "full" => self.full = switch(name, value)?,
            "title" => value.clone_into(&mut self.title),
            "encoding" => value.clone_into(&mut self.encoding),
            "outencoding" => value.clone_into(&mut self.outencoding),
            "docclass" => value.clone_into(&mut self.docclass),
            "preamble" => value.clone_into(&mut self.preamble),
            "linenos" => self.linenos = switch(name, value)?,
            "linenostart" => self.linenostart = integer(name, value)?.unsigned_abs(),
            "linenostep" => self.linenostep = integer(name, value)?.unsigned_abs(),
            "verboptions" => value.clone_into(&mut self.verboptions),
            "commandprefix" => value.clone_into(&mut self.commandprefix),
            "texcomments" => self.texcomments = switch(name, value)?,
            "mathescape" => self.mathescape = switch(name, value)?,
            "escapeinside" => {
                let mut chars = value.chars();
                self.escapeinside = match (chars.next(), chars.next(), chars.next()) {
                    (Some(left), Some(right), None) => Some((left, right)),
                    _ => None,
                };
            }
            "envname" => value.clone_into(&mut self.envname),
            _ => {}
        }
        Ok(())
    }

    /// The commands of the style (`get_style_defs`).
    pub(crate) fn style_defs(&self) -> String {
        let cp = &self.commandprefix;
        // A class defined once, where its first type defines it.
        let mut defined: Vec<(String, String)> = Vec::new();
        for &name in self.style.types() {
            let d = definition(self.style.resolve(name));
            if d.is_empty() {
                continue;
            }
            let class = class(name);
            let d = d.replace("$$", cp);
            match defined.iter_mut().find(|(c, _)| *c == class) {
                Some(entry) => entry.1 = d,
                None => defined.push((class, d)),
            }
        }
        let styles: Vec<String> = defined
            .iter()
            .map(|(class, d)| format!("\\@namedef{{{cp}@tok@{class}}}{{{d}}}"))
            .collect();
        STYLE_TEMPLATE
            .replace("%(styles)s", &styles.join("\n"))
            .replace("%(cp)s", cp)
    }

    /// The opening of a token type's command (`\PY{n+nf}{`; empty for plain
    /// text) and how its text is written.
    fn kind(&self, token: Token) -> (String, Kind) {
        let classes = Self::classes(token.name());
        let opening = if classes.is_empty() {
            String::new()
        } else {
            format!("\\{}{{{classes}}}{{", self.commandprefix)
        };
        let kind = if token.is_in("comment") {
            Kind::Comment
        } else if token.is_in("escape") {
            Kind::Escape
        } else {
            Kind::Code
        };
        (opening, kind)
    }

    /// The classes of a token type, from the most general (`n+nf`).
    fn classes(name: &str) -> String {
        let mut parts = Vec::new();
        let mut name = name;
        while name != "Token" {
            parts.push(class(name));
            match parent(name) {
                Some(p) => name = p,
                None => break,
            }
        }
        parts.reverse();
        parts.join("+")
    }

    /// A comment's text as LaTeX (with `texcomments`, `mathescape` or
    /// `escapeinside`, parts of it as they are).
    fn comment(&self, value: &str, out: &mut String) {
        let cp = &self.commandprefix;
        if self.texcomments {
            // The run of the first character (`//`, `#`) escaped, the rest
            // as it is.
            let first = value.chars().next();
            let end = value
                .char_indices()
                .find(|&(_, c)| Some(c) != first)
                .map_or(value.len(), |(i, _)| i);
            escape(value.get(..end).unwrap_or_default(), cp, out);
            out.push_str(value.get(end..).unwrap_or_default());
        } else if self.mathescape {
            for (i, part) in value.split('$').enumerate() {
                if i > 0 {
                    out.push('$');
                }
                if i % 2 == 0 {
                    escape(part, cp, out);
                } else {
                    out.push_str(part);
                }
            }
        } else if let Some((left, right)) = self.escapeinside {
            let mut text = value;
            while !text.is_empty() {
                let Some((a, rest)) = text.split_once(left) else {
                    escape(text, cp, out);
                    break;
                };
                if let Some((b, rest)) = rest.split_once(right) {
                    escape(a, cp, out);
                    out.push_str(b);
                    text = rest;
                } else {
                    // An opening without its end: all of it escaped.
                    escape(&format!("{a}{left}{rest}"), cp, out);
                    break;
                }
            }
        } else {
            escape(value, cp, out);
        }
    }

    pub(crate) fn format<'a>(&self, tokens: impl IntoIterator<Item = (Token, &'a str)>) -> String {
        let cp = &self.commandprefix;
        let mut out = Output::default();
        if !self.nowrap {
            let _ = write!(out, "\\begin{{{}}}[commandchars=\\\\\\{{\\}}", self.envname);
            if self.linenos {
                out.push_str(",numbers=left");
                if self.linenostart != 0 {
                    let _ = write!(out, ",firstnumber={}", self.linenostart);
                }
                if self.linenostep != 0 {
                    let _ = write!(out, ",stepnumber={}", self.linenostep);
                }
            }
            if self.mathescape || self.texcomments || self.escapeinside.is_some() {
                out.push_str(",codes={\\catcode`\\$=3\\catcode`\\^=7\\catcode`\\_=8\\relax}");
            }
            if !self.verboptions.is_empty() {
                out.push(',');
                out.push_str(&self.verboptions);
            }
            out.push_str("]\n");
        }
        let mut value = String::new();
        // For each token type, made once: the opening of its command
        // (`\PY{n+nf}{`, empty for plain text) and how its text is written.
        let mut kinds: Vec<Option<(String, Kind)>> = Vec::new();
        for (token, text) in tokens {
            let i = token as usize;
            if kinds.len() <= i {
                kinds.resize(i + 1, None);
            }
            let (opening, kind) = match kinds.get_mut(i) {
                Some(Some((o, k))) => (o.as_str(), *k),
                Some(slot) => {
                    let (o, k) = slot.insert(self.kind(token));
                    (o.as_str(), *k)
                }
                None => ("", Kind::Code),
            };
            value.clear();
            match kind {
                Kind::Comment => self.comment(text, &mut value),
                Kind::Escape => value.push_str(text),
                Kind::Code => escape(text, cp, &mut value),
            }
            if opening.is_empty() {
                out.push_str(&value);
                continue;
            }
            // Each line in a command of its own (none for an empty line).
            let mut lines = value.split('\n');
            let last = lines.next_back().unwrap_or_default();
            for line in lines {
                if !line.is_empty() {
                    out.push_str(opening);
                    out.push_str(line);
                    out.push('}');
                }
                out.push('\n');
            }
            if !last.is_empty() {
                out.push_str(opening);
                out.push_str(last);
                out.push('}');
            }
        }
        if !self.nowrap {
            let _ = writeln!(out, "\\end{{{}}}", self.envname);
        }
        if !self.full {
            return out.into();
        }
        let out = String::from(out);
        // UTF-8 where none is given.
        let encoding = match crate::formatter::output_encoding(&self.encoding, &self.outencoding) {
            "" => "utf8",
            e => e,
        };
        let encoding = match encoding.replace('-', "_").as_str() {
            "utf_8" => "utf8".to_owned(),
            "latin_1" | "iso_8859_1" => "latin1".to_owned(),
            _ => encoding.to_owned(),
        };
        format!(
            "\n\\documentclass{{{}}}\n\\usepackage{{fancyvrb}}\n\\usepackage{{color}}\n\\usepackage[{encoding}]{{inputenc}}\n{}\n\n{}\n\n\\begin{{document}}\n\n\\section*{{{}}}\n\n{out}\n\\end{{document}}\n",
            self.docclass,
            self.preamble,
            self.style_defs(),
            self.title
        )
    }
}

/// `STYLE_TEMPLATE`, with `%(cp)s` and `%(styles)s` to fill in.
const STYLE_TEMPLATE: &str = r#"
\makeatletter
\def\%(cp)s@reset{\let\%(cp)s@it=\relax \let\%(cp)s@bf=\relax%
    \let\%(cp)s@ul=\relax \let\%(cp)s@tc=\relax%
    \let\%(cp)s@bc=\relax \let\%(cp)s@ff=\relax}
\def\%(cp)s@tok#1{\csname %(cp)s@tok@#1\endcsname}
\def\%(cp)s@toks#1+{\ifx\relax#1\empty\else%
    \%(cp)s@tok{#1}\expandafter\%(cp)s@toks\fi}
\def\%(cp)s@do#1{\%(cp)s@bc{\%(cp)s@tc{\%(cp)s@ul{%
    \%(cp)s@it{\%(cp)s@bf{\%(cp)s@ff{#1}}}}}}}
\def\%(cp)s#1#2{\%(cp)s@reset\%(cp)s@toks#1+\relax+\%(cp)s@do{#2}}

%(styles)s

\def\%(cp)sZbs{\char`\\}
\def\%(cp)sZus{\char`\_}
\def\%(cp)sZob{\char`\{}
\def\%(cp)sZcb{\char`\}}
\def\%(cp)sZca{\char`\^}
\def\%(cp)sZam{\char`\&}
\def\%(cp)sZlt{\char`\<}
\def\%(cp)sZgt{\char`\>}
\def\%(cp)sZsh{\char`\#}
\def\%(cp)sZpc{\char`\%}
\def\%(cp)sZdl{\char`\$}
\def\%(cp)sZhy{\char`\-}
\def\%(cp)sZsq{\char`\'}
\def\%(cp)sZdq{\char`\"}
\def\%(cp)sZti{\char`\~}
% for compatibility with earlier versions
\def\%(cp)sZat{@}
\def\%(cp)sZlb{[}
\def\%(cp)sZrb{]}
\makeatother
"#;

#[cfg(test)]
mod tests {
    use super::{class, rgb};

    #[test]
    fn as_pygments_names_and_colors() {
        assert_eq!(class("Comment.Directive"), "cDirective");
        assert_eq!(class("Name.Builtin.Pseudo"), "bp");
        assert_eq!(class("Text"), "");
        assert_eq!(rgb(Some("ff8000")), "1.00,0.50,0.00");
        assert_eq!(rgb(None), "1,1,1");
    }
}
