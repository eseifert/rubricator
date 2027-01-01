// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The lexers from their data: Pygments' `RegexLexer.get_tokens_unprocessed`
//! (and `ExtendedRegexLexer`'s) over the states of a [`Grammar`].

use crate::Token;
use crate::custom::{Call, Context, Filter};
use crate::data::{
    Action, Check, Gate, Grammar, Group, Groups, Kind, Lexer, Pattern, Push, Slots, Using,
};
use crate::engine::{self, Cx, NONE, Stage, span};

/// The most slots of groups a rule has without allocating.
const SLOTS: usize = 16;

/// Lexes `t` (at `base` in the code) with the grammar from the states of
/// `stack` on (from its start if it is empty, with the state the lexer's
/// options add), or with the rules its options give it in place of its own.
pub(crate) fn lex(g: &Grammar, t: &str, base: usize, stack: &[u16], cx: &mut Cx<'_>) {
    match g.variant(cx.options) {
        Some(variant) => lex_variant(g, variant, t, base, stack, cx),
        None => lex_rules(g, t, base, stack, cx),
    }
}

/// [`lex`] with the grammar's own rules.
fn lex_rules(g: &Grammar, t: &str, base: usize, stack: &[u16], cx: &mut Cx<'_>) {
    let mut stack = if stack.is_empty() {
        g.start_with(cx.options)
    } else {
        stack.to_vec()
    };
    let mut ctx = g.context.map_or(Context::None, |new| new(cx.options));
    // The grammar's filter of single tokens and changes of token types
    // apply to all its tokens, also those of the lexers it uses.
    let each = match g.filter {
        Some(Filter::Each(each, types, start)) => Some((each, types, start(cx.options))),
        _ => None,
    };
    let staged = each.is_some() || g.remaps.is_some();
    if staged {
        let words = cx.words_of(g);
        cx.enter(Stage {
            filter: each.map(|(each, types, _)| (each, types)),
            remaps: g.remaps.as_ref().map(|r| r.with(&words)),
            words,
            state: each.map_or(0, |(.., state)| state),
        });
    }
    match g.filter {
        // This filter gets all the tokens of the rules (and of the lexers
        // they use) at once, as the lexer's own `get_tokens_unprocessed`
        // does, and adds its own.
        Some(Filter::All(filter)) => {
            let tokens =
                cx.collect(|cx| run(g, t, base, &mut 0, t.len(), &mut stack, &mut ctx, cx));
            filter(cx, g, tokens);
        }
        _ => run(g, t, base, &mut 0, t.len(), &mut stack, &mut ctx, cx),
    }
    if staged {
        cx.leave();
    }
}

/// [`lex`] with the rules of `variant`, which the options give the lexer
/// of `g` in place of its own: the states of the stack by name.
#[cold]
fn lex_variant(
    g: &Grammar,
    variant: &Grammar,
    t: &str,
    base: usize,
    stack: &[u16],
    cx: &mut Cx<'_>,
) {
    let stack: Vec<u16> = stack
        .iter()
        .map(|&s| {
            g.states
                .get(usize::from(s))
                .and_then(|s| variant.state(&s.name))
                .unwrap_or(0)
        })
        .collect();
    // A variant's own variants are not followed.
    lex_rules(variant, t, base, &stack, cx);
}

/// The loop of `get_tokens_unprocessed` on a context: lexes `t` from `*at`
/// (which it moves) up to `end` (Python's `ctx.end`, where the text ends for
/// the rules) with the stack of states and the context, which callbacks may
/// call again.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::many_single_char_names)]
pub(crate) fn run(
    g: &Grammar,
    t: &str,
    base: usize,
    at: &mut usize,
    end: usize,
    stack: &mut Vec<u16>,
    ctx: &mut Context,
    cx: &mut Cx<'_>,
) {
    let b = t.as_bytes();
    let b = b.get(..end).unwrap_or(b);
    let newline = if g.extended {
        Token::Text
    } else {
        Token::Whitespace
    };
    let mut pos = *at;
    // Like Pygments, the rules are tried at the end of the text too, where
    // an empty match gives an empty token.
    'states: while let Some(state) = g.states.get(usize::from(engine::top(stack))) {
        loop {
            if cx.fuel == 0 {
                if pos < b.len() {
                    cx.push(Token::Text, base + pos, base + b.len());
                }
                break 'states;
            }
            if let Some((default, mask)) = state.shortcut
                && b.get(pos).is_none_or(|&c| c < 0x80 && mask >> c & 1 == 0)
                && let Some(action) = state.rules.get(usize::from(default))
            {
                // No other rule can match here: the default one (which only
                // changes the stack).
                cx.fuel = cx.fuel.saturating_sub(1);
                change_stack(action, b, pos, stack, cx);
                continue 'states;
            }
            let mut found = engine::run_dfa(g, &state.dfa, b, pos, &mut cx.fuel);
            // Most tokens are of rules that are no gates: these come first,
            // as going through the gates for each took up to a tenth of a
            // lexer's instructions.
            let mut token = state.tokens.get(usize::from(found.0));
            if !matches!(token, Some(Some(_))) && state.may_be_gate(found.0) {
                found = gate(g, &state.gates, found, b, pos, cx);
                token = state.checked_tokens.get(usize::from(found.0));
            }
            let (rule, end) = found;
            if let Some(&Some(token)) = token {
                cx.push(token, base + pos, base + end);
                pos = end;
                continue;
            }
            let Some(action) = state.rules.get(usize::from(rule)) else {
                if pos >= b.len() {
                    break 'states;
                }
                engine::no_match(b, base, &mut pos, stack, cx, newline);
                continue 'states;
            };
            let mut end = end;
            let mut here = Here {
                g,
                t,
                b,
                base,
                stack,
                ctx,
                cx,
            };
            here.act(action, pos, &mut end);
            change_stack(action, b, end, stack, cx);
            pos = end;
            continue 'states;
        }
    }
    *at = pos;
}

