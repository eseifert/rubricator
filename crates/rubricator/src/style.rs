// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' styles (`pygments.styles`): the colors and fonts of token
//! types, resolved from a style's rules as Pygments' `StyleMeta` resolves
//! them.

use std::sync::OnceLock;

use crate::Token;
use crate::styles::{STANDARD_TYPES, STYLE_DEFAULT, STYLES};

/// A style as `scripts/gen_styles.py` writes it.
pub(crate) struct StyleData {
    pub(crate) name: &'static str,
    pub(crate) background: &'static str,
    pub(crate) highlight: &'static str,
    /// The headline of Pygments' documentation of the style.
    pub(crate) description: &'static str,
    /// The colors of line numbers: color and background, then those of
    /// special line numbers.
    pub(crate) line_numbers: [&'static str; 4],
    /// The rules, a line each: the token type's name (`Token` for the
    /// root), then the definition (`bold #ff0000 bg:#000000`), if any.
    pub(crate) rules: &'static str,
    /// The types and their styles, resolved on first use.
    pub(crate) table: OnceLock<Table>,
}

/// A style resolved: the types it has in the order of Pygments' `_styles`,
/// and the style of each.
#[derive(Debug)]
pub(crate) struct Table {
    types: Vec<&'static str>,
    styles: Vec<TokenStyle>,
}

/// One of Pygments' styles (`pygments.styles`), by which formatters color
/// tokens.
///
/// ```
/// use rubricator::{Style, Token};
///
/// let style = Style::by_name("monokai").unwrap();
/// assert_eq!(style.background_color(), "#272822");
/// let keyword = style.for_token(Token::KeywordNamespace);
/// assert_eq!(keyword.color, Some("ff4689"));
/// ```
#[derive(Clone, Copy)]
pub struct Style(&'static StyleData);

impl std::fmt::Debug for Style {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Style").field(&self.0.name).finish()
    }
}

/// Pygments' default style, `default`.
impl Default for Style {
    fn default() -> Style {
        Style(&STYLE_DEFAULT)
    }
}

impl PartialEq for Style {
    fn eq(&self, other: &Style) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for Style {}

/// How a style shows the tokens of a type (Pygments' `style_for_token`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the font attributes of Pygments' style_for_token, each on or off"
)]
pub struct TokenStyle {
    /// The color of the text: six hexadecimal digits (`ff0000`, without
    /// `#`), as Pygments keeps colors.
    pub color: Option<&'static str>,
    /// The color of the background.
    pub bgcolor: Option<&'static str>,
    /// The color of a border.
    pub border: Option<&'static str>,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Underlined.
    pub underline: bool,
    /// In a roman font.
    pub roman: bool,
    /// In a sans-serif font.
    pub sans: bool,
    /// In a monospaced font.
    pub mono: bool,
}

impl TokenStyle {
    /// This style changed by a rule's definition (`StyleMeta`).
    fn apply(mut self, definition: &'static str) -> TokenStyle {
        for word in definition.split_ascii_whitespace() {
            match word {
                "noinherit" => {}
                "bold" => self.bold = true,
                "nobold" => self.bold = false,
                "italic" => self.italic = true,
                "noitalic" => self.italic = false,
                "underline" => self.underline = true,
                "nounderline" => self.underline = false,
                "roman" => self.roman = true,
                "sans" => self.sans = true,
                "mono" => self.mono = true,
                _ => {
                    if let Some(color) = word.strip_prefix("bg:") {
                        self.bgcolor = color_of(color);
                    } else if let Some(color) = word.strip_prefix("border:") {
                        self.border = color_of(color);
                    } else {
                        self.color = color_of(word);
                    }
                }
            }
        }
        self
    }
}

