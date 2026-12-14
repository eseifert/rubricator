// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `YamlLexer` (an `ExtendedRegexLexer`), which
//! keep track of the indentation in a context of their own
//! (`YamlLexerContext`). Each gets the match (`s[0]..s[1]`, group i in
//! `s[2 * i]..s[2 * i + 1]`), the position, which it moves to the end of
//! the match unless it says otherwise, the stack of states and the context,
//! and the values its closure has in Python (by name, in order). Lengths
//! count characters, as Python's do.

use crate::Token;
use crate::engine::{Cx, span};

/// `YamlLexerContext`: the levels of indentation.
pub(crate) struct Context {
    indent_stack: Vec<i64>,
    indent: i64,
    next_indent: i64,
    block_scalar_indent: Option<i64>,
}

impl Default for Context {
    fn default() -> Context {
        Context {
            indent_stack: Vec::new(),
            indent: -1,
            next_indent: 0,
            block_scalar_indent: None,
        }
    }
}

/// The match: its start, its end and its length in characters.
fn matched(t: &str, s: &[usize]) -> (usize, usize, i64) {
    let (start, end) = span(s, 0).unwrap_or((0, 0));
    let len = t.get(start..end).map_or(0, |text| text.chars().count());
    (start, end, i64::try_from(len).unwrap_or(i64::MAX))
}

/// Where in `t[start..end]` Python's `text[:k]` ends (`k` counts
/// characters; a negative one from the end).
fn cut(t: &str, start: usize, end: usize, k: i64) -> usize {
    let text = t.get(start..end).unwrap_or_default();
    let len = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);
    let k = if k < 0 { (len + k).max(0) } else { k.min(len) };
    let k = usize::try_from(k).unwrap_or(0);
    start + text.char_indices().nth(k).map_or(text.len(), |(i, _)| i)
}

fn push(cx: &mut Cx<'_>, base: usize, token: Token, start: usize, end: usize) {
    cx.push(token, base + start, base + end);
}

/// `something`: the match, unless it is empty (then the position stays).
#[allow(clippy::too_many_arguments)]
pub(crate) fn something(
    cx: &mut Cx<'_>,
    _t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    _stack: &mut Vec<u16>,
    _ctx: &mut Context,
    token: Token,
) {
    let (start, end) = span(s, 0).unwrap_or((0, 0));
    if start >= end {
        return;
    }
    push(cx, base, token, start, end);
    *pos = end;
}

/// `reset_indent`: no levels of indentation (a document starts).
#[allow(clippy::too_many_arguments)]
pub(crate) fn reset_indent(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    _stack: &mut Vec<u16>,
    ctx: &mut Context,
    token: Token,
) {
    let (start, end, _) = matched(t, s);
    *ctx = Context::default();
    push(cx, base, token, start, end);
    *pos = end;
}

/// `save_indent`: a possible level of indentation (at the start of a line
/// if `start`); what is indented past a level that ends is an error.
#[allow(clippy::too_many_arguments)]
pub(crate) fn save_indent(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    _stack: &mut Vec<u16>,
    ctx: &mut Context,
    start_of_line: bool,
    token: Token,
) {
    let (start, end, len) = matched(t, s);
    let mut split = end;
    if start_of_line {
        ctx.next_indent = len;
        if ctx.next_indent < ctx.indent {
            while ctx.next_indent < ctx.indent {
                // Pygments fails on an empty list; this keeps the lowest.
                ctx.indent = ctx.indent_stack.pop().unwrap_or(-1);
            }
            if ctx.next_indent > ctx.indent {
                split = cut(t, start, end, ctx.indent);
            }
        }
    } else {
        ctx.next_indent += len;
    }
    if split > start {
        push(cx, base, token, start, split);
    }
    if split < end {
        push(cx, base, Token::WhitespaceError, split, end);
    }
    *pos = end;
}

/// `set_indent`: the level of indentation saved before, if deeper.
#[allow(clippy::too_many_arguments)]
pub(crate) fn set_indent(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    _stack: &mut Vec<u16>,
    ctx: &mut Context,
    implicit: bool,
    token: Token,
) {
    let (start, end, len) = matched(t, s);
    if ctx.indent < ctx.next_indent {
        ctx.indent_stack.push(ctx.indent);
        ctx.indent = ctx.next_indent;
    }
    if !implicit {
        ctx.next_indent += len;
    }
    push(cx, base, token, start, end);
    *pos = end;
}

/// `set_block_scalar_indent`: the indentation of a block scalar, if its
/// header gives it (group 1).
#[allow(clippy::too_many_arguments)]
pub(crate) fn set_block_scalar_indent(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    _stack: &mut Vec<u16>,
    ctx: &mut Context,
    token: Token,
) {
    let (start, end, len) = matched(t, s);
    ctx.block_scalar_indent = None;
    if len == 0 {
        return;
    }
    let increment = span(s, 1)
        .and_then(|(a, e)| t.get(a..e))
        .and_then(|digits| digits.parse::<i64>().ok());
    if let Some(increment) = increment {
        ctx.block_scalar_indent = Some(ctx.indent.max(0) + increment);
    }
    push(cx, base, token, start, end);
    *pos = end;
}

