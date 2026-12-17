// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The options all of Pygments' lexers take, and how they prepare the code
//! (`Lexer._preprocess_lexer_input`).

use std::borrow::Cow;

use crate::custom::is_space;

/// Options of a lexer, as Pygments' lexers take them
/// (`get_lexer_by_name(name, stripnl=False)`, `pygmentize -O stripnl=0`).
///
/// These are the options all lexers take, which say how the code is
/// prepared before it is lexed. A lexer turns `\r\n` and `\r` into `\n`
/// and removes a byte order mark at the start whatever they say; then, in
/// this order:
///
/// | Option | Default | What it does |
/// |---|---|---|
/// | `stripall` | off | removes whitespace at the start and the end (as Python's `str.strip()`) |
/// | `stripnl` | on | removes line ends at the start and the end (unless `stripall` is on) |
/// | `tabsize` | 0 | if more than 0, turns tabs into spaces up to the next multiple of it (as Python's `str.expandtabs`) |
/// | `ensurenl` | on | adds a line end at the end if there is none |
///
/// Robot Framework's lexer sets its `tabsize` to 2 itself (and keeps the
/// tabs in its tokens, see the compatibility notes).
///
/// ```
/// use rubricator::{Lexer, Options};
///
/// let lexer = Lexer::by_name("python").unwrap();
/// let options = Options::new().stripnl(false).tabsize(4);
/// let tokens = lexer.highlight_with("\n\tpass\n", &options);
/// let text: String = tokens.iter().map(|(_, text)| text).collect();
/// assert_eq!(text, "\n    pass");
/// ```
///
/// Some lexers take options of their own, which [`Options::set`] sets by
/// name. They apply to the lexer chosen, to both lexers of one that
/// delegates (`html+php`) and to the lexer of the code in a session, as in
/// Pygments; not to the lexers that the rules of a lexer use for parts of
/// the code, nor to code blocks in markup, which Pygments makes with their
/// defaults.
///
/// | Option | Lexers | Default | What it does |
/// |---|---|---|---|
/// | `startinline` | PHP | off | starts in PHP code, not in HTML before `<?php` |
/// | `requiredelimiters` | Lasso | off | starts in HTML, with Lasso code only within its delimiters (`[...]`, `<?lasso ... ?>`) |
/// | `start` | Typst | `markup` | starts in `markup`, `code` or `math` |
/// | `funcnamehighlighting` | PHP | on | PHP's functions are builtins |
/// | `builtinshighlighting` | Lasso | on | Lasso's builtins and members are builtins |
/// | `sourcemod` | `SourcePawn` | on | the types and functions of `SourceMod` are types and builtins |
/// | `stdlibhighlighting` | C and its kin | on | the C standard library's types (`size_t`) are types |
/// | `c99highlighting` | C and its kin | on | C99's types (`int8_t`) are types |
/// | `c11highlighting` | C and its kin | on | C11's atomic types (`atomic_int`) are types |
/// | `platformhighlighting` | C and its kin | on | Linux's types (`cpu_set_t`) are types |
/// | `handlecodeblocks` | reStructuredText, Markdown, `TiddlyWiki` | on | lexes code blocks with the lexer of their language (if built), not as strings |
/// | `handle_annotateds` | Arturo | on | lexes strings annotated with a language with its lexer (if built), not as strings |
/// | `highlight-X-header` | e-mail | off | lexes `X-` headers as the others, not as comments |
/// | `python3` | Python console sessions | on | lexes the code and tracebacks as Python 3's, not Python 2's (whose lexers need the feature `lexers-python`; without it, Python 3's lex them) |
/// | `litstyle` | literate Haskell, Cryptol and Idris | as the text starts | `bird` takes code after `>`, any other value code between `\begin{code}` and `\end{code}` (Agda always does) |
/// | `Content_Type` | MIME, e-mail | `text/plain` | the content type until a header sets it |
/// | `Multipart-Boundary` | MIME, e-mail | none | the boundary of parts until a header sets it |
/// | `Content_Transfer_Encoding` | MIME, e-mail | none | the transfer encoding until a header sets it (parts are lexed only in `7bit`, `8bit` or `quoted-printable`) |
/// | `MIME-max-level` | MIME, e-mail | -1 | if not negative, how deep MIME parts in parts are lexed (0: none) |
/// | `body_lexer` | notmuch | none | the name of the lexer of the bodies, which Pygments guesses without it (a name it has no lexer for makes them text) |
/// | `unicodelevel` | C#, Nemerle | `basic` | the characters of names: `none` ASCII's only, `basic` Unicode's but the letters of category `Lo` (as CJK's), `full` those too (`none` and `full` need the feature `lexers-dotnet`; without it, `basic`) |
///
/// C's kin are the lexers derived from Pygments' C lexers: C++, CUDA,
/// Arduino, Objective-C and others.
///
/// ```
/// use rubricator::{Lexer, Options, Token};
///
/// let php = Lexer::by_name("php").unwrap();
/// let mut options = Options::new();
/// options.set("startinline", "true").unwrap();
/// let tokens = php.highlight_with("echo 1;", &options);
/// assert_eq!(tokens.iter().next(), Some((Token::Keyword, "echo")));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    stripnl: bool,
    stripall: bool,
    ensurenl: bool,
    tabsize: usize,
    /// The lexers' own options that are set, in the order they were set
    /// (each once).
    own: Vec<(&'static str, Value)>,
}

