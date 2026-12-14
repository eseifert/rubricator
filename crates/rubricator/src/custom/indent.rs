// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks that Pygments' lexers of languages by indentation (Sass,
//! Haml, Pug, Scaml, Slim) share, from its CSS module: a line that starts a
//! block (a comment, a filter) makes the lines indented deeper after it
//! lines of that block.

use super::{Call, Context as Shared};
use crate::Token;
use crate::engine::span;

/// What the callbacks share: the indentation of the last line, and the
/// block that a line started (its state, and the indentation of that line),
/// as ranges of the text.
#[derive(Default)]
pub(crate) struct Context {
    last: Option<(usize, usize)>,
    block: Option<(u16, (usize, usize))>,
}

/// `_indentation`: the indentation of a line; in a block if it is deeper
/// than the line that started the block, else in `content` (and the block
/// ends).
pub(crate) fn indentation(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    c.cx.push(Token::Whitespace, c.base + start, c.base + end);
    *c.pos = end;
    let Shared::Indent(ctx) = &mut *c.ctx else {
        return;
    };
    ctx.last = Some((start, end));
    let text = |(a, e): (usize, usize)| c.t.get(a..e).unwrap_or_default();
    let indentation = text((start, end));
    match ctx.block {
        Some((state, block))
            if indentation.starts_with(text(block)) && indentation != text(block) =>
        {
            c.stack.push(state);
        }
        _ => {
            ctx.block = None;
            c.stack.push(c.g.state("content").unwrap_or(0));
        }
    }
}

/// `_starts_block(token, state)`: a token (of argument 1) that starts a
/// block (in the state of argument 0) at the indentation of its line.
pub(crate) fn starts_block(c: &mut Call<'_, '_>) {
    let (state, token) = (c.state(0), c.token(1));
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    c.cx.push(token, c.base + start, c.base + end);
    *c.pos = end;
    if let Shared::Indent(ctx) = &mut *c.ctx {
        ctx.block = state.map(|state| (state, ctx.last.unwrap_or((0, 0))));
    }
}

/// The callback of this function's name (after `indent::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "indentation" => Some(f(indentation)),
        "starts_block" => Some(f(starts_block)),
        _ => None,
    }
}
