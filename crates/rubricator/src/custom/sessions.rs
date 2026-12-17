// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' lexers of sessions, which are Python code, not rules: shell
//! sessions (`ShellSessionBaseLexer`), Python console sessions
//! (`PythonConsoleLexer`, a `DelegatingLexer`) and the consoles of other
//! languages. Each goes through the lines of a session: the code after its
//! prompts goes together to the language's lexer whenever output follows,
//! with the prompts put back in between (Pygments' `do_insertions`).
//!
//! Where Pygments yields a prompt without code (R's `>` alone on a line, a
//! Julia help prompt while code is pending) after the output that follows
//! it, these give the tokens in the order of the text.

use crate::Token;
use crate::engine::Cx;
// The sessions of Algebra's and Julia's lexers split lines as `splitlines`
// does, the others as Pygments' `line_re`.
#[cfg(any(
    feature = "console",
    feature = "lexers-dylan",
    feature = "lexers-erlang",
    feature = "lexers-javascript",
    feature = "lexers-matlab",
    feature = "lexers-php",
    feature = "lexers-r",
    feature = "lexers-ruby",
    feature = "lexers-shell",
    feature = "lexers-sql"
))]
use super::lines;
#[cfg(any(
    feature = "console",
    feature = "lexers-algebra",
    feature = "lexers-dylan",
    feature = "lexers-erlang",
    feature = "lexers-javascript",
    feature = "lexers-julia",
    feature = "lexers-matlab",
    feature = "lexers-php",
    feature = "lexers-r",
    feature = "lexers-ruby",
    feature = "lexers-shell",
    feature = "lexers-sql"
))]
use crate::engine::{Info, Spliced};

/// A session: its text, and the code (with the prompts to put in between)
/// that waits for the inner lexer.
#[cfg(any(
    feature = "console",
    feature = "lexers-algebra",
    feature = "lexers-dylan",
    feature = "lexers-erlang",
    feature = "lexers-javascript",
    feature = "lexers-julia",
    feature = "lexers-matlab",
    feature = "lexers-php",
    feature = "lexers-r",
    feature = "lexers-ruby",
    feature = "lexers-shell",
    feature = "lexers-sql"
))]
struct Session<'a, 'o> {
    cx: &'a mut Cx<'o>,
    t: &'a str,
    base: usize,
    inner: &'static Info,
    /// The stack the inner lexer starts with (empty: its start).
    stack: Vec<u16>,
    code: Spliced,
}

#[cfg(any(
    feature = "console",
    feature = "lexers-algebra",
    feature = "lexers-dylan",
    feature = "lexers-erlang",
    feature = "lexers-javascript",
    feature = "lexers-julia",
    feature = "lexers-matlab",
    feature = "lexers-php",
    feature = "lexers-r",
    feature = "lexers-ruby",
    feature = "lexers-shell",
    feature = "lexers-sql"
))]
impl<'a, 'o> Session<'a, 'o> {
    fn new(cx: &'a mut Cx<'o>, t: &'a str, base: usize, inner: &'static Info) -> Self {
        Session {
            cx,
            t,
            base,
            inner,
            stack: Vec::new(),
            code: Spliced::default(),
        }
    }

    /// The text of `start..end`.
    fn text(&self, start: usize, end: usize) -> &'a str {
        self.t.get(start..end).unwrap_or_default()
    }

    /// Puts the token (`start..end` of the text) at the end of the code.
    fn insert(&mut self, token: Token, start: usize, end: usize) {
        self.code.insert(token, start, end);
    }

    /// Adds `start..end` of the text to the code.
    fn code(&mut self, start: usize, end: usize) {
        self.code.push(self.t, start, end);
    }

    /// Whether code or prompts wait.
    fn pending(&self) -> bool {
        self.code.has_insertions() || !self.code.code.is_empty()
    }

    /// Lexes the code that waits, with its prompts.
    fn flush(&mut self) {
        if self.pending() {
            super::splice_into(self.cx, self.base, &self.code, self.inner, &self.stack);
        }
        self.code = Spliced::default();
    }

    /// A token of the text that is no code (output): after the code before
    /// it.
    fn token(&mut self, token: Token, start: usize, end: usize) {
        self.flush();
        self.cx.push(token, self.base + start, self.base + end);
    }
}

