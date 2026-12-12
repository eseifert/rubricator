// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' lexers of sessions, which are Python code, not rules: shell
//! sessions (`BashSessionLexer`) and Python console sessions
//! (`PythonConsoleLexer`, a `DelegatingLexer`).

use crate::Token;
use crate::engine::Cx;

/// `ShellSessionBaseLexer.get_tokens_unprocessed` of `BashSessionLexer`:
/// per line, a prompt (after a virtual environment, if any) and a command,
/// a continuation of a command (after a line that ends in a backslash),
/// or output. The commands (with the prompts in between) go to the bash
/// lexer whenever output follows. A line without a line end (at the end of
/// the text) is left out, as Pygments leaves it out.
#[cfg(feature = "console")]
pub(crate) fn console(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::engine::{Spliced, span};
    use crate::generated::{BASH, CONSOLE_DATA};

    let b = t.as_bytes();
    let mut code = Spliced::default();
    let mut continuation = false;
    let mut start = 0;
    while let Some(i) = t.get(start..).and_then(|rest| rest.find('\n')) {
        let end = start + i + 1;
        let mut from = start;
        let mut s = [usize::MAX; 8];
        let line = b.get(start..end).unwrap_or_default();
        if let Some(e) = super::pattern(&CONSOLE_DATA, "venv", line, 0, cx, &mut s) {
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
        let mut s = [usize::MAX; 8];
        if super::pattern(&CONSOLE_DATA, "ps1", rest, 0, cx, &mut s).is_some() {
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
                super::splice_into(cx, base, &code, &BASH);
            }
            cx.push(Token::GenericOutput, base + from, base + end);
            code = Spliced::default();
        }
        start = end;
    }
    if code.has_insertions() {
        super::splice_into(cx, base, &code, &BASH);
    }
}

/// `PythonConsoleLexer`: the code of the session (`Other.Code`, after
/// `>>>` and `...`) goes to the Python lexer, the tracebacks
/// (`Other.Traceback`) to the traceback lexer.
#[cfg(feature = "pycon")]
pub(crate) fn pycon(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{PYCON_BASE, PYTB, PYTHON};

    let Some(session) = cx.tokens_of(&PYCON_BASE, t, &[0]) else {
        cx.push(Token::Text, base, base + t.len());
        return;
    };
    let code = super::delegated(cx, t, &session, Token::OtherCode, &PYTHON);
    drop(session);
    let tokens = super::delegated(cx, t, &code, Token::OtherTraceback, &PYTB);
    drop(code);
    for (token, range) in tokens.ranges() {
        cx.push(token, base + range.start, base + range.end);
    }
}
