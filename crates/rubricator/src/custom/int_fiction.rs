// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `Tads3Lexer.get_tokens_unprocessed` and
//! `Inform6Lexer.get_tokens_unprocessed`.

use std::collections::VecDeque;
use std::ops::Range;

use crate::Token;
use crate::data::Grammar;
use crate::engine::Cx;

/// The tokens between `#if 0` (or `#if nil`) and its `#else`, `#elif` or
/// `#endif` are comments, apart from the directives (whose nesting counts).
pub(crate) fn tads3(cx: &mut Cx<'_>, g: &Grammar, tokens: Vec<(Token, Range<usize>)>) {
    let source = cx.source();
    // How deep in `#if` directives the code is since an `#if 0` (0 if not
    // in one).
    let mut level = 0usize;
    for (token, Range { start, end }) in tokens {
        let text = source.get(start..end).unwrap_or_default();
        let mut token = token;
        if token == Token::CommentPreproc {
            let mut is = |name: &str| super::matches(cx, g, name, text);
            if level == 0 {
                if is("if_false") {
                    level = 1;
                }
            } else if level == 1 && is("else") {
                level = 0;
            } else if is("if") {
                level += 1;
            } else if is("endif") {
                level -= 1;
            }
        } else if level > 0 {
            token = Token::Comment;
        }
        cx.push(token, start, end);
    }
}

/// Whether a token is neither a comment nor text (Pygments' `token not in
/// Comment and token not in Text`).
fn counts(token: Token) -> bool {
    !token.is_in("comment") && !token.is_in("text")
}

/// `in` after a variable is a keyword if the second token after it that is
/// neither a comment nor text is `)` (`objectloop(a in b)`), an operator
/// as the rules make it if not (`objectloop(a in b && c)`).
pub(crate) fn inform6(cx: &mut Cx<'_>, _: &Grammar, tokens: Vec<(Token, Range<usize>)>) {
    let source = cx.source();
    let text = |range: &Range<usize>| source.get(range.clone()).unwrap_or_default();
    // `in` and the tokens after it, until it is known what it is.
    let mut queue: VecDeque<(Token, Range<usize>)> = VecDeque::new();
    // The tokens that count still to come into the queue (none if
    // negative).
    let mut missing = -1i8;
    let mut previous = None;
    for (token, range) in tokens {
        if previous == Some(Token::NameVariable) && text(&range) == "in" {
            // Pygments drops the tokens of the queue here (`a in b in c)`
            // loses `in b `); they stay, as they are.
            for (t, r) in queue.drain(..) {
                cx.push(t, r.start, r.end);
            }
            queue.push_back((token, range.clone()));
            missing = 2;
        } else if missing > 0 {
            if counts(token) {
                missing -= 1;
            }
            queue.push_back((token, range.clone()));
        } else {
            if missing == 0 {
                if queue.back().is_some_and(|(_, r)| text(r) == ")")
                    && let Some(first) = queue.front_mut()
                {
                    first.0 = Token::Keyword;
                }
                for (t, r) in queue.drain(..) {
                    cx.push(t, r.start, r.end);
                }
                missing = -1;
            }
            cx.push(token, range.start, range.end);
        }
        if counts(token) {
            previous = Some(token);
        }
    }
    for (t, r) in queue {
        cx.push(t, r.start, r.end);
    }
}
