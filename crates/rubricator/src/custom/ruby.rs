// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `RubyLexer` (an `ExtendedRegexLexer`):
//! here-documents, whose bodies follow the line that opens them, and
//! strings and regular expressions with interpolation, which are lexed on
//! their own; and the here-documents of Crystal and Terraform, which
//! Pygments writes after Ruby's. Each gets the match (`s[0]..s[1]`, group i
//! in `s[2 * i]..s[2 * i + 1]`), the position, the stack of states and the
//! context.
//!
//! Where a here-document has no end, its lines are errors; Crystal's and
//! Terraform's lexers in Pygments then lex them again (as Ruby's did before
//! it was fixed), so that the text repeats: these go on after them.

use super::Call;
use crate::Token;
use crate::engine::{Cx, span};
#[cfg(any(feature = "ruby", feature = "lexers-crystal"))]
use crate::interp;

/// The most here-documents open at once (Pygments' limit of its recursion).
#[cfg(any(feature = "ruby", feature = "lexers-crystal"))]
const MAX_HEREDOCS: usize = 100;

/// The here-documents of the line being lexed (Pygments keeps them in the
/// context as `heredocstack`): whether the end may be indented (`<<-`,
/// `<<~`), and where their name is.
#[derive(Default)]
#[cfg(any(feature = "ruby", feature = "lexers-crystal"))]
pub(crate) struct Context {
    heredocs: Vec<(bool, usize, usize)>,
}

