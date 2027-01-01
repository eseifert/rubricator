// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Syntax highlighting with the lexers of Pygments, compiled to Rust.
//!
//! rubricator splits code into tokens of Pygments' token types, exactly as
//! Pygments' lexers do, so that tools can highlight code as Pygments would
//! (and as docutils and Sphinx do with it) and use its style sheets.
//!
//! [`Lexer::by_name`] knows Pygments' names and aliases of the languages
//! rubricator has a lexer for, and [`is_pygments_name`] those Pygments has
//! a lexer for. [`Lexer::highlight`] prepares the code as Pygments does
//! (line ends, blank lines at the start and the end) and returns its
//! tokens, adjacent tokens of the same type joined, without the line end
//! Pygments adds at the end (as docutils' `code_analyzer` gives them);
//! [`Lexer::tokens`] returns them as Pygments' `get_tokens` does, not
//! joined and with that line end. [`Lexer::highlight_with`] and
//! [`Lexer::tokens_with`] take the [`Options`] all of Pygments' lexers take
//! (`stripnl`, `stripall`, `ensurenl`, `tabsize`).
//!
//! The lexers are generated from Pygments' grammars: per state of a
//! grammar, a deterministic automaton finds the rule that Pygments' regular
//! expressions would match, and the lexer follows Pygments' states and
//! rules. Their data is embedded in a compact form and decoded when a lexer
//! is first used; [`LoadedLexer`] loads the data of lexers left out of the
//! build at run time. They never backtrack and need no regular expression engine. Input
//! that would make Pygments' regular expressions look far ahead again and
//! again exhausts a budget of steps proportional to the length of the code,
//! after which the rest of the code is one plain token: lexing takes time
//! linear in the length of the code on any input.
//!
//! ```
//! use rubricator::{Lexer, Token};
//!
//! let lexer = Lexer::by_name("python").unwrap();
//! let highlighted = lexer.highlight("print(1)");
//! let tokens: Vec<_> = highlighted.iter().collect();
//! assert_eq!(tokens[0], (Token::NameBuiltin, "print"));
//! assert_eq!(tokens[1], (Token::Punctuation, "("));
//! ```

use std::borrow::Cow;
use std::ops::Range;

// Each lexer uses the parts its grammar needs: with lexers left out (or
// none needing a part), parts go unused.
mod analyse;
#[allow(dead_code)]
mod codec;
#[allow(dead_code)]
mod custom;
#[allow(dead_code)]
mod data;
#[allow(dead_code)]
mod engine;
// Generated (by `rubricator-gen`), and kept as it is written.
#[rustfmt::skip]
mod generated;
mod formatter;
mod html;
#[allow(dead_code)]
mod interp;
mod latex;
// Line ends: some splitters only some lexers use.
#[allow(dead_code)]
mod lines;
mod options;
mod output;
mod rtf;
mod style;
// Generated (by `scripts/gen_styles.py`).
#[rustfmt::skip]
mod styles;
mod svg;
mod tables;
mod terminal;
mod typst;

pub use formatter::Formatter;
pub use html::HtmlFormatter;
pub use options::{OptionError, Options};
pub use style::{Style, TokenStyle};

macro_rules! tokens {
    ($($variant:ident, $name:literal, $long:literal, $short:literal;)*) => {
        /// A token type of Pygments (`pygments.token`), with the names
        /// docutils and Pygments give it as classes.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Token {
            $(
                #[doc = concat!("Pygments' `Token.", $name, "`.")]
                $variant,
            )*
        }

        impl Token {
            /// Pygments' name of the type in lowercase, without `token.`
            /// (`literal.string.double`).
            fn long(self) -> &'static str {
                match self {
                    $(Token::$variant => $long,)*
                }
            }

            /// The type of this variant's name (in a lexer's data).
            pub(crate) fn from_variant(name: &str) -> Option<Token> {
                match name {
                    $(stringify!($variant) => Some(Token::$variant),)*
                    _ => None,
                }
            }

            /// Pygments' name of the type without `Token.`
            /// (`Literal.String.Double`, `Text` for plain text), as Python's
            /// `str()` gives it after `Token.`.
            pub fn name(self) -> &'static str {
                match self {
                    $(Token::$variant => $name,)*
                }
            }

            /// Pygments' short class name (`s2`), as its HTML formatter and
            /// docutils' `short` token names use it; empty for plain text.
            /// A type that is not one of Pygments' standard types (which some
            /// lexers make up) has the name of its nearest standard parent,
            /// then a hyphen and each further part of its name (`s-Multiline`).
            pub fn short_name(self) -> &'static str {
                match self {
                    $(Token::$variant => $short,)*
                }
            }
        }
    };
}

