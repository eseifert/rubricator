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
//! Pygments adds at the end (as docutils' `code_analyzer` gives them).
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
#[allow(dead_code)]
mod custom;
#[allow(dead_code)]
mod data;
#[allow(dead_code)]
mod engine;
// Generated (by `rubricator-gen`), and kept as it is written.
#[rustfmt::skip]
mod generated;
#[allow(dead_code)]
mod interp;
mod tables;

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

tokens! {
    Text, "Text", "text", "";
    Whitespace, "Text.Whitespace", "text.whitespace", "w";
    WhitespaceError, "Text.Whitespace.Error", "text.whitespace.error", "w-Error";
    Escape, "Escape", "escape", "esc";
    Error, "Error", "error", "err";
    Other, "Other", "other", "x";
    OtherCode, "Other.Code", "other.code", "x-Code";
    OtherTraceback, "Other.Traceback", "other.traceback", "x-Traceback";
    Keyword, "Keyword", "keyword", "k";
    KeywordConstant, "Keyword.Constant", "keyword.constant", "kc";
    KeywordDeclaration, "Keyword.Declaration", "keyword.declaration", "kd";
    KeywordNamespace, "Keyword.Namespace", "keyword.namespace", "kn";
    KeywordPseudo, "Keyword.Pseudo", "keyword.pseudo", "kp";
    KeywordReserved, "Keyword.Reserved", "keyword.reserved", "kr";
    KeywordType, "Keyword.Type", "keyword.type", "kt";
    Name, "Name", "name", "n";
    NameAttribute, "Name.Attribute", "name.attribute", "na";
    NameBuiltin, "Name.Builtin", "name.builtin", "nb";
    NameBuiltinPseudo, "Name.Builtin.Pseudo", "name.builtin.pseudo", "bp";
    NameClass, "Name.Class", "name.class", "nc";
    NameConstant, "Name.Constant", "name.constant", "no";
    NameDecorator, "Name.Decorator", "name.decorator", "nd";
    NameEntity, "Name.Entity", "name.entity", "ni";
    NameException, "Name.Exception", "name.exception", "ne";
    NameFunction, "Name.Function", "name.function", "nf";
    NameFunctionMagic, "Name.Function.Magic", "name.function.magic", "fm";
    NameProperty, "Name.Property", "name.property", "py";
    NameLabel, "Name.Label", "name.label", "nl";
    NameNamespace, "Name.Namespace", "name.namespace", "nn";
    NameOther, "Name.Other", "name.other", "nx";
    NameOperator, "Name.Operator", "name.operator", "n-Operator";
    NameTag, "Name.Tag", "name.tag", "nt";
    NameVariable, "Name.Variable", "name.variable", "nv";
    NameVariableClass, "Name.Variable.Class", "name.variable.class", "vc";
    NameVariableGlobal, "Name.Variable.Global", "name.variable.global", "vg";
    NameVariableInstance, "Name.Variable.Instance", "name.variable.instance", "vi";
    NameVariableMagic, "Name.Variable.Magic", "name.variable.magic", "vm";
    Literal, "Literal", "literal", "l";
    Date, "Literal.Date", "literal.date", "ld";
    ScalarPlain, "Literal.Scalar.Plain", "literal.scalar.plain", "l-Scalar-Plain";
    String, "Literal.String", "literal.string", "s";
    StringAffix, "Literal.String.Affix", "literal.string.affix", "sa";
    StringBacktick, "Literal.String.Backtick", "literal.string.backtick", "sb";
    StringChar, "Literal.String.Char", "literal.string.char", "sc";
    StringDelimiter, "Literal.String.Delimiter", "literal.string.delimiter", "dl";
    StringDoc, "Literal.String.Doc", "literal.string.doc", "sd";
    StringDouble, "Literal.String.Double", "literal.string.double", "s2";
    StringEscape, "Literal.String.Escape", "literal.string.escape", "se";
    StringHeredoc, "Literal.String.Heredoc", "literal.string.heredoc", "sh";
    StringMultiline, "Literal.String.Multiline", "literal.string.multiline", "s-Multiline";
    StringInterpol, "Literal.String.Interpol", "literal.string.interpol", "si";
    StringOther, "Literal.String.Other", "literal.string.other", "sx";
    StringRegex, "Literal.String.Regex", "literal.string.regex", "sr";
    StringSingle, "Literal.String.Single", "literal.string.single", "s1";
    StringSymbol, "Literal.String.Symbol", "literal.string.symbol", "ss";
    Number, "Literal.Number", "literal.number", "m";
    NumberAttribute, "Literal.Number.Attribute", "literal.number.attribute", "m-Attribute";
    NumberBin, "Literal.Number.Bin", "literal.number.bin", "mb";
    NumberFloat, "Literal.Number.Float", "literal.number.float", "mf";
    NumberHex, "Literal.Number.Hex", "literal.number.hex", "mh";
    NumberInteger, "Literal.Number.Integer", "literal.number.integer", "mi";
    NumberIntegerLong, "Literal.Number.Integer.Long", "literal.number.integer.long", "il";
    NumberOct, "Literal.Number.Oct", "literal.number.oct", "mo";
    Operator, "Operator", "operator", "o";
    OperatorWord, "Operator.Word", "operator.word", "ow";
    Punctuation, "Punctuation", "punctuation", "p";
    PunctuationMarker, "Punctuation.Marker", "punctuation.marker", "pm";
    PunctuationIndicator, "Punctuation.Indicator", "punctuation.indicator", "p-Indicator";
    Comment, "Comment", "comment", "c";
    CommentHashbang, "Comment.Hashbang", "comment.hashbang", "ch";
    CommentMultiline, "Comment.Multiline", "comment.multiline", "cm";
    CommentPreproc, "Comment.Preproc", "comment.preproc", "cp";
    CommentPreprocFile, "Comment.PreprocFile", "comment.preprocfile", "cpf";
    CommentSingle, "Comment.Single", "comment.single", "c1";
    CommentSpecial, "Comment.Special", "comment.special", "cs";
    Generic, "Generic", "generic", "g";
    GenericDeleted, "Generic.Deleted", "generic.deleted", "gd";
    GenericEmph, "Generic.Emph", "generic.emph", "ge";
    GenericError, "Generic.Error", "generic.error", "gr";
    GenericHeading, "Generic.Heading", "generic.heading", "gh";
    GenericInserted, "Generic.Inserted", "generic.inserted", "gi";
    GenericOutput, "Generic.Output", "generic.output", "go";
    GenericPrompt, "Generic.Prompt", "generic.prompt", "gp";
    GenericPromptVirtualEnv, "Generic.Prompt.VirtualEnv", "generic.prompt.virtualenv", "gp-VirtualEnv";
    GenericStrong, "Generic.Strong", "generic.strong", "gs";
    GenericSubheading, "Generic.Subheading", "generic.subheading", "gu";
    GenericEmphStrong, "Generic.EmphStrong", "generic.emphstrong", "ges";
    GenericTraceback, "Generic.Traceback", "generic.traceback", "gt";
}