/// The value of a lexer's own option.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Value {
    Switch(bool),
    /// One of the option's choices (in lowercase if case is ignored).
    Choice(&'static str),
    /// Any text.
    Text(String),
    /// A whole number.
    Int(i64),
    /// A list of words.
    List(Vec<String>),
}

/// What a lexer's own option takes.
enum Kind {
    /// On or off (`get_bool_opt`).
    Switch,
    /// One of these (`get_choice_opt`), ignoring case if `normcase`.
    Choice {
        choices: &'static [&'static str],
        normcase: bool,
    },
    /// Any text (`options.get`).
    Text,
    /// A whole number (`get_int_opt`; beyond 64 bits, the closest).
    Int,
    /// A list of words, given as text with spaces between them
    /// (`get_list_opt`).
    List,
}

/// The lexers' own options rubricator takes.
const OWN: &[(&str, Kind)] = &[
    ("startinline", Kind::Switch),
    ("requiredelimiters", Kind::Switch),
    (
        "start",
        Kind::Choice {
            choices: &["markup", "code", "math"],
            normcase: true,
        },
    ),
    ("funcnamehighlighting", Kind::Switch),
    ("disabledmodules", Kind::List),
    ("func_name_highlighting", Kind::Switch),
    ("disabled_modules", Kind::List),
    ("include_luau_builtins", Kind::Switch),
    ("include_roblox_builtins", Kind::Switch),
    ("additional_builtins", Kind::List),
    ("disabled_builtins", Kind::List),
    ("turbopascal", Kind::Switch),
    ("delphi", Kind::Switch),
    ("freepascal", Kind::Switch),
    ("units", Kind::List),
    ("portugol", Kind::Switch),
    ("dialect", Kind::List),
    ("treat_stdlib_adts_as_builtins", Kind::Switch),
    ("builtinshighlighting", Kind::Switch),
    ("sourcemod", Kind::Switch),
    ("stdlibhighlighting", Kind::Switch),
    ("c99highlighting", Kind::Switch),
    ("c11highlighting", Kind::Switch),
    ("platformhighlighting", Kind::Switch),
    ("handlecodeblocks", Kind::Switch),
    ("handle_annotateds", Kind::Switch),
    ("highlight-X-header", Kind::Switch),
    ("python3", Kind::Switch),
    ("litstyle", Kind::Text),
    ("Content_Type", Kind::Text),
    ("Multipart-Boundary", Kind::Text),
    ("Content_Transfer_Encoding", Kind::Text),
    ("MIME-max-level", Kind::Int),
    ("body_lexer", Kind::Text),
    (
        "unicodelevel",
        Kind::Choice {
            choices: &["none", "basic", "full"],
            normcase: false,
        },
    ),
];