// The token types: Pygments' and those its lexers make up (generated by
// `scripts/gen_tables.py`).
include!("token_types.rs");

impl Token {
    /// The classes of docutils' `long` token names: the parts of the type's
    /// name in lowercase (`literal`, `string`, `double`), without `text` and
    /// `token` (which types that lexers make up may have: USD's
    /// `Keyword.Token` is `keyword`).
    pub fn long_classes(self) -> impl Iterator<Item = &'static str> {
        self.long()
            .split('.')
            .filter(|part| *part != "text" && *part != "token")
    }
}

impl Token {
    /// Whether the type is `parent` (Pygments' name in lowercase, without
    /// `token.`) or one of its subtypes, as Python's `token in parent`.
    pub(crate) fn is_in(self, parent: &str) -> bool {
        let long = self.long();
        long.strip_prefix(parent)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
    }
}

/// Code split into tokens (see [`Lexer::highlight`] and [`Lexer::tokens`]).
#[derive(Debug, Clone)]
pub struct Highlighted<'a> {
    text: Cow<'a, str>,
    /// The tokens: their types and lengths, one after the other from the
    /// start of the text.
    tokens: Vec<(Token, u32)>,
    /// The entries that continue the token of the entry before (a token
    /// longer than `u32::MAX` bytes takes several), in order.
    continued: Vec<usize>,
}

impl Highlighted<'_> {
    /// The text of all tokens, one after the other.
    pub(crate) fn covered(&self) -> &str {
        let len: usize = self.tokens.iter().map(|&(_, len)| len as usize).sum();
        self.text.get(..len).unwrap_or_default()
    }

    /// The tokens and their text, in order.
    pub fn iter(&self) -> impl Iterator<Item = (Token, &str)> {
        let (mut i, mut at, mut c) = (0, 0usize, 0);
        // Whether any entry continues a token (none but in code of more than
        // 4 GiB): the test stays out of the loop otherwise.
        let split = !self.continued.is_empty();
        std::iter::from_fn(move || {
            let &(token, len) = self.tokens.get(i)?;
            i += 1;
            let start = at;
            at += len as usize;
            while split
                && self.continued.get(c) == Some(&i)
                && let Some(&(_, more)) = self.tokens.get(i)
            {
                at += more as usize;
                i += 1;
                c += 1;
            }
            Some((token, self.text.get(start..at).unwrap_or_default()))
        })
    }
}

/// How much one of Pygments' analysers says code looks like its language
/// (see [`Lexer::scores`]).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Score {
    /// Pygments' first alias of the lexer (`python`).
    pub alias: &'static str,
    /// The score: more than 0, at most 1.
    pub score: f64,
}

/// A lexer of a language.
///
/// [`Lexer::all`] lists the lexers rubricator has; each is behind the Cargo
/// feature of its grammar's name (all are on by default).
#[derive(Clone, Copy)]
pub struct Lexer(&'static engine::Info);

impl PartialEq for Lexer {
    fn eq(&self, other: &Lexer) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for Lexer {}

impl std::fmt::Debug for Lexer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Lexer").field(&self.0.name).finish()
    }
}

impl Lexer {
    /// The lexer of a language by one of Pygments' names for it
    /// (`get_lexer_by_name`, ignoring case), if rubricator has one.
    pub fn by_name(name: &str) -> Option<Lexer> {
        generated::by_alias(&name.to_lowercase()).map(Lexer)
    }

