// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `RstLexer` and `MarkdownLexer` that lex code
//! blocks with the lexer of their language (if rubricator has it; Pygments
//! may have one where rubricator does not, and then highlights the block
//! where rubricator does not).

use crate::Token;
use crate::engine::{Cx, Info, Spliced, span};
use crate::generated;

use super::{is_space, line_ends};

/// The lexer of a name (Python's `get_lexer_by_name(name.strip())`).
fn lexer_of(t: &str, (start, end): (usize, usize)) -> Option<&'static Info> {
    let name = t.get(start..end)?.trim_matches(is_space);
    generated::by_alias(&name.to_lowercase())
}

/// The token of group `i`, as Pygments yields it (even if empty).
fn group(cx: &mut Cx<'_>, base: usize, s: &[usize], i: usize, token: Token) {
    if let Some((start, end)) = span(s, i) {
        cx.out.push(token, base + start, base + end);
    }
}

/// `RstLexer._handle_sourcecode`: a `code` (`sourcecode`, `code-block`)
/// directive. Its groups: 1 to 7 the directive's line (`..`, space, name,
/// `::`, space, language, line ends), 8 the indentation of the first line
/// of code, 9 its rest, 10 its line end, 11 the other lines.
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
    let Some(lexer) = lexer_of(t, language) else {
        cx.out.push(Token::String, base + start, base + end);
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
    match cx.tokens_of(lexer.lex, &code.code) {
        Some(found) => {
            for (token, range) in code.splice(found) {
                cx.out.push(token, base + range.start, base + range.end);
            }
        }
        None => cx.out.push(Token::Text, base + start, base + end),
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
        match span(s, 2).and_then(|lang| lexer_of(t, lang)) {
            Some(lexer) => cx.using(lexer.lex, t, base, start, end, &[0]),
            None => cx.out.push(Token::String, base + start, base + end),
        }
    }
    group(cx, base, s, 9, Token::StringBacktick);
}