/// The length in bytes of the first `n` characters of `s` (all of it if it
/// has fewer), as Python slices `s[:n]`.
#[cfg(feature = "lexers-r")]
fn chars(s: &str, n: usize) -> usize {
    s.char_indices().nth(n).map_or(s.len(), |(i, _)| i)
}

/// `ShellSessionBaseLexer.get_tokens_unprocessed`: per line, a prompt
/// (after a virtual environment, if any) and a command, a continuation of
/// a command (after a line that ends in a backslash, maybe after the
/// continuation prompt `ps2`), with `bare_continuation` a line after that
/// prompt, or output. Its data has the patterns of the virtual environment
/// and the prompt, and the continuation prompt.
#[cfg(any(feature = "console", feature = "lexers-shell"))]
fn shell(
    t: &str,
    base: usize,
    cx: &mut Cx<'_>,
    data: &'static crate::data::Data,
    inner: &'static Info,
    bare_continuation: bool,
) {
    use crate::engine::span;

    let ps2 = data
        .grammar()
        .and_then(|g| g.words.first())
        .and_then(|w| w.list().first())
        .map_or("", String::as_str)
        .as_bytes();
    let b = t.as_bytes();
    let mut s = Session::new(cx, t, base, inner);
    let mut continuation = false;
    for (start, end) in lines(t, 0, t.len()) {
        let mut from = start;
        let mut slots = [usize::MAX; 8];
        let line = b.get(start..end).unwrap_or_default();
        if let Some(e) = super::pattern(data, "venv", line, 0, s.cx, &mut slots) {
            if let Some((a, e)) = span(&slots, 1) {
                s.insert(Token::GenericPromptVirtualEnv, start + a, start + e);
            }
            if let Some((a, e)) = span(&slots, 2)
                && a < e
            {
                s.insert(Token::Text, start + a, start + e);
            }
            from = start + e;
        }
        let rest = b.get(from..end).unwrap_or_default();
        let mut slots = [usize::MAX; 8];
        if super::pattern(data, "ps1", rest, 0, s.cx, &mut slots).is_some() {
            if let Some((a, e)) = span(&slots, 1) {
                s.insert(Token::GenericPrompt, from + a, from + e);
            }
            if let Some((a, e)) = span(&slots, 2) {
                s.code(from + a, from + e);
            }
            continuation = s.code.code.ends_with("\\\n");
        } else if continuation {
            if !ps2.is_empty() && rest.starts_with(ps2) {
                s.insert(Token::GenericPrompt, from, from + ps2.len());
                s.code(from + ps2.len(), end);
            } else {
                s.code(from, end);
            }
            continuation = s.code.code.ends_with("\\\n");
        } else if bare_continuation && !ps2.is_empty() && rest.starts_with(ps2) {
            s.insert(Token::GenericPrompt, from, from + ps2.len());
            s.code(from + ps2.len(), end);
        } else {
            // The virtual environment goes with the code before.
            s.flush();
            s.token(Token::GenericOutput, from, end);
        }
    }
    s.flush();
}

/// `BashSessionLexer`: shell sessions with commands for the bash lexer.
#[cfg(feature = "console")]
pub(crate) fn console(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{BASH, CONSOLE_DATA};
    shell(t, base, cx, &CONSOLE_DATA, &BASH, false);
}

/// `MSDOSSessionLexer`: shell sessions with commands for the Batch lexer.
#[cfg(feature = "lexers-shell")]
pub(crate) fn doscon(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{BATCH, DOSCON_DATA};
    shell(t, base, cx, &DOSCON_DATA, &BATCH, false);
}

/// `TcshSessionLexer`: shell sessions with commands for the tcsh lexer.
#[cfg(feature = "lexers-shell")]
pub(crate) fn tcshcon(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{TCSH, TCSHCON_DATA};
    shell(t, base, cx, &TCSHCON_DATA, &TCSH, false);
}

/// `PowerShellSessionLexer`: shell sessions with commands for the
/// PowerShell lexer, whose continuation prompts need no backslash.
#[cfg(feature = "lexers-shell")]
pub(crate) fn pwsh_session(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{POWERSHELL, PWSH_SESSION_DATA};
    shell(t, base, cx, &PWSH_SESSION_DATA, &POWERSHELL, true);
}