    /// The lexer Pygments picks for a file of this name
    /// (`get_lexer_for_filename` without the code), if rubricator has it.
    ///
    /// Only the last component of the path counts (after the last `/` or
    /// `\\`). Of all of Pygments' lexers whose file name patterns match it,
    /// Pygments takes the one of the highest priority, preferring patterns
    /// without `*`; if rubricator lacks that lexer, there is none, even if
    /// another lexer's pattern matches too.
    ///
    /// ```
    /// use rubricator::Lexer;
    ///
    /// assert_eq!(Lexer::for_filename("src/main.py").map(Lexer::name), Some("Python"));
    /// assert_eq!(Lexer::for_filename("BUILD.bazel").map(Lexer::name), Some("Python"));
    /// ```
    pub fn for_filename(path: &str) -> Option<Lexer> {
        let name: Vec<char> = path
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(path)
            .chars()
            .collect();
        let mut pattern = Vec::new();
        tables::FILENAMES
            .iter()
            .find(|(p, _)| {
                pattern.clear();
                pattern.extend(p.chars());
                fnmatch(&pattern, &name)
            })
            .and_then(|&(_, alias)| generated::by_alias(alias))
            .map(Lexer)
    }

    /// The lexer Pygments picks for a file of this name with this code
    /// (`get_lexer_for_filename(name, code)`), if rubricator has it.
    ///
    /// As [`Lexer::for_filename`], but the lexers whose file name patterns
    /// match are rated by the score of their analyser for the code
    /// (`analyse_text`: how much it looks like their language, 0 to 1) plus
    /// a half for a pattern without `*`, then by class name; with no code,
    /// by their priority as [`Lexer::for_filename`]. The analysers are those
    /// of all of Pygments' lexers, whatever rubricator is built with, so the
    /// choice is Pygments' (and none if rubricator lacks the lexer chosen).
    ///
    /// ```
    /// use rubricator::Lexer;
    ///
    /// let matlab = "function y = f(x)\n  y = x;\nend\n";
    /// assert_eq!(Lexer::for_filename_and_code("f.m", matlab).map(Lexer::name), Some("Matlab"));
    /// // Without code, Pygments takes Prolog for `x.pl`.
    /// let perl = "my $x = 1;\n";
    /// assert_eq!(Lexer::for_filename_and_code("x.pl", perl).map(Lexer::name), Some("Perl"));
    /// ```
    pub fn for_filename_and_code(path: &str, code: &str) -> Option<Lexer> {
        analyse::for_filename(path, code)
            .and_then(generated::by_alias)
            .map(Lexer)
    }

    /// The lexer Pygments guesses for a file of this name with this code
    /// (`guess_lexer_for_filename`), if rubricator has it.
    ///
    /// Of the lexers whose file name patterns or alias patterns
    /// (`alias_filenames`, as `*.txt` for some) match, the only one, or the
    /// one whose analyser scores the code highest, then by whether the
    /// pattern is one of its file name patterns, by priority and by class
    /// name. Where several lexers score 1, Pygments takes the first of a set,
    /// which depends on the hashes of the classes; this takes the best of
    /// them by the same order.
    pub fn guess_for_filename(path: &str, code: &str) -> Option<Lexer> {
        analyse::guess_for_filename(path, code)
            .and_then(generated::by_alias)
            .map(Lexer)
    }

    /// The lexer Pygments guesses for code alone (`guess_lexer`), if
    /// rubricator has it.
    ///
    /// A Vim modeline in the first or last lines (`vim: set ft=python:`)
    /// names it; else the analysers of all of Pygments' lexers score the
    /// code, in the order of their class names: the first that scores 1, or
    /// else the first that scores highest. None if none scores more than 0.
    ///
    /// ```
    /// use rubricator::Lexer;
    ///
    /// let code = "#!/usr/bin/env python\nprint(1)\n";
    /// assert_eq!(Lexer::guess(code).map(Lexer::name), Some("Python"));
    /// let code = "# vim: ft=ruby\nputs 1\n";
    /// assert_eq!(Lexer::guess(code).map(Lexer::name), Some("Ruby"));
    /// ```
    pub fn guess(code: &str) -> Option<Lexer> {
        analyse::guess(code)
            .and_then(generated::by_alias)
            .map(Lexer)
    }

