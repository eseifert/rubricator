// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' literate lexers (`LiterateLexer`: Haskell, Agda, Cryptol,
//! Idris), which are Python code, not rules: the code goes to the base
//! lexer, the rest goes in between, as comments before the code of each
//! line (Bird style, `>`), or as TeX outside `\begin{code}` and
//! `\end{code}` (LaTeX style).

use super::{is_space, splice_into};
use crate::Token;
use crate::engine::{Cx, Info, Spliced};

/// The lines of `t` as `line_re` (`.*?\n`) finds them, and the text after
/// the last line end (which Pygments leaves out: only without the option
/// `ensurenl` is there any) as a line.
fn lines(t: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut start = 0;
    std::iter::from_fn(move || {
        let rest = t.get(start..).filter(|rest| !rest.is_empty())?;
        let end = rest.find('\n').map_or(t.len(), |i| start + i + 1);
        let line = (start, end);
        start = end;
        Some(line)
    })
}

/// Puts the TeX lexer's tokens of `t[start..end]`, lexed alone, in between
/// the code.
fn tex(cx: &mut Cx<'_>, t: &str, (start, end): (usize, usize), code: &mut Spliced) {
    let text = t.get(start..end).unwrap_or_default();
    match cx.tokens_of(&crate::generated::TEX, text, &[]) {
        Some(tokens) => {
            for (token, range) in tokens.ranges() {
                code.insert(token, start + range.start, start + range.end);
            }
        }
        None => code.insert(Token::Text, start, end),
    }
}

/// `LiterateLexer.get_tokens_unprocessed` with `inner` as the base lexer,
/// in LaTeX style if `latex` (else as the text starts: with `%` or `\`, or
/// nothing but space).
fn literate(t: &str, base: usize, cx: &mut Cx<'_>, inner: &'static Info, latex: bool) {
    let first = t.trim_start_matches(is_space).chars().next();
    let latex = latex || first.is_none_or(|c| c == '%' || c == '\\');
    let mut code = Spliced::default();
    if latex {
        let mut in_code = false;
        // Where the TeX that waits starts, and where the last line ends.
        let (mut from, mut last) = (0, 0);
        for (start, end) in lines(t) {
            let line = t
                .get(start..end)
                .unwrap_or_default()
                .trim_start_matches(is_space);
            if in_code {
                if line.starts_with("\\end{code}") {
                    in_code = false;
                    from = start;
                } else {
                    code.push(t, start, end);
                }
            } else if line.starts_with("\\begin{code}") {
                in_code = true;
                tex(cx, t, (from, end), &mut code);
                from = end;
            }
            last = end;
        }
        let rest = if in_code { (last, last) } else { (from, last) };
        tex(cx, t, rest, &mut code);
    } else {
        for (start, end) in lines(t) {
            let line = t.get(start..end).unwrap_or_default();
            match line.strip_prefix('>') {
                // `(>[ \t]*)(.*\n)`: the `>` and the space after it.
                Some(rest) => {
                    let prompt = 1 + rest.len() - rest.trim_start_matches([' ', '\t']).len();
                    code.insert(Token::CommentSpecial, start, start + prompt);
                    code.push(t, start + prompt, end);
                }
                None => code.insert(Token::Text, start, end),
            }
        }
    }
    splice_into(cx, base, &code, inner, &[]);
}

/// `LiterateHaskellLexer`.
pub(crate) fn haskell(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    literate(t, base, cx, &crate::generated::HASKELL, false);
}

/// `LiterateAgdaLexer`, always in LaTeX style.
pub(crate) fn agda(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    literate(t, base, cx, &crate::generated::AGDA, true);
}

/// `LiterateCryptolLexer`.
pub(crate) fn cryptol(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    literate(t, base, cx, &crate::generated::CRYPTOL, false);
}

/// `LiterateIdrisLexer`.
pub(crate) fn idris(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    literate(t, base, cx, &crate::generated::IDRIS, false);
}
