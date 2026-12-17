// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! What Pygments' lexers do in Python beyond their rules, by hand, as the
//! override files (`grammars/NAME.override.toml`) name them: filters, which
//! the lexers call for each token of their rules (as the lexers' own
//! `get_tokens_unprocessed` change them) with the lists of words the
//! snapshots hold, callbacks, which get the groups of a rule's match, and
//! whole lexers in place of those Pygments writes in Python. The data of the
//! lexers names filters, callbacks and contexts, which [`filter`],
//! [`callback`] and [`context`] find.

use std::ops::Range;

use crate::data::{Arg, Data, Grammar};
use crate::engine::{Cx, Info, Spliced};
use crate::options::Options;
use crate::{Out, Token};

#[cfg(feature = "lexers-arturo")]
pub(crate) mod arturo;
#[cfg(feature = "lexers-asm")]
pub(crate) mod asm;
#[cfg(feature = "bibtex")]
pub(crate) mod bibtex;
#[cfg(feature = "lexers-csound")]
pub(crate) mod csound;
#[cfg(feature = "lexers-email")]
pub(crate) mod email;
#[cfg(feature = "lexers-fortran")]
pub(crate) mod fortran;
#[cfg(feature = "lexers-haxe")]
pub(crate) mod haxe;
#[cfg(feature = "lexers-html")]
pub(crate) mod html;
#[cfg(feature = "http")]
pub(crate) mod http;
#[cfg(any(
    feature = "lexers-css",
    feature = "lexers-html",
    feature = "lexers-webmisc"
))]
pub(crate) mod indent;
#[cfg(feature = "lexers-int_fiction")]
pub(crate) mod int_fiction;
#[cfg(feature = "json")]
pub(crate) mod json;
#[cfg(feature = "lexers-jvm")]
pub(crate) mod jvm;
#[cfg(feature = "lexers-lisp")]
pub(crate) mod lisp;
#[cfg(feature = "lexers-haskell")]
pub(crate) mod literate;
#[cfg(any(feature = "lua", feature = "lexers-scripting"))]
pub(crate) mod lua;
#[cfg(feature = "make")]
pub(crate) mod make;
#[cfg(feature = "lexers-maple")]
pub(crate) mod maple;
#[cfg(any(feature = "markdown", feature = "restructuredtext"))]
pub(crate) mod markup;
#[cfg(feature = "lexers-mime")]
pub(crate) mod mime;
#[cfg(feature = "lexers-ml")]
pub(crate) mod ml;
#[cfg(feature = "lexers-modula2")]
pub(crate) mod modula2;
#[cfg(feature = "lexers-textfmts")]
pub(crate) mod notmuch;
#[cfg(feature = "lexers-pascal")]
pub(crate) mod pascal;
#[cfg(feature = "lexers-perl")]
pub(crate) mod perl;
#[cfg(feature = "lexers-rebol")]
pub(crate) mod rebol;
#[cfg(feature = "lexers-robotframework")]
pub(crate) mod robotframework;
#[cfg(any(feature = "ruby", feature = "lexers-crystal", feature = "terraform"))]
pub(crate) mod ruby;
#[cfg(any(
    feature = "console",
    feature = "pycon",
    feature = "lexers-algebra",
    feature = "lexers-dylan",
    feature = "lexers-erlang",
    feature = "lexers-javascript",
    feature = "lexers-julia",
    feature = "lexers-matlab",
    feature = "lexers-php",
    feature = "lexers-r",
    feature = "lexers-ruby",
    feature = "lexers-shell",
    feature = "lexers-sql"
))]
pub(crate) mod sessions;
#[cfg(feature = "lexers-slash")]
pub(crate) mod slash;
#[cfg(feature = "lexers-dsls")]
pub(crate) mod snowball;
#[cfg(feature = "lexers-sql")]
pub(crate) mod sql;
#[cfg(feature = "lexers-templates")]
pub(crate) mod templates;
#[cfg(feature = "lexers-textedit")]
pub(crate) mod textedit;
#[cfg(feature = "lexers-tnt")]
pub(crate) mod tnt;
#[cfg(feature = "lexers-urbi")]
pub(crate) mod urbi;
#[cfg(feature = "lexers-webmisc")]
pub(crate) mod xquery;
#[cfg(feature = "yaml")]
pub(crate) mod yaml;