    /// The scores that Pygments' analysers (`analyse_text`) give the code,
    /// those above 0, in the order [`Lexer::guess`] tries them (that of
    /// Pygments' lexer classes by name), for applications that choose by
    /// their own thresholds. They name lexers rubricator may not have built
    /// ([`Lexer::by_name`] finds those it has).
    ///
    /// Scores are Pygments' values, not probabilities: most lexers have no
    /// analyser (and score 0, so they are not listed), many analysers give
    /// a fixed value when a pattern or a word is found, and `guess` takes
    /// the first that scores 1 at once. A Vim modeline, which `guess`
    /// follows first, is no score.
    ///
    /// ```
    /// use rubricator::Lexer;
    ///
    /// let scores = Lexer::scores("#!/usr/bin/env python3\nprint(1)\n");
    /// let python = scores.iter().find(|s| s.alias == "python").unwrap();
    /// assert_eq!(python.score, 1.0);
    /// ```
    pub fn scores(code: &str) -> Vec<Score> {
        analyse::scores(code)
            .map(|(alias, score)| Score { alias, score })
            .collect()
    }

    /// Pygments' patterns of the names of the files the lexer is for
    /// (`filenames`: `*.py`, `SConstruct`), in its order.
    pub fn filenames(self) -> impl Iterator<Item = &'static str> {
        // The lexer's class in Pygments' table (by its first alias): class,
        // alias, priority, file name patterns, alias patterns.
        let alias = self.0.aliases.first().copied().unwrap_or_default();
        let patterns = tables::CLASSES
            .split('\n')
            .find(|line| line.split('\t').nth(1) == Some(alias))
            .and_then(|line| line.split('\t').nth(3))
            .unwrap_or_default();
        patterns.split('\x1f').filter(|p| !p.is_empty())
    }

    /// Pygments' MIME types of the lexer (`mimetypes`: `text/x-python`),
    /// sorted.
    pub fn mimetypes(self) -> impl Iterator<Item = &'static str> {
        let alias = self.0.aliases.first().copied().unwrap_or_default();
        tables::MIMETYPES
            .iter()
            .filter(move |&&(_, a)| a == alias)
            .map(|&(mimetype, _)| mimetype)
    }

    /// The lexer Pygments has for a MIME type (`get_lexer_for_mimetype`,
    /// `text/x-python`), if rubricator has it.
    pub fn for_mimetype(mimetype: &str) -> Option<Lexer> {
        let i = tables::MIMETYPES
            .binary_search_by(|&(m, _)| m.cmp(mimetype))
            .ok()?;
        let &(_, alias) = tables::MIMETYPES.get(i)?;
        generated::by_alias(alias).map(Lexer)
    }

    /// The lexers rubricator has (with the features it is built with).
    pub fn all() -> impl Iterator<Item = Lexer> {
        generated::LEXERS.iter().map(|info| Lexer(info))
    }

    /// Pygments' name of the lexer (`Python`, `TeX`).
    pub fn name(self) -> &'static str {
        self.0.name
    }

    /// Pygments' aliases of the lexer (`python`, `py`, ...), the names
    /// [`Lexer::by_name`] knows it by.
    pub fn aliases(self) -> &'static [&'static str] {
        self.0.aliases
    }

    /// Splits `code` into tokens.
    ///
    /// Like Pygments, the lexer removes a byte order mark, turns `\r\n` and
    /// `\r` into `\n`, removes line ends at the start and the end and adds
    /// one at the end; like docutils, it joins adjacent tokens of the same
    /// type and removes that final line end again. A rule that matches
    /// nothing gives an empty token, as in Pygments, which docutils keeps
    /// (unless it joins the token before).
    pub fn highlight(self, code: &str) -> Highlighted<'_> {
        self.highlight_with(code, &Options::new())
    }

    /// Splits `code` into tokens as [`Lexer::highlight`] does, with the
    /// code prepared as the options say (with the default options, the
    /// same).
    pub fn highlight_with<'a>(self, code: &'a str, options: &Options) -> Highlighted<'a> {
        let options = options.of(self.0.name);
        highlight(code, &options, true, |text, cx| {
            self.0.lex(text, 0, &[], cx);
        })
    }

    /// Splits `code` into tokens as Pygments' `get_tokens` gives them.
    ///
    /// The code is prepared as for [`Lexer::highlight`], but the tokens are
    /// those the lexer yields, one by one: adjacent tokens of the same type
    /// are not joined, and the last ends with the line end that Pygments
    /// adds. Joined, they are the tokens of [`Lexer::highlight`] (but for
    /// that line end). Pygments' formatters take these tokens.
    ///
    /// ```
    /// use rubricator::{Lexer, Token};
    ///
    /// let lexer = Lexer::by_name("python").unwrap();
    /// let tokens = lexer.tokens("'a'");
    /// let tokens: Vec<_> = tokens.iter().collect();
    /// let quote = (Token::StringSingle, "'");
    /// let a = (Token::StringSingle, "a");
    /// assert_eq!(tokens, [quote, a, quote, (Token::Whitespace, "\n")]);
    /// let joined = lexer.highlight("'a'");
    /// assert_eq!(joined.iter().collect::<Vec<_>>(), [(Token::StringSingle, "'a'")]);
    /// ```
    pub fn tokens(self, code: &str) -> Highlighted<'_> {
        self.tokens_with(code, &Options::new())
    }

    /// Splits `code` into tokens as [`Lexer::tokens`] does, with the code
    /// prepared as the options say (with the default options, the same).
    /// Without `ensurenl`, the last token ends with a line end only if the
    /// code does.
    ///
    /// ```
    /// use rubricator::{Lexer, Options, Token};
    ///
    /// let lexer = Lexer::by_name("python").unwrap();
    /// let tokens = lexer.tokens_with("x\n\n", &Options::new().stripnl(false));
    /// let tokens: Vec<_> = tokens.iter().collect();
    /// assert_eq!(tokens, [(Token::Name, "x"), (Token::Whitespace, "\n"), (Token::Whitespace, "\n")]);
    /// ```
    pub fn tokens_with<'a>(self, code: &'a str, options: &Options) -> Highlighted<'a> {
        let options = options.of(self.0.name);
        highlight(code, &options, false, |text, cx| {
            self.0.lex(text, 0, &[], cx);
        })
    }
}

