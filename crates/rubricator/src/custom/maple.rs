// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `MapleLexer`: delayed expressions in quotes
//! (`'...'`), whose content is lexed as code.

use super::{Call, Context as Shared};
use crate::Token;
use crate::engine::span;
use crate::interp;

/// How deep delayed expressions are lexed within each other; beyond, their
/// content is plain text (Pygments' recursion has no limit of its own).
const MAX_DEPTH: u32 = 32;

/// How deep the callback is in delayed expressions.
#[derive(Default)]
pub(crate) struct Context {
    depth: u32,
}

/// `delayed_callback`: the quotes (group 1, before and after) and the
/// content (group 2), lexed with the stack as it is up to the end of the
/// content.
pub(crate) fn delayed(c: &mut Call<'_, '_>) {
    let (Some((q, content)), Some((_, content_end)), Some((_, end))) =
        (span(c.s, 1), span(c.s, 2), span(c.s, 0))
    else {
        return;
    };
    c.cx.push(Token::Punctuation, c.base + q, c.base + content);
    let depth = if let Shared::Maple(ctx) = &mut *c.ctx {
        ctx.depth += 1;
        ctx.depth
    } else {
        MAX_DEPTH
    };
    if depth < MAX_DEPTH {
        *c.pos = content;
        interp::run(c.g, c.t, c.base, c.pos, content_end, c.stack, c.ctx, c.cx);
    } else {
        c.cx.push(Token::Text, c.base + content, c.base + content_end);
    }
    if let Shared::Maple(ctx) = &mut *c.ctx {
        ctx.depth -= 1;
    }
    c.cx.push(
        Token::Punctuation,
        c.base + content_end,
        c.base + content_end + (content - q),
    );
    *c.pos = end;
}

/// The callback of this function's name (after `maple::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "delayed" => Some(f(delayed)),
        _ => None,
    }
}