/// A session whose prompts a pattern of its data (`prompt`) matches; the
/// other lines are output, as `output` gives their type (from the line).
#[cfg(any(
    feature = "lexers-dylan",
    feature = "lexers-erlang",
    feature = "lexers-ruby",
    feature = "lexers-sql"
))]
fn prompted(
    s: &mut Session<'_, '_>,
    data: &'static crate::data::Data,
    output: impl Fn(&str) -> Token,
) {
    let b = s.t.as_bytes();
    for (start, end) in lines(s.t, 0, s.t.len()) {
        let line = b.get(start..end).unwrap_or_default();
        if let Some(e) = super::pattern(data, "prompt", line, 0, s.cx, &mut []) {
            s.insert(Token::GenericPrompt, start, start + e);
            s.code(start + e, end);
        } else {
            let token = output(s.text(start, end));
            s.token(token, start, end);
        }
    }
    s.flush();
}

/// `RubyConsoleLexer`: irb's prompts with code for the Ruby lexer.
#[cfg(feature = "lexers-ruby")]
pub(crate) fn rbcon(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{RBCON_DATA, RUBY};
    prompted(&mut Session::new(cx, t, base, &RUBY), &RBCON_DATA, |_| {
        Token::GenericOutput
    });
}

/// `ErlangShellLexer`: prompts with code for the Erlang lexer; output, and
/// tracebacks (lines that start with `*`).
#[cfg(feature = "lexers-erlang")]
pub(crate) fn erl(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{ERL_DATA, ERLANG};
    prompted(&mut Session::new(cx, t, base, &ERLANG), &ERL_DATA, |line| {
        if line.starts_with('*') {
            Token::GenericTraceback
        } else {
            Token::GenericOutput
        }
    });
}

/// `DylanConsoleLexer`: prompts (`?`) with code for the Dylan lexer.
#[cfg(feature = "lexers-dylan")]
pub(crate) fn dylan_console(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{DYLAN, DYLAN_CONSOLE_DATA};
    prompted(
        &mut Session::new(cx, t, base, &DYLAN),
        &DYLAN_CONSOLE_DATA,
        |_| Token::GenericOutput,
    );
}

/// `SqliteConsoleLexer`: prompts (`sqlite>`, `   ...>`, then a space) with
/// code for the SQL lexer; output, and errors (`SQL error: `).
#[cfg(feature = "lexers-sql")]
pub(crate) fn sqlite3(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{SQL, SQLITE3_DATA};
    let mut s = Session::new(cx, t, base, &SQL);
    let b = t.as_bytes();
    for (start, end) in lines(t, 0, t.len()) {
        let line = b.get(start..end).unwrap_or_default();
        if super::pattern(&SQLITE3_DATA, "prompt", line, 0, s.cx, &mut []).is_some() {
            // The prompt's seven characters, and the space after them.
            s.insert(Token::GenericPrompt, start, start + 7);
            s.insert(Token::Whitespace, start + 7, start + 8);
            s.code(start + 8, end);
        } else if line.starts_with(b"SQL error: ") {
            s.token(Token::GenericTraceback, start, end);
        } else {
            s.token(Token::GenericOutput, start, end);
        }
    }
    s.flush();
}

/// `re_prompt` of the psql console (`^(\S.*?)??[=\-\(\$\'\"][#>]`): the
/// length of the prompt at the start of a line, if it has one (the first
/// of `=-($'"` before a `#` or `>`, after a character other than space).
#[cfg(feature = "lexers-sql")]
fn psql_prompt(line: &str) -> Option<usize> {
    let first = line.chars().next().is_some_and(|c| !super::is_space(c));
    for (k, c) in line.char_indices() {
        if c == '\n' || (k > 0 && !first) {
            break;
        }
        if "=-($'\"".contains(c) && matches!(line.as_bytes().get(k + 1), Some(b'#' | b'>')) {
            return Some(k + 2);
        }
    }
    None
}

/// `re_message` of the psql console: the length of a message's level
/// (`ERROR:`, `LINE 3:`, ...) at the start of a line, if it has one.
#[cfg(feature = "lexers-sql")]
fn psql_message(line: &str) -> Option<usize> {
    if !line.ends_with('\n') {
        return None;
    }
    let levels = [
        "DEBUG", "INFO", "NOTICE", "WARNING", "ERROR", "FATAL", "HINT", "DETAIL", "CONTEXT",
    ];
    if let Some(level) = levels.iter().find(|l| line.starts_with(*l)) {
        return line
            .get(level.len()..)?
            .starts_with(':')
            .then_some(level.len() + 1);
    }
    let digits = line.strip_prefix("LINE ")?;
    let n = digits.bytes().take_while(u8::is_ascii_digit).count();
    (n > 0 && digits.get(n..)?.starts_with(':')).then_some(5 + n + 1)
}

