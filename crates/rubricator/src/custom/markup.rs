// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' markup lexers (`RstLexer`, `MarkdownLexer`,
//! `TiddlyWiki5Lexer`, `WikitextLexer`) that lex code blocks with the lexer of their
//! language (if rubricator has it built; Pygments may have one where
//! rubricator does not, and then highlights the block where rubricator does
//! not).

use crate::Token;
use crate::engine::{Cx, Spliced, span};

use super::{block_lexer, line_ends};

/// The token of group `i`, as Pygments yields it (even if empty).
fn group(cx: &mut Cx<'_>, base: usize, s: &[usize], i: usize, token: Token) {
    if let Some((start, end)) = span(s, i) {
        cx.push(token, base + start, base + end);
    }
}

/// `RstLexer._handle_sourcecode`: a `code` (`sourcecode`, `code-block`)
/// directive, whose code the lexer of its language lexes (unless the option
/// `handlecodeblocks` is off, as in the other code blocks). Its groups: 1
/// to 7 the directive's line (`..`, space, name, `::`, space, language,
/// line ends), 8 the indentation of the first line of code, 9 its rest, 10
/// its line end, 11 the other lines.
pub(crate) fn rst_sourcecode(cx: &mut Cx<'_>, t: &str, base: usize, s: &[usize]) {
    let tokens = [
        Token::Punctuation,
        Token::Text,
        Token::OperatorWord,
        Token::Punctuation,
        Token::Text,
        Token::Keyword,
        Token::Text,
    ];
    for (i, token) in tokens.into_iter().enumerate() {
        group(cx, base, s, i + 1, token);
    }
    let (Some(language), Some((start, _)), Some((_, end))) = (span(s, 6), span(s, 8), span(s, 11))
    else {
        return;
    };
    let indent = span(s, 8)
        .and_then(|(a, e)| t.get(a..e))
        .map_or(0, |i| i.chars().count());
    let Some(lexer) = block_lexer(cx, "handlecodeblocks", t, language) else {
        cx.push(Token::String, base + start, base + end);
        return;
    };
    // Without the first `indent` characters of each line longer than that,
    // which go back in as plain text where they were (`do_insertions`).
    let mut code = Spliced::default();
    let mut from = start;
    for to in line_ends(t.get(start..end).unwrap_or_default()) {
        let to = start + to;
        let line = t.get(from..to).unwrap_or_default();
        let cut = if line.chars().count() > indent {
            line.char_indices().nth(indent).map_or(0, |(i, _)| i)
        } else {
            0
        };
        if cut > 0 {
            code.insert(Token::Text, from, from + cut);
        }
        code.push(t, from + cut, to);
        from = to;
    }
    // Pygments makes the lexer of a code block with its defaults.
    match cx.with_default_options(|cx| cx.tokens_of(lexer, &code.code, &[])) {
        Some(found) => code.splice(found.ranges(), |token, range| {
            cx.push(token, base + range.start, base + range.end);
        }),
        None => cx.push(Token::Text, base + start, base + end),
    }
}

/// `MarkdownLexer._handle_codeblock`: a fenced code block. Its groups:
/// 1 the fence (`initial`), 2 the language, 3 what follows it (4 space and
/// 5 the rest), 6 the line end, 7 the code, 9 the closing fence.
pub(crate) fn markdown_codeblock(cx: &mut Cx<'_>, t: &str, base: usize, s: &[usize]) {
    group(cx, base, s, 1, Token::StringBacktick);
    group(cx, base, s, 2, Token::StringBacktick);
    if span(s, 3).is_some() {
        group(cx, base, s, 4, Token::Whitespace);
        group(cx, base, s, 5, Token::Text);
    }
    group(cx, base, s, 6, Token::Whitespace);
    if let Some((start, end)) = span(s, 7) {
        match span(s, 2).and_then(|lang| block_lexer(cx, "handlecodeblocks", t, lang)) {
            Some(lexer) => cx.using(lexer, t, base, (start, end), &[]),
            None => cx.push(Token::String, base + start, base + end),
        }
    }
    group(cx, base, s, 9, Token::StringBacktick);
}

