// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' lexers of sessions, which are Python code, not rules: shell
//! sessions (`BashSessionLexer`) and Python console sessions
//! (`PythonConsoleLexer`, a `DelegatingLexer`).

#[cfg(feature = "pycon")]
use std::ops::Range;

use crate::Token;
#[cfg(feature = "pycon")]
use crate::engine::LexFn;
use crate::engine::{Cx, Spliced};

/// `ShellSessionBaseLexer.get_tokens_unprocessed` of `BashSessionLexer`:
/// per line, a prompt (after a virtual environment, if any) and a command,
/// a continuation of a command (after a line that ends in a backslash),
/// or output. The commands (with the prompts in between) go to the bash
/// lexer whenever output follows. A line without a line end (at the end of
/// the text) is left out, as Pygments leaves it out.
#[cfg(feature = "console")]
pub(crate) fn console(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::engine::span;
    use crate::generated::bash;
    use crate::generated::console::{PS1_SLOTS, VENV_SLOTS, ps1, venv};

    let b = t.as_bytes();
    let mut code = Spliced::default();
    let mut continuation = false;
    let mut start = 0;
    while let Some(i) = t.get(start..).and_then(|rest| rest.find('\n')) {
        let end = start + i + 1;
        let mut from = start;
        let mut s = [usize::MAX; VENV_SLOTS];
        if let Some(e) = venv(b.get(start..end).unwrap_or_default(), 0, cx, &mut s) {
            if let Some((a, e)) = span(&s, 1) {
                code.insert(Token::GenericPromptVirtualEnv, start + a, start + e);
            }
            if let Some((a, e)) = span(&s, 2)
                && a < e
            {
                code.insert(Token::Text, start + a, start + e);
            }
            from = start + e;
        }
        let rest = b.get(from..end).unwrap_or_default();
        let mut s = [usize::MAX; PS1_SLOTS];
        if ps1(rest, 0, cx, &mut s).is_some() {
            if let Some((a, e)) = span(&s, 1) {
                code.insert(Token::GenericPrompt, from + a, from + e);
            }
            if let Some((a, e)) = span(&s, 2) {
                code.push(t, from + a, from + e);
            }
            continuation = code.code.ends_with("\\\n");
        } else if continuation {
            if rest.starts_with(b"> ") {
                code.insert(Token::GenericPrompt, from, from + 2);
                code.push(t, from + 2, end);
            } else {
                code.push(t, from, end);
            }
            continuation = code.code.ends_with("\\\n");
        } else {
            if code.has_insertions() {
                super::splice_into(cx, base, &code, bash::lex);
            }
            cx.out.push(Token::GenericOutput, base + from, base + end);
            code = Spliced::default();
        }
        start = end;
    }
    if code.has_insertions() {
        super::splice_into(cx, base, &code, bash::lex);
    }
}

/// `DelegatingLexer.get_tokens_unprocessed`: the tokens of `needle` (in
/// `t`) go together to `root`, the others in between, as they are.
#[cfg(feature = "pycon")]
fn delegate(
    cx: &mut Cx<'_>,
    t: &str,
    tokens: Vec<(Token, Range<usize>)>,
    needle: Token,
    root: LexFn,
) -> Vec<(Token, Range<usize>)> {
    let mut code = Spliced::default();
    for (token, range) in tokens {
        if token == needle {
            code.push(t, range.start, range.end);
        } else {
            code.insert(token, range.start, range.end);
        }
    }
    super::splice(cx, &code, root)
}

/// `PythonConsoleLexer`: the code of the session (`Other.Code`, after
/// `>>>` and `...`) goes to the Python lexer, the tracebacks
/// (`Other.Traceback`) to the traceback lexer.
#[cfg(feature = "pycon")]
pub(crate) fn pycon(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{pycon_base, pytb, python};

    let Some(session) = cx.tokens_of(pycon_base::lex, t) else {
        cx.out.push(Token::Text, base, base + t.len());
        return;
    };
    let code = delegate(cx, t, session, Token::OtherCode, python::lex);
    for (token, range) in delegate(cx, t, code, Token::OtherTraceback, pytb::lex) {
        cx.out.push(token, base + range.start, base + range.end);
    }
}