/// A color as Pygments keeps it (`colorformat`: without `#`; none if empty).
fn color_of(text: &'static str) -> Option<&'static str> {
    Some(text.strip_prefix('#').unwrap_or(text)).filter(|c| !c.is_empty())
}

/// The name of a token type's parent (none for `Token`, the root).
pub(crate) fn parent(name: &str) -> Option<&str> {
    match name.rsplit_once('.') {
        Some((parent, _)) => Some(parent),
        None if name == "Token" => None,
        None => Some("Token"),
    }
}

/// Whether a token type is one of Pygments' standard types.
pub(crate) fn is_standard(name: &str) -> bool {
    STANDARD_TYPES.iter().any(|(n, _)| *n == name)
}

/// The short class name of a token type: Pygments' for its standard types,
/// else that of its nearest standard parent, then a hyphen and each further
/// part of its name (`_get_ttype_class`).
pub(crate) fn class(name: &str) -> String {
    let mut base = name;
    let mut rest = String::new();
    loop {
        if let Some((_, short)) = STANDARD_TYPES.iter().find(|(n, _)| *n == base) {
            return format!("{short}{rest}");
        }
        let (parent, last) = match base.rsplit_once('.') {
            Some(split) => split,
            // `Token` is a standard type: this is a child of it.
            None => ("Token", base),
        };
        rest = format!("-{last}{rest}");
        base = parent;
    }
}

/// The style an option names (`style=monokai`), or Pygments' error.
pub(crate) fn by_option(value: &str) -> Result<Style, crate::OptionError> {
    Style::by_name(value)
        .ok_or_else(|| crate::OptionError(format!("Could not find style module {value:?}.")))
}

impl Style {
    /// The style of this name (`get_style_by_name`): `default`, `monokai`,
    /// `friendly`, ... (all of [`Style::all`]).
    pub fn by_name(name: &str) -> Option<Style> {
        STYLES.iter().find(|s| s.name == name).map(|s| Style(s))
    }

    /// All of Pygments' styles, in its order (`STYLE_MAP`).
    pub fn all() -> impl Iterator<Item = Style> {
        STYLES.iter().map(|s| Style(s))
    }

    /// Pygments' name of the style (`default`).
    pub fn name(self) -> &'static str {
        self.0.name
    }

    /// What the style is, in a sentence (Pygments' words: "The default
    /// style (inspired by Emacs 22).").
    pub fn description(self) -> &'static str {
        self.0.description
    }

    /// The color of the background (as the style has it: `#f8f8f8`).
    pub fn background_color(self) -> &'static str {
        self.0.background
    }

    /// The color of the background of highlighted lines.
    pub fn highlight_color(self) -> &'static str {
        self.0.highlight
    }

    /// The color of line numbers (`inherit` unless the style says so).
    pub fn line_number_color(self) -> &'static str {
        self.0.line_numbers[0]
    }

    /// The color of the background of line numbers.
    pub fn line_number_background_color(self) -> &'static str {
        self.0.line_numbers[1]
    }

    /// The color of special line numbers (every `linenospecial`th).
    pub fn line_number_special_color(self) -> &'static str {
        self.0.line_numbers[2]
    }

    /// The color of the background of special line numbers.
    pub fn line_number_special_background_color(self) -> &'static str {
        self.0.line_numbers[3]
    }

    /// How the style shows tokens of this type: as its rules for the type
    /// and its parents say (a rule adds to its parent's, unless it says
    /// `noinherit`), or for a type the style has no rule for and that is
    /// none of Pygments' standard types, as for its nearest parent that is.
    pub fn for_token(self, token: Token) -> TokenStyle {
        self.nearest(token.name()).1
    }

    /// The type of this name or its nearest parent that the style has, and
    /// its style.
    pub(crate) fn nearest(self, name: &str) -> (&'static str, TokenStyle) {
        let table = self.table();
        let mut name = name;
        loop {
            if let Some(i) = table.types.iter().position(|t| *t == name) {
                let style = table.styles.get(i).copied().unwrap_or_default();
                return (table.types.get(i).copied().unwrap_or("Token"), style);
            }
            match parent(name) {
                Some(p) => name = p,
                None => return ("Token", self.compute("Token")),
            }
        }
    }

    /// The table of the style, resolved once.
    fn table(self) -> &'static Table {
        self.0.table.get_or_init(|| {
            let types = self.compute_types();
            let styles = types.iter().map(|name| self.compute(name)).collect();
            Table { types, styles }
        })
    }

    /// The definition of the rule for exactly this type, if any.
    fn rule(self, name: &str) -> Option<&'static str> {
        self.0.rules.lines().find_map(|line| {
            let (ttype, definition) = line.split_once(' ').unwrap_or((line, ""));
            (ttype == name).then_some(definition)
        })
    }

    /// The style of a type that the style has (resolved once, see
    /// [`Style::compute`]).
    pub(crate) fn resolve(self, name: &str) -> TokenStyle {
        let table = self.table();
        match table.types.iter().position(|t| *t == name) {
            Some(i) => table.styles.get(i).copied().unwrap_or_default(),
            None => self.compute(name),
        }
    }

    /// The style of a type: from the root down, each type's rule added to
    /// its parent's (or to the root's, with `noinherit`).
    fn compute(self, name: &str) -> TokenStyle {
        let root = TokenStyle::default().apply(self.rule("Token").unwrap_or_default());
        if name == "Token" {
            return root;
        }
        let mut style = root;
        for (i, _) in name.match_indices('.').chain([(name.len(), "")]) {
            let definition = self
                .rule(name.get(..i).unwrap_or_default())
                .unwrap_or_default();
            let base = if definition
                .split_ascii_whitespace()
                .any(|w| w == "noinherit")
            {
                root
            } else {
                style
            };
            style = base.apply(definition);
        }
        style
    }

    /// The types the style resolves, in the order of Pygments' `_styles`:
    /// those of its own rules in their order, then the standard types it
    /// has no rule for, each after its parents (that are not before it).
    pub(crate) fn types(self) -> &'static [&'static str] {
        &self.table().types
    }

    /// [`Style::types`], from the rules.
    fn compute_types(self) -> Vec<&'static str> {
        let own = self
            .0
            .rules
            .lines()
            .map(|line| line.split(' ').next().unwrap_or_default());
        let own_names: Vec<&'static str> = own.clone().collect();
        let rest = STANDARD_TYPES
            .iter()
            .map(|(n, _)| *n)
            .filter(|n| !own_names.contains(n));
        let mut types: Vec<&'static str> = Vec::new();
        for name in own.chain(rest) {
            // The root, then each part longer, then the type itself.
            let mut chain = vec!["Token"];
            if name != "Token" {
                chain.extend(name.match_indices('.').filter_map(|(i, _)| name.get(..i)));
                chain.push(name);
            }
            for part in chain {
                if !types.contains(&part) {
                    types.push(part);
                }
            }
        }
        types
    }
}