/// The rule of a state with gates that matches at `pos`, and the end of
/// its match, from what its automaton found: a gate (a rule) that it found
/// matches if its check says so (see [`Check`]), else the automaton of the
/// rules after it goes on.
fn gate(
    g: &Grammar,
    gates: &[Gate],
    mut found: (u16, usize),
    b: &[u8],
    pos: usize,
    cx: &mut Cx<'_>,
) -> (u16, usize) {
    for gate in gates {
        if found.0 != gate.rule {
            continue;
        }
        let end = match gate.check {
            Check::Long(_, most) if found.1.saturating_sub(pos) <= usize::from(most) => {
                Some(found.1)
            }
            Check::Prog(p) | Check::Long(p, _) => g
                .progs
                .get(usize::from(p))
                .and_then(|prog| engine::backtrack(g, prog, b, pos, cx)),
            Check::Words(w) => g
                .words
                .get(usize::from(w))
                .filter(|words| words.contains(b.get(pos..found.1).unwrap_or_default()))
                .map(|_| found.1),
        };
        if let Some(end) = end {
            return (gate.rule, end);
        }
        found = match gate.fallback {
            Some(f) => engine::offset(
                engine::run(g, f, b, pos, &mut cx.fuel),
                gate.rule.saturating_add(1),
            ),
            None => (NONE, pos),
        };
    }
    found
}

/// Pops and pushes of a rule whose match ends at `end`.
fn change_stack(action: &Action, b: &[u8], end: usize, stack: &mut Vec<u16>, cx: &mut Cx<'_>) {
    if let Some(n) = action.pop {
        engine::pop(stack, n);
    }
    for push in &action.push {
        match *push {
            Push::Pop => engine::pop_one(stack),
            Push::PushTop => engine::push_top(stack),
            Push::State(s) => stack.push(s),
            Push::Unless(s, mask) => {
                // The state's default rule would pop it again at once.
                if b.get(end).is_some_and(|&c| c >= 0x80 || mask >> c & 1 == 1) {
                    stack.push(s);
                } else {
                    cx.fuel = cx.fuel.saturating_sub(1);
                }
            }
        }
    }
}

/// What the actions of a rule work on.
struct Here<'a, 'o> {
    g: &'a Grammar,
    t: &'a str,
    b: &'a [u8],
    base: usize,
    stack: &'a mut Vec<u16>,
    ctx: &'a mut Context,
    cx: &'a mut Cx<'o>,
}

impl Here<'_, '_> {
    /// The tokens of a rule's match from `pos` to `*end` (which callbacks of
    /// an `ExtendedRegexLexer` may move).
    fn act(&mut self, action: &Action, pos: usize, end: &mut usize) {
        match &action.kind {
            Kind::Nothing => {}
            Kind::Token(token) => self.cx.push(*token, self.base + pos, self.base + *end),
            Kind::Using(using) => self.using(using, pos, *end),
            Kind::Groups(groups, list) => {
                let mut store = [usize::MAX; SLOTS];
                let mut heap = Vec::new();
                let s = slots(&mut store, &mut heap, groups.slots);
                if !self.groups(groups, pos, *end, s) {
                    self.plain(pos, *end);
                    return;
                }
                for (i, group) in list.iter().enumerate() {
                    self.group(group, s, i + 1);
                }
            }
            Kind::Callback(callback, groups, args) => {
                let mut store = [usize::MAX; SLOTS];
                let mut heap = Vec::new();
                let s = slots(&mut store, &mut heap, groups.slots);
                if !self.groups(groups, pos, *end, s) {
                    self.plain(pos, *end);
                    return;
                }
                if let [s0, s1, ..] = s {
                    (*s0, *s1) = (pos, *end);
                }
                // The callback moves the position itself (or not), in an
                // `ExtendedRegexLexer`.
                let mut p = pos;
                callback(&mut Call {
                    g: self.g,
                    cx: self.cx,
                    t: self.t,
                    base: self.base,
                    s,
                    pos: &mut p,
                    stack: self.stack,
                    ctx: self.ctx,
                    args,
                });
                if self.g.extended {
                    *end = p;
                }
            }
        }
    }