/// What the psql console needs to know of a command's code so far, line by
/// line, to tell where it ends: as Pygments' `re_psql_command.match` (a
/// psql command, `\x`, alone on its line) and `re_end_command.search` (a
/// `;` followed by space only, or by a comment on the last line) on all of
/// the code after each line, which takes quadratic time.
#[cfg(feature = "lexers-sql")]
#[derive(Default)]
struct PsqlCommand {
    /// The last character of the code other than space.
    last: Option<char>,
    /// The lines with characters other than space, and whether the first
    /// of them is a psql command.
    lines: usize,
    psql: bool,
}

#[cfg(feature = "lexers-sql")]
impl PsqlCommand {
    /// Adds a line of code (with its line end); whether the command ends.
    fn add(&mut self, line: &str) -> bool {
        let mut comment_after_end = false;
        for (i, c) in line.char_indices() {
            if self.last == Some(';') && line.get(i..).is_some_and(|r| r.starts_with("--")) {
                comment_after_end = true;
            }
            if !super::is_space(c) {
                self.last = Some(c);
            }
        }
        let content = line.trim_start_matches(super::is_space);
        if !content.trim_end_matches(super::is_space).is_empty() {
            self.lines += 1;
            // A backslash and at least one character other than the line
            // end after it (space before the line end will do).
            self.psql = self.lines == 1
                && content
                    .strip_prefix('\\')
                    .and_then(|r| r.chars().next())
                    .is_some_and(|c| c != '\n');
        }
        (self.lines == 1 && self.psql) || comment_after_end || self.last == Some(';')
    }
}

/// `PostgresConsoleLexer`: commands (after psql's prompts, up to their
/// end) for the psql lexer, or a shell command line (`$`, as the first
/// line of a command) for the shell session lexer; then the output up to
/// the next prompt, with messages (`ERROR:`, ...), errors from the first
/// error on.
#[cfg(feature = "lexers-sql")]
pub(crate) fn psql(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{CONSOLE, PSQL_REGEX};
    let mut s = Session::new(cx, t, base, &PSQL_REGEX);
    let mut lines = lines(t, 0, t.len()).peekable();
    loop {
        let mut command = PsqlCommand::default();
        for (start, end) in lines.by_ref() {
            let line = s.text(start, end);
            if line.starts_with('$') && s.code.code.is_empty() {
                s.cx.using(&CONSOLE, t, base, (start, end), &[]);
                break;
            }
            let code = psql_prompt(line).map_or(start, |n| start + n);
            if code > start {
                s.insert(Token::GenericPrompt, start, code);
            }
            s.code(code, end);
            if command.add(s.text(code, end)) {
                break;
            }
        }
        s.flush();
        let mut token = Token::GenericOutput;
        loop {
            let Some(&(start, end)) = lines.peek() else {
                return;
            };
            let line = s.text(start, end);
            if psql_prompt(line).is_some() {
                break;
            }
            lines.next();
            match psql_message(line) {
                Some(n) => {
                    if line.starts_with("ERROR") || line.starts_with("FATAL") {
                        token = Token::GenericError;
                    }
                    s.cx.push(Token::GenericStrong, base + start, base + start + n);
                    s.cx.push(token, base + start + n, base + end);
                }
                None => s.cx.push(token, base + start, base + end),
            }
        }
    }
}

/// `ElixirConsoleLexer`: prompts with code for the Elixir lexer; errors
/// (lines that start with `** `, which go in between the code, and the
/// output after them), and output.
#[cfg(feature = "lexers-erlang")]
pub(crate) fn iex(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{ELIXIR, IEX_DATA};
    let mut s = Session::new(cx, t, base, &ELIXIR);
    let b = t.as_bytes();
    let mut error = false;
    for (start, end) in lines(t, 0, t.len()) {
        let line = b.get(start..end).unwrap_or_default();
        if line.starts_with(b"** ") {
            error = true;
            // The line without its line end, which goes to the code (a
            // last line may have none).
            let body = end - usize::from(line.ends_with(b"\n"));
            s.insert(Token::GenericError, start, body);
            s.code(body, end);
        } else if let Some(e) = super::pattern(&IEX_DATA, "prompt", line, 0, s.cx, &mut []) {
            error = false;
            s.insert(Token::GenericPrompt, start, start + e);
            s.code(start + e, end);
        } else if error {
            s.token(Token::GenericError, start, end);
        } else {
            s.token(Token::GenericOutput, start, end);
        }
    }
    s.flush();
}