/// The tokens `lex` makes of `code`, prepared as the options say, and
/// joined as [`Lexer::highlight`] says if `join`, else as Pygments gives
/// them.
fn highlight<'a>(
    code: &'a str,
    options: &Options,
    join: bool,
    lex: impl FnOnce(&str, &mut engine::Cx<'_>),
) -> Highlighted<'a> {
    let text = options.prepare(code);
    // Code has about one token per ten bytes (less often more than one per
    // five), each of 8 bytes; the list grows where it needs to.
    let mut out = Out {
        tokens: Vec::with_capacity(text.len() / 16 + 16),
        join,
        ..Out::default()
    };
    let mut cx = engine::Cx::new(&mut out, &text);
    cx.options = options;
    lex(&text, &mut cx);
    let end = if out.end == usize::MAX { 0 } else { out.end };
    let Out {
        mut tokens,
        mut continued,
        ..
    } = out;
    // docutils removes the line end Pygments adds (`removesuffix`), and the
    // last token if that leaves it empty.
    if join && let Some((_, len)) = tokens.last_mut() {
        if end > 0 && text.as_bytes().get(end - 1) == Some(&b'\n') && *len > 0 {
            *len -= 1;
        }
        if *len == 0 {
            tokens.pop();
            if continued.last() == Some(&tokens.len()) {
                continued.pop();
            }
        }
    }
    tokens.shrink_to_fit();
    Highlighted {
        text,
        tokens,
        continued,
    }
}