/// What a lexer's own `get_tokens_unprocessed` does to the tokens of its
/// rules (and of the lexers they use), by hand.
#[derive(Clone, Copy)]
pub(crate) enum Filter {
    /// Changes each token of these types (all if none) as it comes, maybe
    /// with some state, which starts as the options of the lex make it.
    Each(Each, &'static [Token], Start),
    /// Gets all the tokens at once (for filters that look ahead or match
    /// the lexer's patterns).
    All(All),
}

/// A filter of single tokens: with the lexer's lists of words and the
/// state it keeps from token to token, the new type of a token (its type
/// and text given), or None if it splits it into parts (their types and
/// lengths in `parts`, in order).
pub(crate) type Each =
    fn(&[Words], &mut u32, Token, &str, &mut Vec<(Token, usize)>) -> Option<Token>;

/// The state a filter of single tokens starts with, from the options of the
/// lex (as a lexer's constructor sets its attributes from its options).
pub(crate) type Start = fn(&crate::Options) -> u32;

/// The start of filters whose state does not depend on the options.
fn zero(_: &crate::Options) -> u32 {
    0
}

/// A filter of all the tokens of a lexer at once (their ranges in
/// [`Cx::source`]), with the lexer's lists of words and patterns: it adds
/// the tokens it makes of them.
pub(crate) type All = fn(&mut Cx<'_>, &Grammar, Vec<(Token, Range<usize>)>);

/// A callback of a rule (or of a group of its match).
pub(crate) type Callback = fn(&mut Call<'_, '_>);

/// What a callback gets: the match (`s[0]..s[1]`, group i in
/// `s[2 * i]..s[2 * i + 1]`) in `t` (at `base` in the code); in an
/// `ExtendedRegexLexer`, also the position (which it moves to where the
/// lexer goes on), the stack of states and the context; and the values its
/// closure has in Python.
pub(crate) struct Call<'a, 'o> {
    pub(crate) g: &'a Grammar,
    pub(crate) cx: &'a mut Cx<'o>,
    pub(crate) t: &'a str,
    pub(crate) base: usize,
    pub(crate) s: &'a [usize],
    pub(crate) pos: &'a mut usize,
    pub(crate) stack: &'a mut Vec<u16>,
    pub(crate) ctx: &'a mut Context,
    pub(crate) args: &'a [Arg],
}

impl Call<'_, '_> {
    /// Argument `i`, if it is a token type (plain text if not).
    fn token(&self, i: usize) -> Token {
        match self.args.get(i) {
            Some(Arg::Token(t)) => *t,
            _ => Token::Text,
        }
    }

    /// Argument `i`, if it is a state (None if not).
    #[cfg(any(
        feature = "lexers-css",
        feature = "lexers-html",
        feature = "lexers-webmisc"
    ))]
    fn state(&self, i: usize) -> Option<u16> {
        match self.args.get(i) {
            Some(Arg::State(s)) => Some(*s),
            _ => None,
        }
    }

    /// Argument `i`, if it is a truth value (false if not).
    fn flag(&self, i: usize) -> bool {
        matches!(self.args.get(i), Some(Arg::Bool(true)))
    }
}

/// The context that the callbacks of an `ExtendedRegexLexer` share.
pub(crate) enum Context {
    None,
    #[cfg(feature = "yaml")]
    Yaml(yaml::Context),
    #[cfg(any(feature = "ruby", feature = "lexers-crystal"))]
    Ruby(ruby::Context),
    #[cfg(feature = "lexers-perl")]
    Perl(perl::Context),
    #[cfg(feature = "bibtex")]
    Bibtex(bibtex::Context),
    #[cfg(feature = "lexers-haxe")]
    Haxe(haxe::Context),
    #[cfg(feature = "lexers-maple")]
    Maple(maple::Context),
    #[cfg(feature = "lexers-mime")]
    Mime(mime::Context),
    #[cfg(feature = "lexers-webmisc")]
    XQuery(xquery::Context),
    #[cfg(feature = "lexers-dsls")]
    Snowball(snowball::Context),
    #[cfg(feature = "http")]
    Http(http::Context),
    #[cfg(any(
        feature = "lexers-css",
        feature = "lexers-html",
        feature = "lexers-webmisc"
    ))]
    Indent(indent::Context),
}