/// `RConsoleLexer`: lines that start with a prompt (`>`, `+`, its first
/// two characters) with code for the S lexer, and output.
#[cfg(feature = "lexers-r")]
pub(crate) fn rconsole(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::SPLUS;
    let mut s = Session::new(cx, t, base, &SPLUS);
    for (start, end) in lines(t, 0, t.len()) {
        let line = s.text(start, end);
        if line.starts_with(['>', '+']) {
            let prompt = start + chars(line, 2);
            s.insert(Token::GenericPrompt, start, prompt);
            s.code(prompt, end);
        } else {
            s.token(Token::GenericOutput, start, end);
        }
    }
    s.flush();
}

/// `NodeConsoleLexer`: prompts (`> `, and the dots of `...`) with code for
/// the JavaScript lexer; other lines are JavaScript too, each alone.
#[cfg(feature = "lexers-javascript")]
pub(crate) fn nodejsrepl(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::JAVASCRIPT;
    let mut s = Session::new(cx, t, base, &JAVASCRIPT);
    for (start, end) in lines(t, 0, t.len()) {
        let line = s.text(start, end);
        if line.starts_with("> ") {
            s.insert(Token::GenericPrompt, start, start + 1);
            s.insert(Token::Whitespace, start + 1, start + 2);
            s.code(start + 2, end);
        } else if line.starts_with("...") {
            let dots = line.len() - line.trim_start_matches('.').len();
            s.insert(Token::GenericPrompt, start, start + dots);
            s.code(start + dots, end);
        } else {
            s.flush();
            s.cx.using(&JAVASCRIPT, t, base, (start, end), &[]);
        }
    }
    s.flush();
}

/// `PsyshConsoleLexer`: prompts (`>>> `, `... `, or `...` alone) with code
/// for the PHP lexer, which starts in PHP code, and output.
#[cfg(feature = "lexers-php")]
pub(crate) fn psysh(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::PHP;
    let mut s = Session::new(cx, t, base, &PHP);
    // The option `startinline`.
    s.stack = PHP.states(&["root", "php"]);
    for (start, end) in lines(t, 0, t.len()) {
        let line = s.text(start, end);
        if line.starts_with(">>> ") || line.starts_with("... ") {
            s.insert(Token::GenericPrompt, start, start + 4);
            s.code(start + 4, end);
        } else if line.trim_end_matches(super::is_space) == "..." {
            s.insert(Token::GenericPrompt, start, start + 3);
            s.code(start + 3, end);
        } else {
            s.token(Token::GenericOutput, start, end);
        }
    }
    s.flush();
}

/// `MatlabSessionLexer`: prompts (`>> `, `>>`) with code for the MATLAB
/// lexer; errors (`???`, which go in between the code); after a line that
/// ends in `...`, a continuation, maybe after spaces as wide as the last
/// prompt or error, which are a prompt then; and output.
#[cfg(feature = "lexers-matlab")]
pub(crate) fn matlabsession(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::MATLAB;
    let mut s = Session::new(cx, t, base, &MATLAB);
    let mut continuation = false;
    // The length in characters of the last prompt or error put in between.
    let mut last = 0;
    for (start, end) in lines(t, 0, t.len()) {
        let line = s.text(start, end);
        if let Some(prompt) = [">> ", ">>"].into_iter().find(|p| line.starts_with(p)) {
            s.insert(Token::GenericPrompt, start, start + prompt.len());
            s.code(start + prompt.len(), end);
            last = prompt.len();
        } else if line.starts_with("???") {
            s.insert(Token::GenericTraceback, start, end);
            last = line.chars().count();
        } else if continuation && s.code.has_insertions() {
            if line.len() >= last && line.bytes().take(last).all(|c| c == b' ') {
                s.insert(Token::GenericPrompt, start, start + last);
                s.code(start + last, end);
            } else {
                s.code(start, end);
            }
        } else {
            s.token(Token::GenericOutput, start, end);
        }
        continuation = line.trim_matches(super::is_space).ends_with("...");
    }
    s.flush();
}