/// `parse_block_scalar_empty_line`: an empty line of a block scalar, its
/// spaces past the scalar's indentation content.
#[allow(clippy::too_many_arguments)]
pub(crate) fn parse_block_scalar_empty_line(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    _stack: &mut Vec<u16>,
    ctx: &mut Context,
    content: Token,
    indentation: Token,
) {
    let (start, end, len) = matched(t, s);
    match ctx.block_scalar_indent {
        Some(indent) if len > indent => {
            let split = cut(t, start, end, indent);
            push(cx, base, indentation, start, split);
            push(cx, base, content, split, end);
        }
        _ => {
            if len > 0 {
                push(cx, base, indentation, start, end);
            }
        }
    }
    *pos = end;
}

/// `parse_block_scalar_indent`: the indentation of a line of a block
/// scalar; less ends the scalar (two states fewer, the position stays).
#[allow(clippy::too_many_arguments)]
pub(crate) fn parse_block_scalar_indent(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    stack: &mut Vec<u16>,
    ctx: &mut Context,
    token: Token,
) {
    let (start, end, len) = matched(t, s);
    let ends = match ctx.block_scalar_indent {
        None => len <= ctx.indent.max(0),
        Some(indent) => len < indent,
    };
    if ends {
        stack.pop();
        stack.pop();
        return;
    }
    if ctx.block_scalar_indent.is_none() {
        ctx.block_scalar_indent = Some(len);
    }
    if len > 0 {
        push(cx, base, token, start, end);
        *pos = end;
    }
}

/// `parse_plain_scalar_indent`: the indentation of a line of a plain
/// scalar; no more than the level ends the scalar (two states fewer, the
/// position stays).
#[allow(clippy::too_many_arguments)]
pub(crate) fn parse_plain_scalar_indent(
    cx: &mut Cx<'_>,
    t: &str,
    base: usize,
    s: &[usize],
    pos: &mut usize,
    stack: &mut Vec<u16>,
    ctx: &mut Context,
    token: Token,
) {
    let (start, end, len) = matched(t, s);
    if len <= ctx.indent {
        stack.pop();
        stack.pop();
        return;
    }
    if len > 0 {
        push(cx, base, token, start, end);
        *pos = end;
    }
}

/// The callback of this function's name (after `yaml::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "something" => Some(f(|c| {
            let token = c.token(0);
            if let super::Context::Yaml(ctx) = c.ctx {
                something(c.cx, c.t, c.base, c.s, c.pos, c.stack, ctx, token);
            }
        })),
        "reset_indent" => Some(f(|c| {
            let token = c.token(0);
            if let super::Context::Yaml(ctx) = c.ctx {
                reset_indent(c.cx, c.t, c.base, c.s, c.pos, c.stack, ctx, token);
            }
        })),
        "save_indent" => Some(f(|c| {
            let (start, token) = (c.flag(0), c.token(1));
            if let super::Context::Yaml(ctx) = c.ctx {
                save_indent(c.cx, c.t, c.base, c.s, c.pos, c.stack, ctx, start, token);
            }
        })),
        "set_indent" => Some(f(|c| {
            let (implicit, token) = (c.flag(0), c.token(1));
            if let super::Context::Yaml(ctx) = c.ctx {
                set_indent(c.cx, c.t, c.base, c.s, c.pos, c.stack, ctx, implicit, token);
            }
        })),
        "set_block_scalar_indent" => Some(f(|c| {
            let token = c.token(0);
            if let super::Context::Yaml(ctx) = c.ctx {
                set_block_scalar_indent(c.cx, c.t, c.base, c.s, c.pos, c.stack, ctx, token);
            }
        })),
        "parse_block_scalar_empty_line" => Some(f(|c| {
            let (content, indentation) = (c.token(0), c.token(1));
            if let super::Context::Yaml(ctx) = c.ctx {
                parse_block_scalar_empty_line(
                    c.cx,
                    c.t,
                    c.base,
                    c.s,
                    c.pos,
                    c.stack,
                    ctx,
                    content,
                    indentation,
                );
            }
        })),
        "parse_block_scalar_indent" => Some(f(|c| {
            let token = c.token(0);
            if let super::Context::Yaml(ctx) = c.ctx {
                parse_block_scalar_indent(c.cx, c.t, c.base, c.s, c.pos, c.stack, ctx, token);
            }
        })),
        "parse_plain_scalar_indent" => Some(f(|c| {
            let token = c.token(0);
            if let super::Context::Yaml(ctx) = c.ctx {
                parse_plain_scalar_indent(c.cx, c.t, c.base, c.s, c.pos, c.stack, ctx, token);
            }
        })),
        _ => None,
    }
}
