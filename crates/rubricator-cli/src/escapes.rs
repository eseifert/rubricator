// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `LatexEmbeddedLexer`, which pygmentize puts around the lexer
//! for the LaTeX formatter's `escapeinside`: text between the two
//! delimiters, outside strings and comments, becomes `Token.Escape` (LaTeX
//! as it is), and the rest is lexed without it.

use rubricator::{Lexer, Options, Token};

/// The two delimiters of `escapeinside`, if it has two characters.
pub(crate) fn delimiters(value: Option<&str>) -> Option<(char, char)> {
    let mut chars = value?.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(left), Some(right), None) => Some((left, right)),
        _ => None,
    }
}

/// Whether a type is a comment or a string (or one of their subtypes).
fn kept(token: Token) -> bool {
    let name = token.name();
    ["Comment", "Literal.String"]
        .iter()
        .any(|p| name == *p || name.strip_prefix(p).is_some_and(|r| r.starts_with('.')))
}

/// The tokens of `code` (prepared as the options say) with escapes.
pub(crate) fn tokens(
    lexer: Lexer,
    code: &str,
    options: &Options,
    (left, right): (char, char),
) -> Vec<(Token, String)> {
    // The code as the lexer prepares it, then lexed as it is.
    let prepared: String = lexer
        .tokens_with(code, options)
        .iter()
        .map(|(_, text)| text)
        .collect();
    let raw = options
        .clone()
        .stripnl(false)
        .stripall(false)
        .ensurenl(false)
        .tabsize(0);
    let mut split = Split::default();
    let mut run = String::new();
    for (token, text) in lexer.tokens_with(&prepared, &raw).iter() {
        if kept(token) {
            split.escapes(&run, (left, right));
            run.clear();
            split.insert(token, text);
        } else {
            run.push_str(text);
        }
    }
    split.escapes(&run, (left, right));
    let Split {
        buffered,
        mut insertions,
        pending,
    } = split;
    if !pending.is_empty() {
        insertions.push((buffered.len(), pending));
    }
    let tokens: Vec<(Token, String)> = lexer
        .tokens_with(&buffered, &raw)
        .iter()
        .map(|(t, s)| (t, s.to_owned()))
        .collect();
    insert(insertions, tokens)
}

/// The code without the escapes, and what goes in where (at the length of
/// the code then): strings and comments, escapes and errors.
#[derive(Default)]
struct Split {
    buffered: String,
    insertions: Vec<(usize, Vec<(Token, String)>)>,
    /// What goes in before the next code.
    pending: Vec<(Token, String)>,
}

impl Split {
    /// A token that goes in as it is.
    fn insert(&mut self, token: Token, text: &str) {
        self.pending.push((token, text.to_owned()));
    }

    /// Code, after what waits to go in before it.
    fn code(&mut self, text: &str) {
        if !self.pending.is_empty() {
            self.insertions
                .push((self.buffered.len(), std::mem::take(&mut self.pending)));
        }
        self.buffered.push_str(text);
    }

    /// Code with escapes (`_find_escape_tokens`): between the delimiters,
    /// an escape; an opening without its end, an error.
    fn escapes(&mut self, run: &str, (left, right): (char, char)) {
        let mut text = run;
        while !text.is_empty() {
            let (a, rest) = text
                .split_once(left)
                .map_or((text, None), |(a, r)| (a, Some(r)));
            if !a.is_empty() {
                self.code(a);
            }
            let Some(rest) = rest else { break };
            if let Some((b, after)) = rest.split_once(right) {
                self.insert(Token::Escape, b);
                text = after;
            } else {
                self.insert(Token::Error, &left.to_string());
                text = rest;
            }
        }
    }
}

/// Pygments' `do_insertions`: the tokens with the insertions put in where
/// they go (at a position in the text of the tokens), splitting tokens.
fn insert(
    insertions: Vec<(usize, Vec<(Token, String)>)>,
    tokens: Vec<(Token, String)>,
) -> Vec<(Token, String)> {
    let mut out = Vec::new();
    let mut insertions = insertions.into_iter().peekable();
    let mut at = 0;
    for (token, value) in tokens {
        let mut from = 0;
        while let Some((index, _)) = insertions.peek()
            && at + value.len() >= *index
        {
            let cut = index - at;
            if let Some(part) = value.get(from..cut).filter(|p| !p.is_empty()) {
                out.push((token, part.to_owned()));
            }
            if let Some((_, inserted)) = insertions.next() {
                out.extend(inserted);
            }
            from = cut;
        }
        if let Some(rest) = value.get(from..).filter(|r| !r.is_empty()) {
            out.push((token, rest.to_owned()));
        }
        at += value.len();
    }
    for (_, inserted) in insertions {
        out.extend(inserted);
    }
    out
}