/// The consoles of Julia and GAP, which go through the lines as Python's
/// `splitlines` splits them: after a prompt (its length, given by `prompt`
/// for a line) code; before output, lines that start with spaces as wide
/// as `indent` are code after whitespace (Julia) or after a continuation
/// prompt `ps2` (GAP); errors (`error` starts them, and the output after
/// them is errors too); and output.
#[cfg(any(feature = "lexers-algebra", feature = "lexers-julia"))]
struct Console {
    prompt: fn(&str) -> Option<usize>,
    /// The start of a line of code after the prompt, and its token.
    more: (&'static str, Token),
    error: &'static str,
}

#[cfg(any(feature = "lexers-algebra", feature = "lexers-julia"))]
fn console_lines(s: &mut Session<'_, '_>, console: &Console, help: fn(&str) -> bool) {
    let (mut output, mut error) = (false, false);
    let mut start = 0;
    for end in crate::lines::ends(s.t) {
        let line = s.text(start, end);
        if let Some(n) = (console.prompt)(line) {
            s.insert(Token::GenericPrompt, start, start + n);
            s.code(start + n, end);
            output = false;
            error = false;
        } else if help(line) {
            // Julia's help and shell prompts, and the text after them.
            s.token(Token::GenericPrompt, start, start + 6);
            s.cx.push(Token::Text, s.base + start + 6, s.base + end);
            output = false;
            error = false;
        } else if !output && line.starts_with(console.more.0) {
            let n = console.more.0.len();
            s.insert(console.more.1, start, start + n);
            s.code(start + n, end);
        } else {
            error |= line.starts_with(console.error);
            let token = if error {
                Token::GenericError
            } else {
                Token::GenericOutput
            };
            s.token(token, start, end);
            output = true;
        }
        start = end;
    }
    s.flush();
}

/// `JuliaConsoleLexer`: prompts (`julia>`) with code for the Julia lexer,
/// continued after six spaces; help and shell prompts (`help?>`,
/// `shell>`) with text; errors (`ERROR: `) and output.
#[cfg(feature = "lexers-julia")]
pub(crate) fn jlcon(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::JULIA;
    let console = Console {
        prompt: |line| line.starts_with("julia>").then_some(6),
        more: ("      ", Token::Whitespace),
        error: "ERROR: ",
    };
    let help = |line: &str| line.starts_with("help?>") || line.starts_with("shell>");
    console_lines(&mut Session::new(cx, t, base, &JULIA), &console, help);
}

/// `GAPConsoleLexer`: prompts (`gap> `, `brk> `) with code for the GAP
/// lexer, continued after `> `; errors (`Error, `) and output.
#[cfg(feature = "lexers-algebra")]
pub(crate) fn gap_console(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::GAP;
    let console = Console {
        prompt: |line| (line.starts_with("gap> ") || line.starts_with("brk> ")).then_some(5),
        more: ("> ", Token::GenericPrompt),
        error: "Error, ",
    };
    console_lines(&mut Session::new(cx, t, base, &GAP), &console, |_| false);
}

/// `PythonConsoleLexer`: the code of the session (`Other.Code`, after
/// `>>>` and `...`) goes to the Python lexer, the tracebacks
/// (`Other.Traceback`) to the traceback lexer: Python 2's if the option
/// `python3` is off and they are built.
#[cfg(feature = "pycon")]
pub(crate) fn pycon(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    use crate::generated::{PYCON_BASE, PYTB, PYTHON};

    #[cfg(feature = "lexers-python")]
    let (python, traceback) = if cx.options.switch("python3", true) {
        (&PYTHON, &PYTB)
    } else {
        (&crate::generated::PYTHON2, &crate::generated::PY2TB)
    };
    #[cfg(not(feature = "lexers-python"))]
    let (python, traceback) = (&PYTHON, &PYTB);
    let Some(session) = cx.tokens_of(&PYCON_BASE, t, &[]) else {
        cx.push(Token::Text, base, base + t.len());
        return;
    };
    let code = super::delegated(cx, t, &session, Token::OtherCode, python);
    drop(session);
    let tokens = super::delegated(cx, t, &code, Token::OtherTraceback, traceback);
    drop(code);
    for (token, range) in tokens.ranges() {
        cx.push(token, base + range.start, base + range.end);
    }
}
