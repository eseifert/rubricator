// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `RubyLexer` (an `ExtendedRegexLexer`):
//! here-documents, whose bodies follow the line that opens them, and
//! strings and regular expressions with interpolation, which are lexed on
//! their own. Each gets the match (`s[0]..s[1]`, group i in
//! `s[2 * i]..s[2 * i + 1]`), the position, the stack of states and the
//! context.

use crate::Token;
use crate::engine::{Cx, span};
use crate::generated::ruby::{lex, run, states};

/// The most here-documents open at once (Pygments' limit of its recursion).
const MAX_HEREDOCS: usize = 100;

/// The here-documents of the line being lexed (Pygments keeps them in the
/// context as `heredocstack`): whether the end may be indented (`<<-`,
/// `<<~`), and where their name is.
#[derive(Default)]
pub(crate) struct Context {
    heredocs: Vec<(bool, usize, usize)>,
}

fn group(cx: &mut Cx<'_>, base: usize, s: &[usize], i: usize, token: Token) {
    if let Some((start, end)) = span(s, i) {
        cx.out.push(token, base + start, base + end);
    }
}

/// Python's `str.strip()` and `str.rstrip()`.
fn strip(line: &str, both: bool) -> &str {
    if both {
        line.trim_matches(super::is_space)
    } else {
        line.trim_end_matches(super::is_space)
    }
}

/// `heredoc_callback`: a here-document's start (groups 1 to 4: `<<`, quote,
/// name, quote); the rest of its line (group 5) is lexed up to the line end,
/// and then, back on the first here-document of the line, the bodies of all
/// of them follow, each up to a line that is its name.
#[allow(clippy::too_many_arguments)]
pub(crate) fn heredoc(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    stack: &mut Vec<u16>,
    ctx: &mut Context,
) {
    group(cx, base, s, 1, Token::Operator);
    group(cx, base, s, 2, Token::StringHeredoc);
    group(cx, base, s, 3, Token::StringDelimiter);
    group(cx, base, s, 4, Token::StringHeredoc);
    let (Some((open, _)), Some((name_start, name_end)), Some((rest, line_end)), Some((_, end))) =
        (span(s, 1), span(s, 3), span(s, 5), span(s, 0))
    else {
        return;
    };
    let tolerant =
        matches!(t.get(open..name_start), Some(o) if o.starts_with("<<-") || o.starts_with("<<~"));
    let outermost = ctx.heredocs.is_empty();
    ctx.heredocs.push((tolerant, name_start, name_end));
    *pos = rest;
    if ctx.heredocs.len() < MAX_HEREDOCS {
        run(t, base, pos, line_end, stack, ctx, cx);
    } else {
        cx.out
            .push(Token::StringHeredoc, base + rest, base + line_end);
    }
    *pos = end;
    if !outermost {
        return;
    }
    for (tolerant, name_start, name_end) in std::mem::take(&mut ctx.heredocs) {
        let name = t.get(name_start..name_end).unwrap_or_default();
        let first = *pos;
        let mut found = false;
        let mut line_start = first;
        // The lines (with their line end) up to the one that is the name.
        while let Some(i) = t.get(line_start..).and_then(|rest| rest.find('\n')) {
            let next = line_start + i + 1;
            cx.fuel = cx.fuel.saturating_sub(next - line_start);
            let line = t.get(line_start..next).unwrap_or_default();
            if strip(line, tolerant) == name {
                if line_start > first {
                    cx.out
                        .push(Token::StringHeredoc, base + first, base + line_start);
                }
                cx.out
                    .push(Token::StringDelimiter, base + line_start, base + next);
                *pos = next;
                found = true;
                break;
            }
            line_start = next;
        }
        if !found && line_start > first {
            // No end: the lines are errors.
            cx.out.push(Token::Error, base + first, base + line_start);
            *pos = line_start;
        }
    }
}

/// The callbacks of interpolated strings and regular expressions: the
/// start (group 1), the content (group 3) lexed on its own from `state`
/// alone (as Pygments' new context has it), the end (group 4).
#[allow(clippy::too_many_arguments)]
fn interpolated(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    token: Token,
    state: u16,
) {
    group(cx, base, s, 1, token);
    if let Some((start, end)) = span(s, 3) {
        cx.using(lex, t, base, start, end, &[state]);
    }
    group(cx, base, s, 4, token);
    if let Some((_, end)) = span(s, 0) {
        *pos = end;
    }
}

/// `intp_regex_callback`: a regular expression with interpolation (`%r`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn interpolated_regex(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    _stack: &mut Vec<u16>,
    _ctx: &mut Context,
) {
    interpolated(
        cx,
        t,
        base,
        s,
        pos,
        Token::StringRegex,
        states::INTERPOLATED_REGEX,
    );
}

/// `intp_string_callback`: a string with interpolation (`%Q`, `%W`, ...).
#[allow(clippy::too_many_arguments)]
pub(crate) fn interpolated_string(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    _stack: &mut Vec<u16>,
    _ctx: &mut Context,
) {
    interpolated(
        cx,
        t,
        base,
        s,
        pos,
        Token::StringOther,
        states::INTERPOLATED_STRING,
    );
}