/// `TiddlyWiki5Lexer._handle_codeblock`: a code block. Its groups: 1 the
/// backticks, 2 the language, 3 the line end, 4 the code, 5 the closing
/// backticks (which Pygments loses where it has no lexer for the language;
/// they are kept here).
#[cfg(feature = "lexers-markup")]
pub(crate) fn tiddlywiki_codeblock(cx: &mut Cx<'_>, t: &str, base: usize, s: &[usize]) {
    group(cx, base, s, 1, Token::String);
    group(cx, base, s, 2, Token::String);
    group(cx, base, s, 3, Token::Text);
    if let Some((start, end)) = span(s, 4) {
        match span(s, 2).and_then(|lang| block_lexer(cx, "handlecodeblocks", t, lang)) {
            Some(lexer) => cx.using(lexer, t, base, (start, end), &[]),
            None => cx.push(Token::String, base + start, base + end),
        }
    }
    group(cx, base, s, 5, Token::String);
}

/// `TiddlyWiki5Lexer._handle_cssblock`: a style block. Its groups: 1 the
/// tag, 2 the line end, 3 the CSS (a string if the option
/// `handlecodeblocks` is off), 4 the closing tag (which Pygments loses
/// then; it is kept here).
#[cfg(feature = "lexers-markup")]
pub(crate) fn tiddlywiki_cssblock(cx: &mut Cx<'_>, t: &str, base: usize, s: &[usize]) {
    group(cx, base, s, 1, Token::String);
    group(cx, base, s, 2, Token::String);
    if let Some((start, end)) = span(s, 3) {
        if cx.options.switch("handlecodeblocks", true) {
            cx.using(&crate::generated::CSS, t, base, (start, end), &[]);
        } else {
            cx.push(Token::String, base + start, base + end);
        }
    }
    group(cx, base, s, 4, Token::String);
}

/// Where the opening tag of a wikitext tag ends in its content (the `>`
/// that is not the end of a comment, `-->`), if it does. Pygments searches
/// again from the start where there is none, and so forever if the content
/// ends in `--` and one more character; here the tag has no end then.
#[cfg(feature = "lexers-markup")]
fn tag_end(content: &str) -> Option<usize> {
    let mut from = 0;
    loop {
        let i = from + content.get(from..)?.find('>')?;
        if i < 2 || content.get(i - 2..i) != Some("--") {
            return Some(i);
        }
        from = i + 1;
    }
}

/// The language of the last `lang=NAME` in the attributes of a wikitext
/// tag, as `re.findall(r'\blang=("|\'|)(\w+)(\1)', attr)` finds them: after
/// a word boundary, the name in double or single quotes or none.
#[cfg(feature = "lexers-markup")]
fn last_lang(attr: &str) -> Option<&str> {
    use crate::engine::word;
    let is_word = |c: char| word(Some(u32::from(c)), false);
    let mut found = None;
    let mut from = 0;
    while let Some(i) = attr.get(from..).and_then(|rest| rest.find("lang=")) {
        let at = from + i;
        // `\b` before the `l`: no word character before it.
        let before = attr.get(..at).and_then(|b| b.chars().next_back());
        if before.is_some_and(is_word) {
            from = at + 1;
            continue;
        }
        let name_at = at + 5;
        let quote = attr
            .get(name_at..)
            .and_then(|r| r.chars().next())
            .filter(|&c| c == '"' || c == '\'');
        let start = name_at + quote.map_or(0, char::len_utf8);
        let rest = attr.get(start..).unwrap_or_default();
        let end = start + rest.find(|c: char| !is_word(c)).unwrap_or(rest.len());
        let closed = quote.is_none_or(|q| attr.get(end..).is_some_and(|r| r.starts_with(q)));
        if end > start && closed {
            found = attr.get(start..end);
            from = end + quote.map_or(0, char::len_utf8);
        } else {
            from = at + 1;
        }
    }
    found
}