#[cfg(test)]
mod tests {
    use super::{Style, class, parent};

    #[test]
    fn classes_as_pygments_names_them() {
        assert_eq!(class("Name.Builtin.Pseudo"), "bp");
        assert_eq!(class("Comment.PreProc"), "c-PreProc");
        assert_eq!(class("Generic.Underline.Wavy"), "g-Underline-Wavy");
        assert_eq!(class("Text"), "");
        assert_eq!(class("Token"), "");
        assert_eq!(class("ChordModifier"), "-ChordModifier");
        assert_eq!(parent("Name"), Some("Token"));
        assert_eq!(parent("Token"), None);
    }

    /// Each style resolves each type as Pygments does (`tests/styles.json`,
    /// from `scripts/gen_cases.py`), and the types it leaves out to
    /// nothing.
    #[test]
    fn styles_resolve_as_pygments_does() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/styles.json");
        let fixtures: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let styles = fixtures["styles"].as_array().unwrap();
        assert_eq!(styles.len(), Style::all().count());
        for (fixture, style) in styles.iter().zip(Style::all()) {
            assert_eq!(fixture["name"], style.name());
            assert_eq!(fixture["description"], style.description());
            assert_eq!(fixture["background"], style.background_color());
            assert_eq!(fixture["highlight"], style.highlight_color());
            let numbers = [
                style.line_number_color(),
                style.line_number_background_color(),
                style.line_number_special_color(),
                style.line_number_special_background_color(),
            ];
            assert_eq!(fixture["line_numbers"], serde_json::json!(numbers));
            let types = fixture["types"].as_object().unwrap();
            for &name in style.types() {
                let got = style.resolve(name);
                let got = serde_json::json!([
                    got.color,
                    got.bgcolor,
                    got.border,
                    got.bold,
                    got.italic,
                    got.underline,
                    got.roman,
                    got.sans,
                    got.mono,
                ]);
                let want = types.get(name).cloned().unwrap_or_else(|| {
                    serde_json::json!([null, null, null, false, false, false, false, false, false])
                });
                assert_eq!(got, want, "{}: {name}", style.name());
            }
            for name in types.keys() {
                assert!(
                    style.types().contains(&name.as_str()),
                    "{}: {name}",
                    style.name()
                );
            }
        }
    }

    #[test]
    fn styles_by_name() {
        assert_eq!(Style::all().count(), 50);
        assert_eq!(Style::by_name("default").map(Style::name), Some("default"));
        assert!(Style::by_name("Default").is_none());
    }
}
