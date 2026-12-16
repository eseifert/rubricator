// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' HTML formatter (`HtmlFormatter`).

use crate::options::{OptionError, switch};
use crate::style::{Style, TokenStyle, class};

/// Pygments' HTML formatter (`HtmlFormatter`), with the options it takes
/// as `pygmentize -f html -O NAME=VALUE` takes them.
///
/// | Option | Default | What it does |
/// |---|---|---|
/// | `style` | `default` | the style (see [`Style`]) |
/// | `cssclass` | `highlight` | the class of the `div` around the code, before the classes of the style sheet if given |
/// | `classprefix` | none | text before each class of a token type |
/// | `nobackground` | off | leaves the style's background out of the style sheet |
///
/// ```
/// use rubricator::HtmlFormatter;
///
/// let mut html = HtmlFormatter::new();
/// html.set("style", "monokai").unwrap();
/// let css = html.style_defs(Some(&[".highlight"]));
/// assert!(css.contains(".highlight .k { color: #66D9EF } /* Keyword */"));
/// ```
#[derive(Debug, Clone)]
pub struct HtmlFormatter {
    style: Style,
    /// The `cssclass` option, if given.
    cssclass: Option<String>,
    classprefix: String,
    nobackground: bool,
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
            cssclass: None,
            classprefix: String::new(),
            nobackground: false,
        }
    }

    /// Sets the option `name` to `value`, given as text as Pygments takes
    /// it from the command line (a switch as `1`/`0`, `yes`/`no`,
    /// `true`/`false` or `on`/`off`, ignoring case). Options rubricator does
    /// not know are ignored, as Pygments' formatters ignore them.
    ///
    /// # Errors
    ///
    /// If the value is not one the option takes, or the style does not
    /// exist.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            "style" => {
                self.style = Style::by_name(value).ok_or_else(|| {
                    OptionError(format!("Could not find style module {value:?}."))
                })?;
            }
            "cssclass" => self.cssclass = Some(value.to_owned()),
            "classprefix" => value.clone_into(&mut self.classprefix),
            "nobackground" => self.nobackground = switch(name, value)?,
            _ => {}
        }
        Ok(())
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
        let own = self
            .cssclass
            .as_ref()
            .map_or(String::new(), |c| format!(".{c}"));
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
        for name in self.style.types() {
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
