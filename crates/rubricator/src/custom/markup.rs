// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `RstLexer` and `MarkdownLexer` that lex code
//! blocks with the lexer of their language (if rubricator has it; Pygments
//! may have one where rubricator does not, and then highlights the block
//! where rubricator does not).

use crate::Token;
use crate::engine::{Cx, Info, span};
use crate::generated;

/// Python's `str.isspace()`.
fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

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

/// The ends of the lines of `text` as Python's `str.splitlines(True)` splits
/// it (after `\n`, `\r`, `\r\n`, `\v`, `\f`, `\x1c` to `\x1e`, `\x85`,
/// ` ` and ` `).
fn line_ends(text: &str) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let mut end = i + c.len_utf8();
        match c {
            '\r' => {
                if let Some(&(_, '\n')) = chars.peek() {
                    chars.next();
                    end += 1;
                }
            }
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}'
            | '\u{2029}' => {}
            _ => continue,
        }
        ends.push(end);
    }
    if ends.last().copied().unwrap_or(0) < text.len() {
        ends.push(text.len());
    }
    ends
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
    let block = t.get(start..end).unwrap_or_default();
    let mut code = String::with_capacity(block.len());
    // Per line that loses its indentation: where in the code, and the
    // indentation (in `block`).
    let mut insertions: Vec<(usize, usize, usize)> = Vec::new();
    // Where in `block` each run of the code starts, by where in the code.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut from = 0;
    for to in line_ends(block) {
        let line = block.get(from..to).unwrap_or_default();
        let cut = if line.chars().count() > indent {
            line.char_indices().nth(indent).map_or(0, |(i, _)| i)
        } else {
            0
        };
        if cut > 0 {
            insertions.push((code.len(), from, from + cut));
        }
        runs.push((code.len(), from + cut));
        code.push_str(line.get(cut..).unwrap_or_default());
        from = to;
    }
    let Some(found) = cx.tokens_of(lexer.lex, &code) else {
        cx.out.push(Token::Text, base + start, base + end);
        return;
    };
    let at = |p: usize| {
        let i = runs.partition_point(|&(c, _)| c <= p).saturating_sub(1);
        runs.get(i).map_or(p, |&(c, b)| b + (p - c))
    };
    let base = base + start;
    if insertions.is_empty() {
        for (token, range) in found {
            let p = at(range.start);
            cx.out.push(token, base + p, base + p + range.len());
        }
        return;
    }
    // With insertions, `do_insertions` drops the empty tokens.
    let mut pending = insertions.iter().peekable();
    for (token, range) in found {
        let mut piece = range.start;
        while let Some(&&(index, a, e)) = pending.peek() {
            if range.end < index {
                break;
            }
            if index > piece {
                let p = at(piece);
                cx.out.push(token, base + p, base + p + (index - piece));
            }
            cx.out.push(Token::Text, base + a, base + e);
            piece = piece.max(index);
            pending.next();
        }
        if piece < range.end {
            let p = at(piece);
            cx.out.push(token, base + p, base + p + (range.end - piece));
        }
    }
    for &(_, a, e) in pending {
        cx.out.push(Token::Text, base + a, base + e);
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