/// A lexer loaded at run time from data in rubricator's format, such as the
/// files of the lexers in the repository (`crates/rubricator/src/generated`,
/// `NAME.bin`), for lexers left out of the build to keep it small.
///
/// The data must be of this version of rubricator (the format changes with
/// it), and the hand-written parts and other lexers it names must be built
/// in (by their Cargo features). Loading checks the data: data that loads
/// gives tokens in time linear in the length of the code, like the lexers
/// built in, and data from an untrusted source cannot make the library
/// panic, hang or take more than some tens of MiB.
///
/// ```
/// use rubricator::LoadedLexer;
///
/// assert!(LoadedLexer::from_bytes(b"not a lexer").is_err());
/// ```
pub struct LoadedLexer {
    grammar: data::Grammar,
}

impl std::fmt::Debug for LoadedLexer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("LoadedLexer")
            .field(&self.grammar.name)
            .finish()
    }
}

/// Why [`LoadedLexer::from_bytes`] did not load data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError(&'static str);

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "not a lexer's data: {}", self.0)
    }
}

impl std::error::Error for LoadError {}

impl LoadedLexer {
    /// The lexer of the data.
    ///
    /// # Errors
    ///
    /// If the data is not a lexer's of this version of rubricator, names a
    /// hand-written part or another lexer that is not built in (also the
    /// base lexer that the data of a near-copy is compressed after), or is a
    /// hand-written lexer's (which has no states, only patterns).
    pub fn from_bytes(bytes: &[u8]) -> Result<LoadedLexer, LoadError> {
        let grammar = data::Grammar::decode(bytes).map_err(|e| LoadError(e.0))?;
        if grammar.states.is_empty() {
            return Err(LoadError("a hand-written lexer's"));
        }
        Ok(LoadedLexer { grammar })
    }

    /// Pygments' name of the lexer (`Python`).
    pub fn name(&self) -> &str {
        &self.grammar.name
    }

    /// Pygments' aliases of the lexer (`python`, `py`, ...).
    pub fn aliases(&self) -> impl Iterator<Item = &str> {
        self.grammar.aliases.iter().map(String::as_str)
    }

    /// Splits `code` into tokens, as [`Lexer::highlight`] does.
    pub fn highlight<'a>(&self, code: &'a str) -> Highlighted<'a> {
        self.highlight_with(code, &Options::new())
    }

    /// Splits `code` into tokens with options, as
    /// [`Lexer::highlight_with`] does.
    pub fn highlight_with<'a>(&self, code: &'a str, options: &Options) -> Highlighted<'a> {
        highlight(code, options, true, |text, cx| {
            interp::lex(&self.grammar, text, 0, &[], cx);
        })
    }

    /// Splits `code` into tokens as Pygments' `get_tokens` gives them, as
    /// [`Lexer::tokens`] does.
    pub fn tokens<'a>(&self, code: &'a str) -> Highlighted<'a> {
        self.tokens_with(code, &Options::new())
    }

    /// Splits `code` into tokens as Pygments' `get_tokens` gives them, with
    /// options, as [`Lexer::tokens_with`] does.
    pub fn tokens_with<'a>(&self, code: &'a str, options: &Options) -> Highlighted<'a> {
        highlight(code, options, false, |text, cx| {
            interp::lex(&self.grammar, text, 0, &[], cx);
        })
    }
}

/// Whether Pygments has a lexer of this name or alias (ignoring case), as
/// `pygments.lexers.get_lexer_by_name` finds it; rubricator may not have
/// one yet (see [`Lexer::by_name`]).
pub fn is_pygments_name(name: &str) -> bool {
    let name = name.to_lowercase();
    tables::PYGMENTS_NAMES.binary_search(&name.as_str()).is_ok()
}

impl Default for Out {
    fn default() -> Out {
        Out {
            tokens: Vec::new(),
            start: 0,
            end: usize::MAX,
            join: true,
            continued: Vec::new(),
        }
    }
}

