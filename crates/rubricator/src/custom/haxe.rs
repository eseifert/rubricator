// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callback of Pygments' `HaxeLexer`: preprocessor directives, where
//! `#else` and `#elseif` go back to the stack of states before `#if`.

use super::{Call, Context as Shared};
use crate::Token;
use crate::engine::span;

/// The stacks of states before each open `#if` (Pygments keeps them in
/// the lexer as `preproc_stack`).
#[derive(Default)]
pub(crate) struct Context {
    saved: Vec<Vec<u16>>,
}

/// `preproc_callback`: `#` and the directive (group 2).
pub(crate) fn preproc(c: &mut Call<'_, '_>) {
    let (Some((start, end)), Some((a, e))) = (span(c.s, 0), span(c.s, 2)) else {
        return;
    };
    let directive = c.t.get(a..e).unwrap_or_default();
    // The copies of the stack take from the budget of steps (with `#if`s
    // left open they grow, as in Pygments).
    if matches!(directive, "if" | "else" | "elseif") {
        c.cx.fuel = c.cx.fuel.saturating_sub(c.stack.len());
    }
    if let Shared::Haxe(ctx) = &mut *c.ctx {
        match directive {
            "if" => ctx.saved.push(c.stack.clone()),
            "else" | "elseif" => {
                if let Some(saved) = ctx.saved.last() {
                    c.stack.clone_from(saved);
                }
            }
            "end" => {
                ctx.saved.pop();
            }
            _ => {}
        }
    }
    let next = match directive {
        "if" | "elseif" => c.g.state("preproc-expr"),
        "error" => c.g.state("preproc-error"),
        _ => None,
    };
    if let Some(next) = next {
        c.stack.push(next);
    }
    c.cx.push(Token::CommentPreproc, c.base + start, c.base + end);
    *c.pos = end;
}

/// The callback of this function's name (after `haxe::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "preproc" => Some(f(preproc)),
        _ => None,
    }
}