/// The filter of this name.
pub(crate) fn filter(name: &str) -> Option<Filter> {
    match name {
        #[cfg(any(feature = "lua", feature = "lexers-scripting"))]
        "lua::functions" => Some(Filter::Each(lua::functions, &[Token::NameBuiltin], zero)),
        #[cfg(feature = "lexers-html")]
        "html::xslt" => Some(Filter::Each(html::xslt, &[Token::NameTag], zero)),
        #[cfg(feature = "lexers-int_fiction")]
        "int_fiction::inform6" => Some(Filter::All(int_fiction::inform6)),
        #[cfg(feature = "lexers-int_fiction")]
        "int_fiction::tads3" => Some(Filter::All(int_fiction::tads3)),
        #[cfg(feature = "lexers-jvm")]
        "jvm::aspectj" => Some(Filter::Each(jvm::aspectj, &[Token::NameLabel], zero)),
        #[cfg(feature = "lexers-lisp")]
        "lisp::shen" => Some(Filter::All(lisp::shen)),
        #[cfg(feature = "lexers-modula2")]
        "modula2::modula2" => Some(Filter::Each(modula2::modula2, &[], modula2::start)),
        #[cfg(feature = "lexers-scripting")]
        "lua::luau" => Some(Filter::Each(
            lua::luau,
            &[Token::Name, Token::NameOther],
            zero,
        )),
        #[cfg(feature = "lexers-textedit")]
        "textedit::vim" => Some(Filter::Each(textedit::vim, &[Token::NameOther], zero)),
        _ => None,
    }
}

/// A new context of this name, for a lex with these options.
pub(crate) fn context(name: &str) -> Option<fn(&Options) -> Context> {
    match name {
        #[cfg(feature = "yaml")]
        "yaml::Context" => Some(|_| Context::Yaml(yaml::Context::default())),
        #[cfg(any(feature = "ruby", feature = "lexers-crystal"))]
        "ruby::Context" => Some(|_| Context::Ruby(ruby::Context::default())),
        #[cfg(feature = "lexers-perl")]
        "perl::Context" => Some(|_| Context::Perl(perl::Context::default())),
        #[cfg(feature = "bibtex")]
        "bibtex::Context" => Some(|_| Context::Bibtex(bibtex::Context::default())),
        #[cfg(feature = "lexers-haxe")]
        "haxe::Context" => Some(|_| Context::Haxe(haxe::Context::default())),
        #[cfg(feature = "lexers-maple")]
        "maple::Context" => Some(|_| Context::Maple(maple::Context::default())),
        #[cfg(feature = "lexers-mime")]
        "mime::Context" => Some(|options| Context::Mime(mime::Context::new(options))),
        #[cfg(feature = "lexers-webmisc")]
        "xquery::Context" => Some(|_| Context::XQuery(xquery::Context::default())),
        #[cfg(feature = "lexers-dsls")]
        "snowball::Context" => Some(|_| Context::Snowball(snowball::Context::default())),
        #[cfg(feature = "http")]
        "http::Context" => Some(|_| Context::Http(http::Context::default())),
        #[cfg(any(
            feature = "lexers-css",
            feature = "lexers-html",
            feature = "lexers-webmisc"
        ))]
        "indent::Context" => Some(|_| Context::Indent(indent::Context::default())),
        _ => None,
    }
}