/// Whether `name` matches the pattern as Python's `fnmatch.translate` makes
/// it match (`*`, `?`, `[...]` with ranges and `!`, case-sensitive).
fn fnmatch(pattern: &[char], name: &[char]) -> bool {
    // The classic two pointers: on a mismatch, the last `*` takes one more
    // character. The patterns are Pygments' (short, at most a few `*`).
    let (mut p, mut n) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while n < name.len() {
        let step = match pattern.get(p) {
            Some('*') => {
                star = Some((p + 1, n));
                p += 1;
                continue;
            }
            Some('?') => Some(p + 1),
            Some('[') => class(pattern, p, name, n),
            Some(&c) => (name.get(n) == Some(&c)).then_some(p + 1),
            None => None,
        };
        if let Some(next) = step {
            p = next;
            n += 1;
        } else if let Some((sp, sn)) = star {
            p = sp;
            n = sn + 1;
            star = Some((sp, sn + 1));
        } else {
            return false;
        }
    }
    pattern
        .get(p..)
        .is_some_and(|rest| rest.iter().all(|&c| c == '*'))
}

/// Where the class `[...]` at `p` ends if it matches the character at `n` (a
/// `[` without its `]` matches itself, as in `fnmatch`).
fn class(pattern: &[char], p: usize, name: &[char], n: usize) -> Option<usize> {
    let c = *name.get(n)?;
    let mut i = p + 1;
    let negate = pattern.get(i) == Some(&'!');
    if negate {
        i += 1;
    }
    let start = i;
    let mut found = false;
    loop {
        match pattern.get(i) {
            None => return (c == '[').then_some(p + 1),
            Some(']') if i > start => break,
            Some(&lo) => {
                if pattern.get(i + 1) == Some(&'-')
                    && let Some(&hi) = pattern.get(i + 2)
                    && hi != ']'
                {
                    found |= lo <= c && c <= hi;
                    i += 3;
                } else {
                    found |= lo == c;
                    i += 1;
                }
            }
        }
    }
    (found != negate).then_some(i + 1)
}

/// The tokens a lexer makes, adjacent ones of the same type joined (as
/// docutils' `Lexer.merge` joins them), each where the one before ends.
#[derive(Debug)]
struct Out {
    /// Their types and lengths (a token longer than `u32::MAX` bytes in
    /// several entries of its type, see `split`).
    tokens: Vec<(Token, u32)>,
    /// Where the first starts and the last ends (`usize::MAX` before the
    /// first).
    start: usize,
    end: usize,
    /// Whether adjacent tokens of the same type are joined (as docutils
    /// does with all of them in the end).
    join: bool,
    /// The entries that continue the token of the entry before (one
    /// longer than `u32::MAX` bytes), in order.
    continued: Vec<usize>,
}

impl Out {
    /// No tokens yet, and none will be joined.
    fn unjoined() -> Out {
        Out {
            join: false,
            ..Out::default()
        }
    }

    /// Adds a token. An empty one (Pygments yields the empty match of a
    /// rule as a token) is kept unless it joins the token before, as
    /// docutils keeps it: it stays between the tokens around it.
    #[inline]
    fn push(&mut self, token: Token, start: usize, end: usize) {
        // A token where the last ends, of at most `u32::MAX` bytes (one that
        // ends before it starts wraps around to more).
        if start == self.end
            && let Ok(len) = u32::try_from(end.wrapping_sub(start))
        {
            self.end = end;
            if self.join
                && let Some((last, last_len)) = self.tokens.last_mut()
                && *last == token
                && let Some(sum) = last_len.checked_add(len)
            {
                *last_len = sum;
            } else {
                self.tokens.push((token, len));
            }
            return;
        }
        self.push_other(token, start, end);
    }

    /// [`Out::push`] of the first token, or of one that is not where the
    /// one before ends, or is too long for an entry. (The lexers add each
    /// token where the one before ends; text between them would be plain
    /// text, and text that comes again is left out.)
    #[cold]
    fn push_other(&mut self, token: Token, start: usize, end: usize) {
        if start > end {
            return;
        }
        if self.end == usize::MAX {
            self.start = start;
            self.end = start;
        }
        if start > self.end {
            self.add(Token::Text, start - self.end);
        } else if start < self.end && end <= self.end && start < end {
            return;
        }
        let len = end.saturating_sub(self.end.max(start));
        self.add(token, len);
    }