/// `WikitextLexer.handle_syntaxhighlight` and `handle_score` (`score`): the
/// rest of a tag (the match) up to its closing tag. Its attributes are
/// lexed from `root` and `attr`, its content by the lexer of its language
/// (`lang=`), if built, else as text; a score's language is `lilypond` unless
/// another is given, which stays text. Without the end of the opening
/// tag, all of it is attributes.
#[cfg(feature = "lexers-markup")]
pub(crate) fn wikitext_tag(c: &mut super::Call<'_, '_>, score: bool) {
    let (t, base) = (c.t, c.base);
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let content = t.get(start..end).unwrap_or_default();
    let stack: Vec<u16> = ["root", "attr"]
        .iter()
        .filter_map(|s| c.g.state(s))
        .collect();
    let Some(i) = tag_end(content) else {
        c.cx.using_grammar(c.g, t, base, (start, end), &stack);
        return;
    };
    c.cx.using_grammar(c.g, t, base, (start, start + i), &stack);
    c.cx.push(Token::Punctuation, base + start + i, base + start + i + 1);
    let lang = last_lang(content.get(..i).unwrap_or_default());
    let body = (start + i + 1, end);
    let lexer = if score {
        (lang.unwrap_or("lilypond") == "lilypond").then_some(&crate::generated::LILYPOND)
    } else {
        lang.and_then(|lang| crate::generated::by_alias(&lang.to_lowercase()))
    };
    match lexer {
        Some(lexer) => c.cx.using(lexer, t, base, body, &[]),
        None => c.cx.push(Token::Text, base + body.0, base + body.1),
    }
}

#[cfg(all(test, feature = "lexers-markup"))]
mod tests {
    use super::{last_lang, tag_end};

    #[test]
    fn tag_end_skips_comment_ends() {
        assert_eq!(tag_end(" lang=c>x"), Some(7));
        assert_eq!(tag_end(" <!-- c -->>x"), Some(11));
        assert_eq!(tag_end(">"), Some(0));
        // Where Pygments searches forever: no end.
        assert_eq!(tag_end(" a-->"), None);
        assert_eq!(tag_end(" a"), None);
    }

    #[test]
    fn last_lang_as_findall() {
        assert_eq!(last_lang(r#" lang="python""#), Some("python"));
        assert_eq!(last_lang(" lang='c' lang=rust"), Some("rust"));
        assert_eq!(last_lang(r#" lang="c"#), None);
        assert_eq!(last_lang(" xlang=c"), None);
        assert_eq!(last_lang(" lang=lang=c"), Some("lang"));
        assert_eq!(last_lang(" lang=é1 "), Some("é1"));
    }
}

/// The callback of this function's name (after `markup::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        #[cfg(any(feature = "markdown", feature = "restructuredtext"))]
        "markdown_codeblock" => Some(f(|c| markdown_codeblock(c.cx, c.t, c.base, c.s))),
        #[cfg(any(feature = "markdown", feature = "restructuredtext"))]
        "rst_sourcecode" => Some(f(|c| rst_sourcecode(c.cx, c.t, c.base, c.s))),
        #[cfg(feature = "lexers-markup")]
        "tiddlywiki_codeblock" => Some(f(|c| {
            tiddlywiki_codeblock(c.cx, c.t, c.base, c.s);
        })),
        #[cfg(feature = "lexers-markup")]
        "tiddlywiki_cssblock" => Some(f(|c| {
            tiddlywiki_cssblock(c.cx, c.t, c.base, c.s);
        })),
        #[cfg(feature = "lexers-markup")]
        "wikitext_syntaxhighlight" => Some(f(|c| wikitext_tag(c, false))),
        #[cfg(feature = "lexers-markup")]
        "wikitext_score" => Some(f(|c| wikitext_tag(c, true))),
        _ => None,
    }
}