impl Token {
    /// The classes of docutils' `long` token names: the parts of the type's
    /// name in lowercase (`literal`, `string`, `double`), without `text`.
    pub fn long_classes(self) -> impl Iterator<Item = &'static str> {
        self.long().split('.').filter(|part| *part != "text")
    }
}

/// Code split into tokens (see [`Lexer::highlight`]).
#[derive(Debug, Clone)]
pub struct Highlighted<'a> {
    text: Cow<'a, str>,
    tokens: Vec<(Token, Range<usize>)>,
}

impl Highlighted<'_> {
    /// The tokens and their text, in order.
    pub fn iter(&self) -> impl Iterator<Item = (Token, &str)> {
        self.tokens
            .iter()
            .map(|(token, range)| (*token, self.text.get(range.clone()).unwrap_or_default()))
    }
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
        highlight(code, |text, cx| self.0.lex(text, 0, &[0], cx))
    }
}

/// The tokens `lex` makes of `code`, prepared and joined as
/// [`Lexer::highlight`] says.
fn highlight(code: &str, lex: impl FnOnce(&str, &mut engine::Cx<'_>)) -> Highlighted<'_> {
    let text = prepare(code);
    // About one token per four bytes of code.
    let mut out = Out {
        tokens: Vec::with_capacity(text.len() / 4 + 16),
        join: true,
    };
    lex(&text, &mut engine::Cx::new(&mut out, text.len()));
    let mut tokens = out.tokens;
    // docutils removes the line end Pygments adds (`removesuffix`), and the
    // last token if that leaves it empty.
    if let Some((_, range)) = tokens.last_mut() {
        if text.get(range.clone()).is_some_and(|t| t.ends_with('\n')) {
            range.end -= 1;
        }
        if range.start == range.end {
            tokens.pop();
        }
    }
    Highlighted { text, tokens }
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
    /// hand-written part or another lexer that is not built in, or is a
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
        highlight(code, |text, cx| {
            interp::lex(&self.grammar, text, 0, &[0], cx);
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
            join: true,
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

/// Pygments' `_preprocess_lexer_input` with its default options
/// (`stripnl` and `ensurenl`).
fn prepare(code: &str) -> Cow<'_, str> {
    let code = code.strip_prefix('\u{feff}').unwrap_or(code);
    let mut text = if code.contains('\r') {
        Cow::Owned(code.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(code)
    };
    let trimmed = text.trim_matches('\n');
    // Borrowed if it starts with no line end and ends with exactly one.
    let prepared = !text.starts_with('\n') && text.len() == trimmed.len() + 1;
    if !prepared {
        let mut owned = String::with_capacity(trimmed.len() + 1);
        owned.push_str(trimmed);
        owned.push('\n');
        text = Cow::Owned(owned);
    }
    text
}

/// The tokens a lexer makes, adjacent ones of the same type joined (as
/// docutils' `Lexer.merge` joins them).
#[derive(Debug)]
struct Out {
    tokens: Vec<(Token, Range<usize>)>,
    /// Whether adjacent tokens of the same type are joined (as docutils
    /// does with all of them in the end).
    join: bool,
}

impl Out {
    /// Adds a token. An empty one (Pygments yields the empty match of a
    /// rule as a token) is kept unless it joins the token before, as
    /// docutils keeps it: it stays between the tokens around it.
    fn push(&mut self, token: Token, start: usize, end: usize) {
        if start > end {
            return;
        }
        if let Some((last, range)) = self.tokens.last_mut()
            && self.join
            && *last == token
            && range.end == start
        {
            range.end = end;
            return;
        }
        self.tokens.push((token, start..end));
    }
}