fn group(cx: &mut Cx<'_>, base: usize, s: &[usize], i: usize, token: Token) {
    if let Some((start, end)) = span(s, i) {
        cx.push(token, base + start, base + end);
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

/// `heredoc_callback` of Ruby (`tolerant`: `<<-`, `<<~`) and Crystal
/// (`<<-`): a here-document's start (groups 1 to 4: `<<`, quote, name,
/// quote, the start of group 1 one of `tolerant` if its end may be
/// indented); the rest of its line (group 5) is lexed up to the line end,
/// and then, back on the first here-document of the line, the bodies of
/// all of them follow.
#[cfg(any(feature = "ruby", feature = "lexers-crystal"))]
fn heredocs(c: &mut Call<'_, '_>, tolerant: &[&str]) {
    let (cx, t, base, s) = (&mut *c.cx, c.t, c.base, c.s);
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
        matches!(t.get(open..name_start), Some(o) if tolerant.iter().any(|p| o.starts_with(p)));
    let super::Context::Ruby(ctx) = &mut *c.ctx else {
        return;
    };
    let outermost = ctx.heredocs.is_empty();
    ctx.heredocs.push((tolerant, name_start, name_end));
    let nested = ctx.heredocs.len();
    *c.pos = rest;
    if nested < MAX_HEREDOCS {
        interp::run(c.g, t, base, c.pos, line_end, c.stack, c.ctx, c.cx);
    } else {
        c.cx.out
            .push(Token::StringHeredoc, base + rest, base + line_end);
    }
    *c.pos = end;
    if !outermost {
        return;
    }
    let super::Context::Ruby(ctx) = &mut *c.ctx else {
        return;
    };
    for (tolerant, name_start, name_end) in std::mem::take(&mut ctx.heredocs) {
        let name = t.get(name_start..name_end).unwrap_or_default();
        body(c.cx, t, base, c.pos, tolerant, name);
    }
}

/// The body of a here-document from `*pos` on, which it moves past it: the
/// lines up to one that is its name (stripped at both ends if `tolerant`,
/// else at the end), each a token, and that line as its delimiter; without
/// such a line, the lines are errors.
fn body(cx: &mut Cx<'_>, t: &str, base: usize, pos: &mut usize, tolerant: bool, name: &str) {
    let first = *pos;
    let mut line_start = first;
    // The lines (with their line end) up to the one that is the name.
    while let Some(i) = t.get(line_start..).and_then(|rest| rest.find('\n')) {
        let next = line_start + i + 1;
        cx.fuel = cx.fuel.saturating_sub(next - line_start);
        let line = t.get(line_start..next).unwrap_or_default();
        if strip(line, tolerant) == name {
            for (start, end) in lines(t, first, line_start) {
                cx.out.push(Token::StringHeredoc, base + start, base + end);
            }
            cx.out
                .push(Token::StringDelimiter, base + line_start, base + next);
            *pos = next;
            return;
        }
        line_start = next;
    }
    // No end: the lines are errors.
    for (start, end) in lines(t, first, line_start) {
        cx.push(Token::Error, base + start, base + end);
    }
    *pos = line_start;
}

/// The lines (each with its line end) from `start` to `end`, which is where
/// one ends, as Pygments yields a here-document's lines one by one.
fn lines(t: &str, start: usize, end: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut at = start;
    std::iter::from_fn(move || {
        let next = at + t.get(at..end)?.find('\n')? + 1;
        let line = (at, next);
        at = next;
        Some(line)
    })
}

/// `RubyLexer.heredoc_callback`.
#[cfg(feature = "ruby")]
pub(crate) fn heredoc(c: &mut Call<'_, '_>) {
    heredocs(c, &["<<-", "<<~"]);
}

/// `CrystalLexer.heredoc_callback`.
#[cfg(feature = "lexers-crystal")]
pub(crate) fn crystal_heredoc(c: &mut Call<'_, '_>) {
    heredocs(c, &["<<-"]);
}

/// `TerraformLexer.heredoc_callback`: a here-document's start (groups 1
/// and 2: `<<`, name), the rest of its line (group 3) as part of it, and its
/// body after the line, whose end may be indented.
#[cfg(feature = "terraform")]
pub(crate) fn terraform_heredoc(c: &mut Call<'_, '_>) {
    let (t, base, s) = (c.t, c.base, c.s);
    group(c.cx, base, s, 1, Token::Operator);
    group(c.cx, base, s, 2, Token::StringDelimiter);
    group(c.cx, base, s, 3, Token::StringHeredoc);
    let (Some((name_start, name_end)), Some((_, end))) = (span(s, 2), span(s, 0)) else {
        return;
    };
    *c.pos = end;
    let name = t.get(name_start..name_end).unwrap_or_default();
    body(c.cx, t, base, c.pos, true, name);
}

/// The callbacks of interpolated strings and regular expressions: the
/// start (group 1, of type `token`), the content (group 3) lexed on its own
/// from `state` alone (as Pygments' new context has it), the end (group 4).
#[cfg(feature = "ruby")]
fn interpolated(c: &mut Call<'_, '_>, token: Token, state: &str) {
    let (t, base, s) = (c.t, c.base, c.s);
    group(c.cx, base, s, 1, token);
    if let Some((start, end)) = span(s, 3) {
        match c.g.state(state) {
            Some(state) => c.cx.using_grammar(c.g, t, base, (start, end), &[state]),
            None => c.cx.push(token, base + start, base + end),
        }
    }
    group(c.cx, base, s, 4, token);
    if let Some((_, end)) = span(s, 0) {
        *c.pos = end;
    }
}

#[cfg(feature = "ruby")]
pub(crate) fn interpolated_regex(c: &mut Call<'_, '_>) {
    interpolated(c, Token::StringRegex, "interpolated-regex");
}

#[cfg(feature = "ruby")]
pub(crate) fn interpolated_string(c: &mut Call<'_, '_>) {
    interpolated(c, Token::StringOther, "interpolated-string");
}

/// The callback of this function's name (after `ruby::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        #[cfg(feature = "ruby")]
        "heredoc" => Some(f(heredoc)),
        #[cfg(feature = "lexers-crystal")]
        "crystal_heredoc" => Some(f(crystal_heredoc)),
        #[cfg(feature = "terraform")]
        "terraform_heredoc" => Some(f(terraform_heredoc)),
        #[cfg(feature = "ruby")]
        "interpolated_regex" => Some(f(interpolated_regex)),
        #[cfg(feature = "ruby")]
        "interpolated_string" => Some(f(interpolated_string)),
        _ => None,
    }
}