/// The default options, for lexers that Pygments makes without the options
/// of the lexer that uses them.
pub(crate) static DEFAULT: Options = Options::new();

impl Default for Options {
    fn default() -> Options {
        Options::new()
    }
}

/// Why [`Options::set`] did not take a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionError(pub(crate) String);

impl std::fmt::Display for OptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for OptionError {}

impl Options {
    /// Pygments' defaults: `stripnl` and `ensurenl` on, `stripall` off,
    /// `tabsize` 0.
    pub const fn new() -> Options {
        Options {
            stripnl: true,
            stripall: false,
            ensurenl: true,
            tabsize: 0,
            own: Vec::new(),
        }
    }

    /// With `stripnl` on or off: whether line ends at the start and the
    /// end are removed.
    #[must_use]
    pub const fn stripnl(mut self, on: bool) -> Options {
        self.stripnl = on;
        self
    }

    /// With `stripall` on or off: whether whitespace at the start and the
    /// end is removed.
    #[must_use]
    pub const fn stripall(mut self, on: bool) -> Options {
        self.stripall = on;
        self
    }

    /// With `ensurenl` on or off: whether a line end is added at the end
    /// if there is none.
    #[must_use]
    pub const fn ensurenl(mut self, on: bool) -> Options {
        self.ensurenl = on;
        self
    }

    /// With this `tabsize`: if more than 0, tabs become spaces up to the
    /// next column that is a multiple of it (counting characters from the
    /// start of the line). The text grows by up to this many bytes per
    /// tab.
    #[must_use]
    pub const fn tabsize(mut self, size: usize) -> Options {
        self.tabsize = size;
        self
    }