/// The callback of this name.
pub(crate) fn callback(name: &str) -> Option<Callback> {
    // Each module finds its callbacks (`module::function`); `function` is
    // unused in builds without modules with callbacks.
    #[allow(unused_variables)]
    let (module, function) = name.split_once("::")?;
    match module {
        #[cfg(feature = "lexers-arturo")]
        "arturo" => arturo::callback(function),
        #[cfg(feature = "lexers-asm")]
        "asm" => asm::callback(function),
        #[cfg(feature = "bibtex")]
        "bibtex" => bibtex::callback(function),
        #[cfg(feature = "lexers-csound")]
        "csound" => csound::callback(function),
        #[cfg(feature = "lexers-email")]
        "email" => email::callback(function),
        #[cfg(feature = "lexers-fortran")]
        "fortran" => fortran::callback(function),
        #[cfg(feature = "lexers-haxe")]
        "haxe" => haxe::callback(function),
        #[cfg(any(
            feature = "lexers-css",
            feature = "lexers-html",
            feature = "lexers-webmisc"
        ))]
        "indent" => indent::callback(function),
        #[cfg(feature = "lexers-lisp")]
        "lisp" => lisp::callback(function),
        #[cfg(feature = "lexers-maple")]
        "maple" => maple::callback(function),
        #[cfg(any(feature = "markdown", feature = "restructuredtext"))]
        "markup" => markup::callback(function),
        #[cfg(feature = "http")]
        "http" => http::callback(function),
        #[cfg(feature = "lexers-mime")]
        "mime" => mime::callback(function),
        #[cfg(feature = "lexers-ml")]
        "ml" => ml::callback(function),
        #[cfg(feature = "lexers-textfmts")]
        "notmuch" => notmuch::callback(function),
        #[cfg(feature = "lexers-perl")]
        "perl" => perl::callback(function),
        #[cfg(feature = "lexers-rebol")]
        "rebol" => rebol::callback(function),
        #[cfg(any(feature = "ruby", feature = "lexers-crystal", feature = "terraform"))]
        "ruby" => ruby::callback(function),
        #[cfg(feature = "lexers-slash")]
        "slash" => slash::callback(function),
        #[cfg(feature = "lexers-dsls")]
        "snowball" => snowball::callback(function),
        #[cfg(feature = "lexers-sql")]
        "sql" => sql::callback(function),
        #[cfg(feature = "lexers-urbi")]
        "urbi" => urbi::callback(function),
        #[cfg(feature = "lexers-webmisc")]
        "xquery" => xquery::callback(function),
        #[cfg(feature = "yaml")]
        "yaml" => yaml::callback(function),
        _ => None,
    }
}

/// Pattern `name` of a lexer's data at `pos` (as `re.match` matches it):
/// the end of its match, its groups in `out` (group i in `out[2 * i]` and
/// `out[2 * i + 1]`).
fn pattern(
    data: &Data,
    name: &str,
    b: &[u8],
    pos: usize,
    cx: &mut Cx<'_>,
    out: &mut [usize],
) -> Option<usize> {
    let g = data.grammar()?;
    crate::interp::pattern(g, g.pattern(name)?, b, pos, cx, out)
}

/// Whether pattern `name` of the grammar matches at the start of `text`
/// (as `re.match` does).
#[cfg(feature = "lexers-int_fiction")]
fn matches(cx: &mut Cx<'_>, g: &Grammar, name: &str, text: &str) -> bool {
    g.pattern(name)
        .is_some_and(|p| crate::interp::pattern(g, p, text.as_bytes(), 0, cx, &mut []).is_some())
}

/// The lexer of the language of a code block, named in `t`
/// (`get_lexer_by_name(name.strip())`), if it is built and the lexer's own
/// option `switch` (on by default) is not off: a code block without one
/// is a string.
#[cfg(any(
    feature = "markdown",
    feature = "restructuredtext",
    feature = "lexers-arturo"
))]
fn block_lexer(
    cx: &Cx<'_>,
    switch: &str,
    t: &str,
    (start, end): (usize, usize),
) -> Option<&'static Info> {
    if !cx.options.switch(switch, true) {
        return None;
    }
    let name = t.get(start..end)?.trim_matches(is_space);
    crate::generated::by_alias(&name.to_lowercase())
}

/// Python's `str.isspace()`.
pub(crate) fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

/// The lines of `t[start..end]` as Pygments' `line_re` (`.*?\n`) finds
/// them: their starts and ends (after the `\n`) in `t`. The text after the
/// last line end (which Pygments leaves out: only without the option
/// `ensurenl` is there any) is a line too.
fn lines(t: &str, start: usize, end: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut at = start;
    std::iter::from_fn(move || {
        let rest = t.get(at..end).filter(|rest| !rest.is_empty())?;
        let next = rest.find('\n').map_or(end, |i| at + i + 1);
        let line = (at, next);
        at = next;
        Some(line)
    })
}