    /// The match as plain text, where its groups are not found: the
    /// automaton found the match, so only a budget used up stops the
    /// matcher of the groups, and the rest of the text is plain then too.
    /// Without it, the text of the match would be missing from the tokens.
    fn plain(&mut self, pos: usize, end: usize) {
        self.cx
            .out
            .push(Token::Text, self.base + pos, self.base + end);
    }

    /// The groups of a match into `s`, false if the program finds none.
    // Inlined into `run`, as other code in the crate can tip the compiler
    // against it (YAML then took 7% more instructions); a hint alone
    // did not do.
    #[allow(
        clippy::inline_always,
        reason = "measured: a plain hint is not followed"
    )]
    #[inline(always)]
    fn groups(&mut self, groups: &Groups, pos: usize, end: usize, s: &mut [usize]) -> bool {
        match &groups.find {
            Slots::Marks => {
                self.cx.marks(s);
                true
            }
            Slots::Layout(pieces) => {
                engine::layout(&self.g.sets, pieces, self.b, (pos, end), s);
                true
            }
            Slots::Captures(p) => {
                self.g.progs.get(usize::from(*p)).is_some_and(|prog| {
                    engine::captures(self.g, prog, self.b, pos, end, self.cx, s)
                })
            }
        }
    }

    /// What `bygroups` does with group `i`.
    fn group(&mut self, group: &Group, s: &[usize], i: usize) {
        match group {
            Group::Skip => {}
            Group::Token(token) => {
                if let Some((a, e)) = span(s, i)
                    && a < e
                {
                    self.cx.push(*token, self.base + a, self.base + e);
                }
            }
            Group::Using(using) => {
                if let Some((a, e)) = span(s, i) {
                    self.using(using, a, e);
                }
            }
            Group::Callback(callback, args) => {
                // As `bygroups` calls it: with the group as the match.
                if let Some((a, e)) = span(s, i) {
                    let mut p = a;
                    callback(&mut Call {
                        g: self.g,
                        cx: self.cx,
                        t: self.t,
                        base: self.base,
                        s: &[a, e],
                        pos: &mut p,
                        stack: self.stack,
                        ctx: self.ctx,
                        args,
                    });
                }
            }
        }
    }

    fn using(&mut self, using: &Using, start: usize, end: usize) {
        match using.lexer {
            Lexer::This => {
                self.cx
                    .using_grammar(self.g, self.t, self.base, (start, end), &using.stack);
            }
            Lexer::Other(info) => {
                self.cx
                    .using(info, self.t, self.base, (start, end), &using.stack);
            }
        }
    }
}

/// `n` slots, all `usize::MAX`: in `store` if there is room.
fn slots<'s>(store: &'s mut [usize; SLOTS], heap: &'s mut Vec<usize>, n: usize) -> &'s mut [usize] {
    if n <= SLOTS {
        store.get_mut(..n).unwrap_or_default()
    } else {
        heap.resize(n, usize::MAX);
        heap
    }
}

/// The end of the match of pattern `p` at `pos` ([`pattern`] without its
/// groups).
#[inline]
pub(crate) fn pattern_end(
    g: &Grammar,
    p: &Pattern,
    b: &[u8],
    pos: usize,
    cx: &mut Cx<'_>,
) -> Option<usize> {
    let (rule, end) = engine::run(g, p.dfa, b, pos, &mut cx.fuel);
    if rule == NONE {
        return None;
    }
    match p.prog {
        Some(prog) => engine::backtrack(g, g.progs.get(usize::from(prog))?, b, pos, cx),
        None => Some(end),
    }
}

/// Pattern `p` of a lexer's Python code at `pos`, as `re.match` matches it:
/// the end of the match, its groups in `out` (group i in `out[2 * i]` and
/// `out[2 * i + 1]`).
pub(crate) fn pattern(
    g: &Grammar,
    p: &Pattern,
    b: &[u8],
    pos: usize,
    cx: &mut Cx<'_>,
    out: &mut [usize],
) -> Option<usize> {
    let end = pattern_end(g, p, b, pos, cx)?;
    let mut store = [usize::MAX; SLOTS];
    let mut heap = Vec::new();
    let s = slots(&mut store, &mut heap, p.groups.slots);
    let mut here_stack = Vec::new();
    let mut ctx = Context::None;
    let mut here = Here {
        g,
        t: "",
        b,
        base: 0,
        stack: &mut here_stack,
        ctx: &mut ctx,
        cx,
    };
    if here.groups(&p.groups, pos, end, s) {
        if let [s0, s1, ..] = s {
            (*s0, *s1) = (pos, end);
        }
        for (o, v) in out.iter_mut().zip(s.iter()) {
            *o = *v;
        }
    }
    Some(end)
}