    /// Sets the option `name` to `value`, given as text as Pygments takes
    /// it from the command line (`-O name=value`): a switch as `1`/`0`,
    /// `yes`/`no`, `true`/`false` or `on`/`off` (ignoring case), a number
    /// in decimal digits (a negative `tabsize` is 0), a choice as one of
    /// its values (ignoring case). Options rubricator does not know are
    /// ignored, as Pygments' lexers ignore options they do not take
    /// (`encoding` and `inencoding` apply only to bytes, and rubricator
    /// takes text). A lexer's own option is checked whatever the lexer,
    /// where Pygments checks it only when it makes a lexer that takes it.
    ///
    /// # Errors
    ///
    /// If the value is not one the option takes (with Pygments' message).
    ///
    /// ```
    /// use rubricator::Options;
    ///
    /// let mut options = Options::new();
    /// options.set("stripall", "yes").unwrap();
    /// assert_eq!(options, Options::new().stripall(true));
    /// assert!(options.set("tabsize", "four").is_err());
    /// ```
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), OptionError> {
        match name {
            "stripnl" => self.stripnl = switch(name, value)?,
            "stripall" => self.stripall = switch(name, value)?,
            "ensurenl" => self.ensurenl = switch(name, value)?,
            "tabsize" => self.tabsize = number(name, value)?,
            _ => {
                let Some((name, kind)) = OWN.iter().find(|(own, _)| *own == name) else {
                    return Ok(());
                };
                let value = match kind {
                    Kind::Switch => Value::Switch(switch(name, value)?),
                    Kind::Choice { choices, normcase } => {
                        Value::Choice(choice(name, value, choices, *normcase)?)
                    }
                    Kind::Text => Value::Text(value.to_owned()),
                    Kind::Int => Value::Int(integer(name, value)?),
                    Kind::List => {
                        Value::List(value.split_whitespace().map(str::to_owned).collect())
                    }
                };
                self.own.retain(|(own, _)| own != name);
                self.own.push((name, value));
            }
        }
        Ok(())
    }

    /// Whether any of the lexers' own options is set.
    #[inline]
    pub(crate) fn has_own(&self) -> bool {
        !self.own.is_empty()
    }

    /// The value of a lexer's own option, if set.
    fn own(&self, name: &str) -> Option<&Value> {
        self.own
            .iter()
            .find_map(|(own, value)| (*own == name).then_some(value))
    }

    /// Whether a lexer's own option is set to this value (a switch `true`
    /// or `false`, a choice in lowercase, a text as it is).
    pub(crate) fn is(&self, name: &str, value: &str) -> bool {
        self.own(name).is_some_and(|v| match v {
            Value::Switch(on) => value == if *on { "true" } else { "false" },
            Value::Choice(choice) => *choice == value,
            Value::Text(text) => text == value,
            Value::Int(n) => value.parse() == Ok(*n),
            Value::List(_) => false,
        })
    }

    /// Whether a lexer's own switch is on (`default` if it is not set).
    // For hand-written lexers, which may be left out.
    #[allow(dead_code)]
    pub(crate) fn switch(&self, name: &str, default: bool) -> bool {
        match self.own(name) {
            Some(Value::Switch(on)) => *on,
            _ => default,
        }
    }

    /// Whether a lexer's own option is set.
    pub(crate) fn has(&self, name: &str) -> bool {
        self.own(name).is_some()
    }

    /// The words a lexer's own option of a list is set to, if set.
    pub(crate) fn list(&self, name: &str) -> Option<&[String]> {
        match self.own(name) {
            Some(Value::List(words)) => Some(words),
            _ => None,
        }
    }

    /// The text a lexer's own option of any text is set to, if set.
    #[allow(dead_code)]
    pub(crate) fn text(&self, name: &str) -> Option<&str> {
        match self.own(name) {
            Some(Value::Text(text)) => Some(text),
            _ => None,
        }
    }

    /// With a lexer's own option of a number set to `n`.
    #[allow(dead_code)]
    pub(crate) fn with_int(mut self, name: &'static str, n: i64) -> Options {
        self.own.retain(|(own, _)| *own != name);
        self.own.push((name, Value::Int(n)));
        self
    }

    /// The number a lexer's own option of a number is set to, if set.
    #[allow(dead_code)]
    pub(crate) fn int(&self, name: &str) -> Option<i64> {
        match self.own(name) {
            Some(Value::Int(n)) => Some(*n),
            _ => None,
        }
    }

    /// The options a lexer runs with: Robot Framework's lexer sets
    /// `tabsize` itself (and expands tabs as it lexes).
    pub(crate) fn of(&self, lexer: &str) -> Cow<'_, Options> {
        if lexer == "RobotFramework" && self.tabsize != 0 {
            Cow::Owned(self.clone().tabsize(0))
        } else {
            Cow::Borrowed(self)
        }
    }

    /// The code as the lexer lexes it (Pygments' `_preprocess_lexer_input`
    /// of a `str`): without a byte order mark at the start, line ends as
    /// `\n`, then prepared as the options say.
    pub(crate) fn prepare<'a>(&self, code: &'a str) -> Cow<'a, str> {
        let code = code.strip_prefix('\u{feff}').unwrap_or(code);
        let text = if code.contains('\r') {
            Cow::Owned(code.replace("\r\n", "\n").replace('\r', "\n"))
        } else {
            Cow::Borrowed(code)
        };
        let kept = if self.stripall {
            text.trim_matches(is_space)
        } else if self.stripnl {
            text.trim_matches('\n')
        } else {
            &text
        };
        let start = kept.as_ptr() as usize - text.as_ptr() as usize;
        let mut end = start + kept.len();
        let expand = self.tabsize > 0 && kept.contains('\t');
        let mut add_line_end = self.ensurenl && !kept.ends_with('\n');
        // The line end to add may be the one removed.
        if add_line_end && text.as_bytes().get(end) == Some(&b'\n') {
            end += 1;
            add_line_end = false;
        }
        if !expand && !add_line_end {
            return match text {
                Cow::Borrowed(text) => Cow::Borrowed(text.get(start..end).unwrap_or_default()),
                Cow::Owned(mut text) => {
                    text.truncate(end);
                    text.drain(..start);
                    Cow::Owned(text)
                }
            };
        }
        let kept = text.get(start..end).unwrap_or_default();
        let mut out = String::with_capacity(kept.len() + 1);
        if expand {
            expand_tabs(kept, self.tabsize, &mut out);
        } else {
            out.push_str(kept);
        }
        if add_line_end {
            out.push('\n');
        }
        Cow::Owned(out)
    }
}