/// Whether `c` ends a line for Python's `str.splitlines`.
#[cfg(feature = "lexers-robotframework")]
fn is_line_end(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r'
            | '\x0b'
            | '\x0c'
            | '\x1c'
            | '\x1d'
            | '\x1e'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

/// The ends of the lines of `text` as Python's `str.splitlines(True)` splits
/// it (after `\n`, `\r`, `\r\n`, `\v`, `\f`, `\x1c` to `\x1e`, `\x85`,
/// `\u2028` and `\u2029`).
fn line_ends(text: &str) -> Vec<usize> {
    let b = text.as_bytes();
    let mut ends = Vec::new();
    let mut at = 0;
    // The bytes that may start a line end: the ASCII ones, and the first
    // bytes of `\x85` (C2 85) and of `\u2028` and `\u2029` (E2 80 A8, A9).
    let starts = |c: &u8| matches!(c, b'\n' | b'\r' | 0x0b | 0x0c | 0x1c..=0x1e | 0xc2 | 0xe2);
    while let Some(i) = b.get(at..).and_then(|rest| rest.iter().position(starts)) {
        let p = at + i;
        let next = |k: usize| b.get(p + k).copied();
        let len = match next(0) {
            Some(b'\r') if next(1) == Some(b'\n') => 2,
            Some(0xc2) if next(1) == Some(0x85) => 2,
            Some(0xe2) if next(1) == Some(0x80) && matches!(next(2), Some(0xa8 | 0xa9)) => 3,
            Some(0xc2 | 0xe2) => {
                // Another character.
                at = p + 1;
                continue;
            }
            _ => 1,
        };
        at = p + len;
        ends.push(at);
    }
    if ends.last().copied().unwrap_or(0) < text.len() {
        ends.push(text.len());
    }
    ends
}

/// Lexes the spliced code with `lex` from the stack (its start if empty)
/// and adds its tokens and insertions (as `do_insertions` puts them
/// together); if that nests too deep, the code is plain text.
fn splice_into(cx: &mut Cx<'_>, base: usize, code: &Spliced, lex: &'static Info, stack: &[u16]) {
    let found = cx.tokens_of(lex, &code.code, stack);
    let whole = [(Token::Text, 0..code.code.len())];
    let add = |token, range: Range<usize>| cx.push(token, base + range.start, base + range.end);
    match &found {
        Some(found) => code.splice(found.ranges(), add),
        None => code.splice(whole, add),
    }
}

/// The tokens of the spliced code (by `lex`) and its insertions, in the
/// text, not joined.
fn splice(cx: &mut Cx<'_>, code: &Spliced, lex: &'static Info) -> Out {
    let found = cx.tokens_of(lex, &code.code, &[]);
    let mut out = Out {
        join: false,
        ..Out::default()
    };
    let add = |token, range: Range<usize>| out.push(token, range.start, range.end);
    match &found {
        Some(found) => code.splice(found.ranges(), add),
        None => code.splice([(Token::Text, 0..code.code.len())], add),
    }
    out
}

/// `DelegatingLexer.get_tokens_unprocessed` on the tokens (in `t`) of the
/// language lexer: those of type `needle` go together to `root`, the
/// others in between, as they are.
fn delegated(cx: &mut Cx<'_>, t: &str, tokens: &Out, needle: Token, root: &'static Info) -> Out {
    let mut code = Spliced::default();
    for (token, range) in tokens.ranges() {
        if token == needle {
            code.push(t, range.start, range.end);
        } else {
            code.insert(token, range.start, range.end);
        }
    }
    splice(cx, &code, root)
}

/// Pygments' `DelegatingLexer`: lexes `t` (at `base` in the code) with
/// `language`, and what it makes `needle` of with `root`.
pub(crate) fn delegate(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    root: &'static Info,
    (language, stack): (&'static Info, &[&str]),
    needle: Token,
) {
    let stack = language.states(stack);
    let Some(tokens) = cx.tokens_of(language, t, &stack) else {
        cx.push(Token::Text, base, base + t.len());
        return;
    };
    let spliced = delegated(cx, t, &tokens, needle, root);
    drop(tokens);
    for (token, range) in spliced.ranges() {
        cx.push(token, base + range.start, base + range.end);
    }
}

/// A list of words of a lexer's Python code, with a hash table of them.
#[derive(Clone)]
pub(crate) struct Words {
    list: Vec<String>,
    /// A power of two of slots, each 0 or 1 + the index of a word in `list`
    /// (in the slot of its hash or, probing, in one of the next ones).
    slots: Vec<u16>,
}

/// The hash of a word: of its length and its first and last eight bytes.
fn hash(text: &[u8]) -> u64 {
    let n = text.len();
    let (head, tail) = if let (Some(head), Some(tail)) = (text.first_chunk(), text.last_chunk()) {
        (u64::from_le_bytes(*head), u64::from_le_bytes(*tail))
    } else {
        // Shorter than eight bytes: both are all of it.
        let all = (0..)
            .zip(text)
            .fold(0, |all, (i, &c)| all | u64::from(c) << (8 * i));
        (all, all)
    };
    (head ^ tail.rotate_left(31) ^ n as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32
}

impl Words {
    /// The words (at most the first `u16::MAX - 1`) and their table.
    pub(crate) fn new(mut list: Vec<String>) -> Words {
        list.truncate(usize::from(u16::MAX - 1));
        let n = (2 * list.len()).next_power_of_two().max(2);
        let mut slots = vec![0u16; n];
        for (w, word) in list.iter().enumerate() {
            let mut i = hash(word.as_bytes()) as usize & (n - 1);
            while slots.get(i).is_some_and(|&s| s != 0) {
                i = (i + 1) & (n - 1);
            }
            if let Some(slot) = slots.get_mut(i) {
                *slot = w as u16 + 1;
            }
        }
        Words { list, slots }
    }

    /// The words, in the order of the data.
    pub(crate) fn list(&self) -> &[String] {
        &self.list
    }

    /// The length of the longest word.
    #[cfg(feature = "lexers-scripting")]
    pub(crate) fn longest(&self) -> usize {
        self.list.iter().map(String::len).max().unwrap_or(0)
    }

    /// Whether the text is one of the words.
    pub(crate) fn contains(&self, text: &[u8]) -> bool {
        self.position(text).is_some()
    }

    /// Where the text is in the list, if it is one of the words.
    pub(crate) fn position(&self, text: &[u8]) -> Option<usize> {
        let mask = self.slots.len().wrapping_sub(1);
        let mut i = hash(text) as usize & mask;
        // At most as many probes as slots.
        for _ in 0..self.slots.len() {
            match self.slots.get(i) {
                Some(&slot) if slot != 0 => {
                    if self
                        .list
                        .get(usize::from(slot) - 1)
                        .is_some_and(|w| w.as_bytes() == text)
                    {
                        return Some(usize::from(slot) - 1);
                    }
                }
                _ => return None,
            }
            i = (i + 1) & mask;
        }
        None
    }
}

/// Whether the text is one of `words`.
#[cfg(any(
    feature = "lua",
    feature = "lexers-html",
    feature = "lexers-jvm",
    feature = "lexers-lisp",
    feature = "lexers-modula2",
    feature = "lexers-scripting"
))]
fn is_word(words: Option<&Words>, text: &str) -> bool {
    words.is_some_and(|w| w.contains(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::Words;

    #[test]
    fn line_ends_as_splitlines() {
        // Python's `splitlines(True)`, by byte offsets; `é`, `\u2027` and a
        // no-break space share first bytes with line ends but are none.
        let text = "a\u{85}b\u{2028}c\r\nd\re\x0bf\x0cg\x1ch\u{2029}i\u{e9}\u{2027}j\u{a0}k\nl";
        assert_eq!(
            super::line_ends(text),
            [3, 7, 10, 12, 14, 16, 18, 22, 33, 34]
        );
        assert_eq!(super::line_ends(""), Vec::<usize>::new());
    }

    const LIST: &[&str] = &["DIR", "FILE", "int8_t", "int16_t", "size_t", "u8", "u16"];

    fn words(list: &[&str]) -> Words {
        Words::new(list.iter().map(|w| (*w).to_owned()).collect())
    }

    #[test]
    fn words_are_found_and_others_not() {
        let words = words(LIST);
        for word in LIST {
            assert!(words.contains(word.as_bytes()), "{word}");
        }
        for other in ["", "D", "DIRS", "file", "int32_t", "size", "u", "u32", "ü"] {
            assert!(!words.contains(other.as_bytes()), "{other}");
        }
        assert!(!self::words(&[]).contains(b"DIR"));
    }

    #[test]
    fn a_full_table_ends_probing() {
        let full = words(&["a", "b", "c", "d", "e"]);
        assert!(full.contains(b"c"));
        assert!(!full.contains(b"f"));
    }
}
