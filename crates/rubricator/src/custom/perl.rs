// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `Perl6Lexer` (Raku, an `ExtendedRegexLexer`):
//! quoting constructs and comments between brackets (which nest) or other
//! delimiters, and the braces of Raku code embedded in a token.

use super::Call;
use crate::Token;
use crate::engine::{self, span};

/// What the callbacks share (Pygments keeps it in the context as
/// `perl6_token_nesting_level`): how deep in braces the code embedded in a
/// token is.
#[derive(Default)]
pub(crate) struct Context {
    nesting: i64,
}

/// The match as plain text, the position after it.
fn text(c: &mut Call<'_, '_>) {
    if let Some((start, end)) = span(c.s, 0) {
        c.cx.push(Token::Text, c.base + start, c.base + end);
        *c.pos = end;
    }
}

/// Whether the state under the top of the stack is `token` (with more than
/// two states on it).
fn below_token(c: &Call<'_, '_>) -> bool {
    let n = c.stack.len();
    n > 2 && c.stack.get(n - 2).copied() == c.g.state("token")
}

/// `opening_brace_callback`: a brace; in code embedded in a token, one
/// level deeper.
pub(crate) fn opening_brace(c: &mut Call<'_, '_>) {
    text(c);
    if below_token(c)
        && let super::Context::Perl(ctx) = &mut *c.ctx
    {
        ctx.nesting += 1;
    }
}

/// `closing_brace_callback`: a brace; in code embedded in a token, one level
/// up, and back in the token at the level it started.
pub(crate) fn closing_brace(c: &mut Call<'_, '_>) {
    text(c);
    if below_token(c)
        && let super::Context::Perl(ctx) = &mut *c.ctx
    {
        ctx.nesting -= 1;
        if ctx.nesting == 0 {
            c.stack.pop();
        }
    }
}

/// `embedded_perl6_callback`: a brace that starts code in a token.
pub(crate) fn embedded(c: &mut Call<'_, '_>) {
    if let super::Context::Perl(ctx) = &mut *c.ctx {
        ctx.nesting = 1;
    }
    text(c);
    c.stack.push(c.g.state("root").unwrap_or(0));
}

/// `brackets_callback`: a construct from the match to the delimiter that
/// closes it (all one token of the type of argument 0): the closing bracket
/// of an opening one (`words[0]`, pairs of them), with brackets nesting,
/// else the delimiter again; with the adverb `:to`, a here-document up to a
/// line that is the text between the delimiters. The groups are those of
/// Pygments' rules: `adverbs` (if there are three), `delimiter` and
/// `first_char`. Its searches take from the budget (Pygments' can take
/// quadratic time).
pub(crate) fn brackets(c: &mut Call<'_, '_>) {
    let token = c.token(0);
    let t = c.t;
    let groups = (c.s.len() / 2).saturating_sub(1);
    let (adverbs, delimiter) = if groups >= 3 {
        (span(c.s, 1), span(c.s, 2))
    } else {
        (None, span(c.s, 1))
    };
    let (Some((start, _)), Some((open_start, open_end))) = (span(c.s, 0), delimiter) else {
        return;
    };
    let opening = t.get(open_start..open_end).unwrap_or_default();
    let n_chars = opening.chars().count();
    let closer = opening.chars().next().and_then(|first| closer(c, first));
    let mut fuel = std::mem::take(&mut c.cx.fuel);
    let mut end_pos = match closer {
        None => find(t, opening, open_end, &mut fuel).unwrap_or(t.len()),
        Some(closer) => {
            let closing: String = std::iter::repeat_n(closer, n_chars).collect();
            nested(t, opening, &closing, open_start, &mut fuel)
        }
    };
    if adverbs.is_some_and(|(a, e)| has_to(t.get(a..e).unwrap_or_default())) {
        let terminator = t.get(open_end..end_pos).unwrap_or_default();
        let rest = t.get(end_pos..).unwrap_or_default();
        end_pos = match heredoc_end(rest, terminator, &mut fuel) {
            Some(e) => end_pos + e,
            None => t.len(),
        };
    }
    c.cx.fuel = fuel;
    // Python adds the number of characters of the delimiter.
    let end = t
        .get(end_pos..)
        .and_then(|rest| rest.char_indices().nth(n_chars).map(|(i, _)| end_pos + i))
        .unwrap_or(t.len());
    c.cx.push(token, c.base + start, c.base + end);
    *c.pos = end;
}

/// The closing bracket of an opening one (`words[0]`: pairs of them, sorted).
fn closer(c: &Call<'_, '_>, open: char) -> Option<char> {
    let list = c.g.words.first()?.list();
    let i = list.partition_point(|e| e.chars().next().is_some_and(|f| f < open));
    let entry = list.get(i)?;
    let (o, close) = entry.split_once(' ')?;
    o.starts_with(open).then(|| close.chars().next())?
}

/// Python's `text.find(needle, from)`, the bytes it looks at taken from the
/// budget.
fn find(t: &str, needle: &str, from: usize, fuel: &mut usize) -> Option<usize> {
    let rest = t.get(from..)?;
    let found = rest.find(needle);
    *fuel = fuel.saturating_sub(found.map_or(rest.len(), |i| i + needle.len()));
    found.map(|i| from + i)
}

