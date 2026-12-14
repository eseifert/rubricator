// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `XQueryLexer`: each gives the groups of its
//! match their types and then changes the stack of states, and a second
//! stack of the states to go back to (`xquery_parse_state`), by hand.
//!
//! Pygments keeps that second stack in the lexer's class, shared by all
//! texts; here each text has its own, as in a new process. Where Pygments
//! pops it empty (and raises), nothing is pushed. Where a match's groups do
//! not cover it (Pygments loses that text), the rest is plain text.

use super::{Call, Context as Shared};
use crate::Token;
use crate::engine::span;

/// The states to go back to (`xquery_parse_state`), as ids of states.
#[derive(Default)]
pub(crate) struct Context {
    parse: Vec<u16>,
}

/// What a callback does to the stacks, after its tokens.
#[derive(Clone, Copy)]
enum Op {
    /// `ctx.stack = ['root']`.
    Root,
    /// Also pushes a state to go back to.
    RootPush(&'static str),
    /// Pushes a state, and one to go back to.
    Push(&'static str, &'static str),
    /// `pushstate_root_callback`: goes back to the current state later.
    PushRoot,
    /// `popstate_tag_callback`: back to the state to go back to, if any.
    PopTag,
    /// `popstate_xmlcomment_callback`: back to the state to go back to.
    PopComment,
    /// `popstate_kindtest_callback`.
    PopKindTest,
    /// `popstate_callback`.
    Pop,
}

/// The types of a callback's groups (from group 1 on), and what it does.
fn spec(function: &str) -> Option<(&'static [Token], Op)> {
    use Token::{Keyword, NameTag, Operator, Punctuation, StringDoc, Whitespace};
    const KWP: &[Token] = &[Keyword, Whitespace, Punctuation];
    Some(match function {
        "punctuation_root_callback" => (&[Punctuation], Op::Root),
        "operator_root_callback" => (&[Operator], Op::Root),
        "popstate_tag_callback" => (&[NameTag], Op::PopTag),
        "popstate_xmlcomment_callback" => (&[StringDoc], Op::PopComment),
        "popstate_kindtest_callback" => (&[Punctuation], Op::PopKindTest),
        "popstate_callback" => (&[Punctuation], Op::Pop),
        "pushstate_element_content_starttag_callback" => {
            (&[NameTag], Op::Push("start_tag", "element_content"))
        }
        "pushstate_operator_order_callback"
        | "pushstate_operator_map_callback"
        | "pushstate_operator_root_validate"
        | "pushstate_operator_root_construct_callback" => (KWP, Op::RootPush("operator")),
        "pushstate_operator_root_validate_withmode" => {
            (&[Keyword, Whitespace, Keyword], Op::RootPush("operator"))
        }
        "pushstate_operator_processing_instruction_callback" => {
            (&[StringDoc], Op::Push("processing_instruction", "operator"))
        }
        "pushstate_element_content_processing_instruction_callback" => (
            &[StringDoc],
            Op::Push("processing_instruction", "element_content"),
        ),
        "pushstate_element_content_cdata_section_callback" => {
            (&[StringDoc], Op::Push("cdata_section", "element_content"))
        }
        "pushstate_operator_cdata_section_callback" => {
            (&[StringDoc], Op::Push("cdata_section", "operator"))
        }
        "pushstate_element_content_xmlcomment_callback" => {
            (&[StringDoc], Op::Push("xml_comment", "element_content"))
        }
        "pushstate_operator_xmlcomment_callback" => {
            (&[StringDoc], Op::Push("xml_comment", "operator"))
        }
        "pushstate_kindtest_callback" => (KWP, Op::Push("kindtest", "kindtest")),
        "pushstate_operator_kindtestforpi_callback" => (KWP, Op::Push("kindtestforpi", "operator")),
        "pushstate_operator_kindtest_callback" => (KWP, Op::Push("kindtest", "operator")),
        "pushstate_occurrenceindicator_kindtest_callback" => (
            &[NameTag, Whitespace, Punctuation],
            Op::Push("kindtest", "occurrenceindicator"),
        ),
        "pushstate_operator_starttag_callback" => (&[NameTag], Op::Push("start_tag", "operator")),
        "pushstate_operator_root_callback" => (&[Punctuation], Op::RootPush("operator")),
        "pushstate_root_callback" => (&[Punctuation], Op::PushRoot),
        _ => return None,
    })
}

/// Pushes the groups with their types, and plain text where they leave
/// gaps up to `end`.
fn groups(c: &mut Call<'_, '_>, tokens: &[Token], end: usize) {
    let Some((mut at, _)) = span(c.s, 0) else {
        return;
    };
    for (i, &token) in tokens.iter().enumerate() {
        if let Some((a, e)) = span(c.s, i + 1)
            && a >= at
        {
            if a > at {
                c.cx.push(Token::Text, c.base + at, c.base + a);
            }
            c.cx.push(token, c.base + a, c.base + e);
            at = e;
        }
    }
    if at < end {
        c.cx.push(Token::Text, c.base + at, c.base + end);
    }
}

/// Runs the callback of this spec.
fn run(c: &mut Call<'_, '_>, tokens: &[Token], op: Op) {
    let Some((_, end)) = span(c.s, 0) else {
        return;
    };
    let state = |c: &Call<'_, '_>, name: &str| c.g.state(name).unwrap_or(0);
    let root = state(c, "root");
    let mut parse = if let Shared::XQuery(ctx) = &mut *c.ctx {
        std::mem::take(&mut ctx.parse)
    } else {
        Vec::new()
    };
    let mut to = end;
    if matches!(op, Op::PopKindTest) {
        // `)` (group 1), and after a type, an occurrence indicator
        // (group 2) and then an operator.
        let (g1_end, g2) = (span(c.s, 1).map_or(end, |(_, e)| e), span(c.s, 2));
        if let Some((a, e)) = span(c.s, 1) {
            c.cx.push(Token::Punctuation, c.base + a, c.base + e);
        }
        to = g1_end;
        match parse.pop() {
            Some(next) if next == state(c, "occurrenceindicator") => {
                if let Some((a, e)) = g2
                    && c.t
                        .get(a..e)
                        .is_some_and(|g| g.starts_with(['?', '*', '+']))
                {
                    c.cx.push(Token::Punctuation, c.base + a, c.base + e);
                    to = end;
                }
                c.stack.push(state(c, "operator"));
            }
            Some(next) => c.stack.push(next),
            None => {}
        }
    } else {
        groups(c, tokens, end);
        match op {
            Op::Root => *c.stack = vec![root],
            Op::RootPush(back) => {
                *c.stack = vec![root];
                parse.push(state(c, back));
            }
            Op::Push(next, back) => {
                parse.push(state(c, back));
                c.stack.push(state(c, next));
            }
            Op::PushRoot => {
                if let Some(current) = c.stack.pop() {
                    parse.push(current);
                }
                *c.stack = vec![root];
            }
            Op::PopTag | Op::PopComment => {
                if let Some(back) = parse.pop() {
                    c.stack.push(back);
                }
            }
            Op::Pop => {
                if parse.is_empty() {
                    c.stack.pop();
                    if c.stack.is_empty() {
                        *c.stack = vec![root];
                    }
                } else if c.stack.len() > 1 {
                    if let Some(back) = parse.pop() {
                        c.stack.push(back);
                    }
                } else {
                    *c.stack = vec![root];
                }
            }
            Op::PopKindTest => {}
        }
    }
    if let Shared::XQuery(ctx) = &mut *c.ctx {
        ctx.parse = parse;
    }
    *c.pos = to;
}

/// The callback of this function's name (after `xquery::`): the callbacks
/// are the same code with other types and changes of the stacks.
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    spec(function)?;
    // Each callback finds its spec by the name of its function; a closure
    // cannot keep it, so each name has its own function.
    macro_rules! callbacks {
        ($($name:literal),* $(,)?) => {
            match function {
                $($name => Some(|c: &mut Call<'_, '_>| {
                    if let Some((tokens, op)) = spec($name) {
                        run(c, tokens, op);
                    }
                }),)*
                _ => None,
            }
        };
    }
    callbacks!(
        "punctuation_root_callback",
        "operator_root_callback",
        "popstate_tag_callback",
        "popstate_xmlcomment_callback",
        "popstate_kindtest_callback",
        "popstate_callback",
        "pushstate_element_content_starttag_callback",
        "pushstate_operator_order_callback",
        "pushstate_operator_map_callback",
        "pushstate_operator_root_validate",
        "pushstate_operator_root_construct_callback",
        "pushstate_operator_root_validate_withmode",
        "pushstate_operator_processing_instruction_callback",
        "pushstate_element_content_processing_instruction_callback",
        "pushstate_element_content_cdata_section_callback",
        "pushstate_operator_cdata_section_callback",
        "pushstate_element_content_xmlcomment_callback",
        "pushstate_operator_xmlcomment_callback",
        "pushstate_kindtest_callback",
        "pushstate_operator_kindtestforpi_callback",
        "pushstate_operator_kindtest_callback",
        "pushstate_occurrenceindicator_kindtest_callback",
        "pushstate_operator_starttag_callback",
        "pushstate_operator_root_callback",
        "pushstate_root_callback",
    )
}