/// Python's `str.expandtabs(size)` of `text` (with `\n` the only line end
/// left), added to `out`.
fn expand_tabs(text: &str, size: usize, out: &mut String) {
    let mut column = 0usize;
    for c in text.chars() {
        match c {
            '\t' => {
                let n = size - column % size;
                out.extend(std::iter::repeat_n(' ', n));
                column = column.wrapping_add(n);
            }
            '\n' => {
                out.push(c);
                column = 0;
            }
            _ => {
                out.push(c);
                column = column.wrapping_add(1);
            }
        }
    }
}

/// Pygments' `get_bool_opt` of a text.
pub(crate) fn switch(name: &str, value: &str) -> Result<bool, OptionError> {
    match value.to_lowercase().as_str() {
        "1" | "yes" | "true" | "on" => Ok(true),
        "0" | "no" | "false" | "off" => Ok(false),
        _ => Err(OptionError(format!(
            "Invalid value {value:?} for option {name}; use 1/0, yes/no, true/false, on/off"
        ))),
    }
}

/// Pygments' `get_choice_opt` of a text.
pub(crate) fn choice(
    name: &str,
    value: &str,
    choices: &[&'static str],
    normcase: bool,
) -> Result<&'static str, OptionError> {
    let value = if normcase {
        Cow::Owned(value.to_lowercase())
    } else {
        Cow::Borrowed(value)
    };
    choices
        .iter()
        .copied()
        .find(|&c| c == value)
        .ok_or_else(|| {
            OptionError(format!(
                "Value for option {name} must be one of {}",
                choices.join(", ")
            ))
        })
}

/// The sign and the digits of a whole number as Pygments' `get_int_opt`
/// takes it (Python's `int()` of a text, in ASCII digits with single
/// underscores between them), or the error it gives.
fn digits<'a>(name: &str, value: &'a str) -> Result<(bool, &'a str), OptionError> {
    let trimmed = value.trim_matches(is_space);
    let (negative, digits) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, trimmed.get(1..).unwrap_or_default()),
        Some(b'+') => (false, trimmed.get(1..).unwrap_or_default()),
        _ => (false, trimmed),
    };
    let valid = !digits.is_empty()
        && digits
            .split('_')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    if valid {
        Ok((negative, digits))
    } else {
        Err(not_a_number(name, value))
    }
}

/// The error of Pygments' `get_int_opt`.
fn not_a_number(name: &str, value: &str) -> OptionError {
    OptionError(format!(
        "Invalid value {value:?} for option {name}; you must give an integer value"
    ))
}

/// The value of digits (with underscores), if it fits.
fn magnitude(digits: &str) -> Option<u64> {
    digits
        .bytes()
        .filter(u8::is_ascii_digit)
        .try_fold(0u64, |n, b| {
            n.checked_mul(10)?.checked_add(u64::from(b - b'0'))
        })
}

/// Pygments' `get_int_opt` of a text, 0 if negative (for `tabsize`).
fn number(name: &str, value: &str) -> Result<usize, OptionError> {
    let (negative, digits) = digits(name, value)?;
    if negative {
        return Ok(0);
    }
    magnitude(digits)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| not_a_number(name, value))
}

