// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `SchemeLexer.decimal_cb` and `ShenLexer.get_tokens_unprocessed`.

use std::ops::Range;

use crate::Token;
use crate::data::Grammar;
use crate::engine::{Cx, span};

use super::Call;

/// A decimal number: a float if it has a dot (`[+-]inf.0` and `nan.0`
/// too), an integer if not.
pub(crate) fn decimal(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let text = c.t.as_bytes().get(start..end).unwrap_or_default();
    let token = if text.contains(&b'.') {
        Token::NumberFloat
    } else {
        Token::NumberInteger
    };
    c.cx.push(token, c.base + start, c.base + end);
}

/// Pygments' `ShenLexer._relevant`: whether a token is neither space nor a
/// comment.
fn relevant(token: Token) -> bool {
    !matches!(
        token,
        Token::Text | Token::Whitespace | Token::CommentSingle | Token::CommentMultiline
    )
}

/// Pygments' `str.istitle()`: whether the text has cased characters, the
/// uppercase and titlecase ones only after uncased ones, the lowercase
/// ones only after cased ones.
fn is_title(text: &str) -> bool {
    let (mut cased, mut after_cased) = (false, false);
    for c in text.chars() {
        if c.is_uppercase() || is_titlecase(c) {
            if after_cased {
                return false;
            }
            (cased, after_cased) = (true, true);
        } else if c.is_lowercase() {
            if !after_cased {
                return false;
            }
            (cased, after_cased) = (true, true);
        } else {
            after_cased = false;
        }
    }
    cased
}

/// Whether the character is a titlecase letter (Unicode's category Lt).
fn is_titlecase(c: char) -> bool {
    matches!(c,
        '\u{1c5}' | '\u{1c8}' | '\u{1cb}' | '\u{1f2}' | '\u{1f88}'..='\u{1f8f}'
        | '\u{1f98}'..='\u{1f9f}' | '\u{1fa8}'..='\u{1faf}' | '\u{1fbc}' | '\u{1fcc}' | '\u{1ffc}')
}

/// Pygments' `ShenLexer.get_tokens_unprocessed`: a symbol (`Literal`) or
/// variable after `(` is a keyword or a builtin (`words[0]`, `words[1]`)
/// or else a function, some symbols are builtins anywhere (`words[2]`); then
/// the names after a declaration (`words[3]`) after `(` get their types.
/// (Where the text ends in a declaration, Pygments yields its last token
/// again; this does not.)
pub(crate) fn shen(cx: &mut Cx<'_>, g: &Grammar, mut tokens: Vec<(Token, Range<usize>)>) {
    let source = cx.source();
    let text = |range: &Range<usize>| source.get(range.clone()).unwrap_or_default();
    let list = |i: usize| g.words.get(i);
    // `_process_symbols`.
    let mut opening = false;
    for (token, range) in &mut tokens {
        let value = text(range);
        if opening && matches!(*token, Token::Literal | Token::NameVariable) {
            *token = if super::is_word(list(0), value) {
                Token::Keyword
            } else if super::is_word(list(1), value) {
                Token::NameBuiltin
            } else {
                Token::NameFunction
            };
        } else if *token == Token::Literal && super::is_word(list(2), value) {
            *token = Token::NameBuiltin;
        }
        opening = value == "(" && *token == Token::Punctuation;
    }
    // `_process_declarations`.
    let mut tokens = tokens.into_iter();
    let mut opening = false;
    while let Some((token, range)) = tokens.next() {
        cx.push(token, range.start, range.end);
        if relevant(token) {
            let value = text(&range);
            if opening && token == Token::Keyword && super::is_word(list(3), value) {
                declaration(cx, value, &mut tokens, text);
            }
            opening = value == "(" && token == Token::Punctuation;
        }
    }
}

/// Pygments' `ShenLexer._process_declaration`: the tokens after the
/// declaration `name`.
fn declaration<'s>(
    cx: &mut Cx<'_>,
    name: &str,
    tokens: &mut impl Iterator<Item = (Token, Range<usize>)>,
    text: impl Fn(&Range<usize>) -> &'s str,
) {
    // The first token that is neither space nor a comment.
    let Some((token, range)) = next_relevant(cx, tokens) else {
        return;
    };
    let literal = token == Token::Literal;
    match name {
        "datatype" => {
            // The rest of the text: a symbol after `:` is a type.
            let token = if literal { Token::KeywordType } else { token };
            cx.push(token, range.start, range.end);
            let mut after_colon = false;
            for (token, range) in tokens {
                let literal = token == Token::Literal;
                let new = if after_colon && literal {
                    Token::KeywordType
                } else {
                    token
                };
                cx.push(new, range.start, range.end);
                if relevant(new) {
                    after_colon = new == Token::Literal && text(&range) == ":";
                }
            }
        }
        "package" => {
            let token = if literal { Token::NameNamespace } else { token };
            cx.push(token, range.start, range.end);
        }
        "define" => {
            let token = if literal { Token::NameFunction } else { token };
            cx.push(token, range.start, range.end);
            let Some((token, range)) = next_relevant(cx, tokens) else {
                return;
            };
            if token == Token::Literal && text(&range) == "{" {
                cx.push(Token::Punctuation, range.start, range.end);
                signature(cx, tokens, text);
            } else {
                cx.push(token, range.start, range.end);
            }
        }
        _ => {
            let token = if literal { Token::NameFunction } else { token };
            cx.push(token, range.start, range.end);
        }
    }
}

/// Adds the tokens up to the first one that is neither space nor a
/// comment, and gives that one.
fn next_relevant(
    cx: &mut Cx<'_>,
    tokens: &mut impl Iterator<Item = (Token, Range<usize>)>,
) -> Option<(Token, Range<usize>)> {
    for (token, range) in tokens {
        if relevant(token) {
            return Some((token, range));
        }
        cx.push(token, range.start, range.end);
    }
    None
}

/// Pygments' `ShenLexer._process_signature`: up to `}`, symbols and
/// functions are variables if they are in title case, types if not.
fn signature<'s>(
    cx: &mut Cx<'_>,
    tokens: &mut impl Iterator<Item = (Token, Range<usize>)>,
    text: impl Fn(&Range<usize>) -> &'s str,
) {
    for (token, range) in tokens {
        let value = text(&range);
        if token == Token::Literal && value == "}" {
            cx.push(Token::Punctuation, range.start, range.end);
            return;
        }
        let token = if matches!(token, Token::Literal | Token::NameFunction) {
            if is_title(value) {
                Token::NameVariable
            } else {
                Token::KeywordType
            }
        } else {
            token
        };
        cx.push(token, range.start, range.end);
    }
}

/// The callback of this function's name (after `lisp::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "decimal" => Some(f(decimal)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::is_title;

    #[test]
    fn title_case_as_python_has_it() {
        for text in ["A", "Abc", "X_1", "Ab Cd", "A-B", "\u{1c5}x", "Éa"] {
            assert!(is_title(text), "{text}");
        }
        for text in ["", "a", "aB", "AB", "1", "-", "Ab cd", "\u{1c4}\u{1c5}"] {
            assert!(!is_title(text), "{text}");
        }
    }
}