/// Where the brackets that open at `start` close (the end of the text if
/// they do not): the next closing or opening string after each, until as
/// many closed as opened. The next of each is looked for again only once
/// the search passes it, which keeps this linear.
fn nested(t: &str, opening: &str, closing: &str, start: usize, fuel: &mut usize) -> usize {
    let mut nesting = 1usize;
    let (mut search, mut skip) = (start, opening.len());
    // The next opening and closing strings from where they were looked for
    // (None: there is none).
    let mut next_open: Option<(usize, Option<usize>)> = None;
    let mut next_close: Option<(usize, Option<usize>)> = None;
    loop {
        let from = search + skip;
        let open = match next_open {
            Some((_, found)) if found.is_none_or(|o| o >= from) => found,
            _ => {
                let found = find(t, opening, from, fuel);
                next_open = Some((from, found));
                found
            }
        };
        let close = match next_close {
            Some((_, found)) if found.is_none_or(|o| o >= from) => found,
            _ => {
                let found = find(t, closing, from, fuel);
                next_close = Some((from, found));
                found
            }
        };
        let Some(close) = close else {
            return t.len();
        };
        match open {
            Some(open) if open < close => {
                nesting += 1;
                (search, skip) = (open, opening.len());
            }
            _ => {
                nesting -= 1;
                if nesting == 0 {
                    return close;
                }
                (search, skip) = (close, closing.len());
            }
        }
    }
}

/// Whether the adverbs have `:to` (Python's `re.search(r':to\b', adverbs)`).
fn has_to(adverbs: &str) -> bool {
    adverbs.match_indices(":to").any(|(i, m)| {
        let next = adverbs.get(i + m.len()..).and_then(|r| r.chars().next());
        !engine::word(next.map(u32::from), false)
    })
}

/// The end of the first line in `rest` that is the terminator between
/// space (Python's `re.search(r'^\s*' + re.escape(terminator) + r'\s*$',
/// rest, re.MULTILINE).end()`), its steps taken from the budget (none if it
/// runs out).
fn heredoc_end(rest: &str, terminator: &str, fuel: &mut usize) -> Option<usize> {
    let space_end = |from: usize| {
        rest.get(from..).map_or(from, |r| {
            from + r
                .char_indices()
                .find(|&(_, ch)| !super::is_space(ch))
                .map_or(r.len(), |(i, _)| i)
        })
    };
    let line_end = |p: usize| p >= rest.len() || rest.as_bytes().get(p) == Some(&b'\n');
    let mut line = Some(0);
    while let Some(p) = line {
        let space = space_end(p);
        // `\s*` as long as it can be, then shorter.
        let starts = rest.get(p..space).map_or(Vec::new(), |s| {
            s.char_indices()
                .map(|(i, _)| p + i)
                .chain([space])
                .collect::<Vec<_>>()
        });
        for &k in starts.iter().rev() {
            if *fuel == 0 {
                return None;
            }
            *fuel = fuel.saturating_sub(1 + terminator.len());
            if !rest.get(k..).is_some_and(|r| r.starts_with(terminator)) {
                continue;
            }
            let q = k + terminator.len();
            let after = space_end(q);
            let ends = rest.get(q..after).map_or(Vec::new(), |s| {
                s.char_indices()
                    .map(|(i, _)| q + i)
                    .chain([after])
                    .collect::<Vec<_>>()
            });
            if let Some(&j) = ends.iter().rev().find(|&&j| line_end(j)) {
                return Some(j);
            }
        }
        *fuel = fuel.saturating_sub(space - p + 1);
        line = rest
            .get(p..)
            .and_then(|r| r.find('\n'))
            .map(|i| p + i + 1)
            .filter(|&next| next <= rest.len());
    }
    None
}

/// The callback of this function's name (after `perl::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "brackets" => Some(f(brackets)),
        "closing_brace" => Some(f(closing_brace)),
        "embedded" => Some(f(embedded)),
        "opening_brace" => Some(f(opening_brace)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{has_to, heredoc_end, nested};

    #[test]
    fn brackets_nest() {
        let mut fuel = 1000;
        let t = "{a{b}c}d}";
        assert_eq!(nested(t, "{", "}", 0, &mut fuel), 6);
        assert_eq!(nested("{{a}}", "{{", "}}", 0, &mut fuel), 3);
        assert_eq!(nested("{a", "{", "}", 0, &mut fuel), 2);
    }

    #[test]
    fn here_documents_end_at_their_terminator() {
        let mut fuel = 1000;
        assert_eq!(heredoc_end("x\nEND\ny", "END", &mut fuel), Some(5));
        assert_eq!(heredoc_end("x\n  END  \ny", "END", &mut fuel), Some(9));
        assert_eq!(heredoc_end("x\nENDx\n", "END", &mut fuel), None);
        assert_eq!(heredoc_end("END", "END", &mut fuel), Some(3));
        let mut none = 0;
        assert_eq!(heredoc_end("END", "END", &mut none), None);
        assert!(has_to(":to") && has_to(":a:to ") && !has_to(":top"));
    }
}