/// Pygments' `get_int_opt` of a text, the closest 64-bit number to it.
pub(crate) fn integer(name: &str, value: &str) -> Result<i64, OptionError> {
    let (negative, digits) = digits(name, value)?;
    let n = magnitude(digits).map_or(i64::MAX, |n| i64::try_from(n).unwrap_or(i64::MAX));
    Ok(if negative { -n } else { n })
}

#[cfg(test)]
mod tests {
    use super::Options;

    #[test]
    fn values_as_pygments_takes_them() {
        let mut options = Options::new();
        options.set("stripnl", "OFF").unwrap();
        options.set("tabsize", " +1_0 ").unwrap();
        options.set("unknown", "anything").unwrap();
        assert_eq!(options, Options::new().stripnl(false).tabsize(10));
        options.set("tabsize", "-3").unwrap();
        assert_eq!(options, Options::new().stripnl(false));
        for bad in ["", "1__0", "_1", "1_", "0x10", "99999999999999999999999"] {
            assert!(options.set("tabsize", bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            options.set("ensurenl", "maybe").unwrap_err().to_string(),
            "Invalid value \"maybe\" for option ensurenl; use 1/0, yes/no, true/false, on/off"
        );
    }

    #[test]
    fn own_options_as_pygments_takes_them() {
        let mut options = Options::new();
        options.set("start", "MATH").unwrap();
        options.set("startinline", "yes").unwrap();
        options.set("start", "Code").unwrap();
        assert_eq!(options.own.len(), 2);
        assert!(options.is("start", "code") && options.is("startinline", "true"));
        assert!(!options.is("startinline", "false") && !options.is("requiredelimiters", "true"));
        assert_eq!(
            options.set("start", "text").unwrap_err().to_string(),
            "Value for option start must be one of markup, code, math"
        );
        assert!(options.set("requiredelimiters", "2").is_err());
        assert!(options.switch("startinline", false) && options.switch("python3", true));
        options.set("python3", "0").unwrap();
        options.set("litstyle", "Bird").unwrap();
        options.set("MIME-max-level", "-2").unwrap();
        assert_eq!(options.int("MIME-max-level"), Some(-2));
        options
            .set("MIME-max-level", "99999999999999999999")
            .unwrap();
        assert_eq!(options.int("MIME-max-level"), Some(i64::MAX));
        assert!(options.set("MIME-max-level", "1.5").is_err());
        assert!(options.set("unicodelevel", "None").is_err());
        options.set("unicodelevel", "none").unwrap();
        assert!(options.is("unicodelevel", "none"));
        assert!(!options.switch("python3", true));
        assert_eq!(options.text("litstyle"), Some("Bird"));
        assert_eq!(options.text("start"), None);
    }

    #[test]
    fn code_is_prepared_as_pygments_prepares_it() {
        let code = "\u{feff}\n \r\n\ta\tbc\td\r\x1c \n\n";
        let cases = [
            (Options::new(), " \n\ta\tbc\td\n\x1c \n"),
            (Options::new().stripall(true), "a\tbc\td\n"),
            (Options::new().stripnl(false), "\n \n\ta\tbc\td\n\x1c \n\n"),
            (Options::new().ensurenl(false), " \n\ta\tbc\td\n\x1c "),
            (Options::new().tabsize(4), " \n    a   bc  d\n\x1c \n"),
        ];
        for (options, want) in cases {
            assert_eq!(options.prepare(code), want, "{options:?}");
        }
        // Code that needs no more than line ends removed is not copied.
        for code in ["a\tb\n", "\n\na\tb\n\n", "a\tb"] {
            let prepared = Options::new().ensurenl(!code.ends_with('b')).prepare(code);
            assert!(matches!(
                prepared,
                std::borrow::Cow::Borrowed("a\tb\n" | "a\tb")
            ));
        }
        assert_eq!(
            Options::new()
                .stripall(true)
                .ensurenl(false)
                .prepare(" \t "),
            ""
        );
    }
}