    /// Adds `len` bytes of a token after the last (joined to it as
    /// [`Out::push`] joins), in as many entries as it takes.
    fn add(&mut self, token: Token, len: usize) {
        self.end += len;
        let mut len = len;
        let mut continues = false;
        if self.join
            && let Some((last, last_len)) = self.tokens.last_mut()
            && *last == token
        {
            let more = len.min((u32::MAX - *last_len) as usize);
            *last_len += more as u32;
            len -= more;
            if len == 0 {
                return;
            }
            continues = true;
        }
        loop {
            let part = len.min(u32::MAX as usize);
            if continues {
                self.continued.push(self.tokens.len());
            }
            self.tokens.push((token, part as u32));
            len -= part;
            if len == 0 {
                return;
            }
            continues = true;
        }
    }

    /// The tokens and their ranges.
    fn ranges(&self) -> impl Iterator<Item = (Token, Range<usize>)> + '_ {
        let mut at = if self.end == usize::MAX {
            0
        } else {
            self.start
        };
        self.tokens.iter().map(move |&(token, len)| {
            let start = at;
            at += len as usize;
            (token, start..at)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Out, Token};

    /// Every name Pygments knows a lexer by is a lexer's (with all of
    /// them built).
    #[cfg(feature = "all")]
    #[test]
    fn every_pygments_name_has_a_lexer() {
        let missing: Vec<&str> = crate::tables::PYGMENTS_NAMES
            .iter()
            .copied()
            .filter(|name| super::Lexer::by_name(name).is_none())
            .collect();
        assert!(missing.is_empty(), "no lexer for {missing:?}");
    }

    fn ranges(out: &Out) -> Vec<(Token, usize, usize)> {
        out.ranges().map(|(t, r)| (t, r.start, r.end)).collect()
    }

    #[test]
    fn tokens_join_and_keep_empty_ones() {
        let mut out = Out::default();
        out.push(Token::Name, 0, 2);
        out.push(Token::Name, 2, 3);
        out.push(Token::Text, 3, 3);
        out.push(Token::Name, 3, 5);
        out.push(Token::Name, 5, 5);
        assert_eq!(
            ranges(&out),
            [
                (Token::Name, 0, 3),
                (Token::Text, 3, 3),
                (Token::Name, 3, 5)
            ]
        );
        let mut raw = Out {
            join: false,
            ..Out::default()
        };
        raw.push(Token::Name, 4, 6);
        raw.push(Token::Name, 6, 7);
        assert_eq!(ranges(&raw), [(Token::Name, 4, 6), (Token::Name, 6, 7)]);
    }

    /// A token longer than `u32::MAX` bytes takes several entries, which
    /// are marked as continued (unjoined tokens of a type stay apart).
    #[test]
    fn long_tokens_continue_in_entries() {
        let max = u32::MAX as usize;
        let mut raw = Out {
            join: false,
            ..Out::default()
        };
        raw.push(Token::Name, 0, max + 5);
        raw.push(Token::Name, max + 5, max + 8);
        assert_eq!(
            raw.tokens,
            [(Token::Name, u32::MAX), (Token::Name, 5), (Token::Name, 3)]
        );
        assert_eq!(raw.continued, [1]);
        let mut out = Out::default();
        out.push(Token::Name, 0, 2);
        out.push(Token::Name, 2, max + 3);
        assert_eq!(out.tokens, [(Token::Name, u32::MAX), (Token::Name, 3)]);
        assert_eq!(out.continued, [1]);
    }

    #[test]
    fn gaps_are_text_and_overlaps_are_cut() {
        let mut out = Out::default();
        out.push(Token::Name, 0, 2);
        out.push(Token::Keyword, 4, 5);
        out.push(Token::Number, 3, 7);
        out.push(Token::Comment, 6, 7);
        out.push(Token::Comment, 5, 4);
        assert_eq!(
            ranges(&out),
            [
                (Token::Name, 0, 2),
                (Token::Text, 2, 4),
                (Token::Keyword, 4, 5),
                (Token::Number, 5, 7),
            ]
        );
    }
}
