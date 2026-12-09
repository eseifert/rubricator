// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `JsonLexer`, which is written in Python, not as rules: one
//! pass over the characters. Strings (and the space and comments after
//! them) wait in a queue until what follows tells whether they are keys
//! (before a `:`) or values.

use crate::Token;
use crate::engine::Cx;

/// What the lexer is in the middle of.
#[derive(Clone, Copy, PartialEq, Eq)]
enum In {
    Nothing,
    /// A string; in an escape (`\`), or in the four digits of `\u` (how
    /// many are left).
    String {
        escape: bool,
        unicode: u8,
    },
    Whitespace,
    Constant,
    /// A number, a float once it has one of `.eE+`.
    Number {
        float: bool,
    },
    Punctuation,
    CommentSingle,
    /// A multiline comment, after a `*` if so.
    CommentMultiline {
        star: bool,
    },
    /// After a `/`.
    Slash,
}

fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\n' | '\r' | '\t')
}

fn is_integer(c: char) -> bool {
    c == '-' || c.is_ascii_digit()
}

fn is_float(c: char) -> bool {
    matches!(c, '.' | 'e' | 'E' | '+')
}

fn is_constant(c: char) -> bool {
    "truefalsenull".contains(c)
}

fn is_punctuation(c: char) -> bool {
    matches!(c, '{' | '}' | '[' | ']' | ',')
}

struct Lexer<'c, 'o> {
    cx: &'c mut Cx<'o>,
    base: usize,
    queue: Vec<(Token, usize, usize)>,
}

impl Lexer<'_, '_> {
    fn emit(&mut self, token: Token, start: usize, end: usize) {
        self.cx.out.push(token, self.base + start, self.base + end);
    }

    /// Adds the token to the queue if it is not empty, else emits it.
    fn emit_or_queue(&mut self, token: Token, start: usize, end: usize) {
        if self.queue.is_empty() {
            self.emit(token, start, end);
        } else {
            self.queue.push((token, start, end));
        }
    }

    /// Emits the queue, its strings as keys if so.
    fn flush(&mut self, keys: bool) {
        for (token, start, end) in std::mem::take(&mut self.queue) {
            let token = if keys && token == Token::StringDouble {
                Token::NameTag
            } else {
                token
            };
            self.emit(token, start, end);
        }
    }
}

impl Lexer<'_, '_> {
    /// Goes on with what the lexer is in the middle of (since `start`) at
    /// `c` (from `stop` to `next`): the state after `c` if `c` is part of
    /// it, or None if `c` starts something else (what came before is then
    /// emitted or queued).
    fn go_on(&mut self, state: In, c: char, start: usize, stop: usize, next: usize) -> Option<In> {
        match state {
            In::String { escape, unicode } => Some(if unicode > 0 {
                if c.is_ascii_hexdigit() {
                    In::String {
                        escape: unicode > 1,
                        unicode: unicode - 1,
                    }
                } else {
                    // Python takes this character as it is, even `"`.
                    In::String {
                        escape: false,
                        unicode: 0,
                    }
                }
            } else if escape {
                In::String {
                    escape: c == 'u',
                    unicode: if c == 'u' { 4 } else { 0 },
                }
            } else if c == '\\' {
                In::String {
                    escape: true,
                    unicode: 0,
                }
            } else if c == '"' {
                self.queue.push((Token::StringDouble, start, next));
                In::Nothing
            } else {
                state
            }),
            In::Whitespace if is_whitespace(c) => Some(state),
            In::Whitespace => {
                self.emit_or_queue(Token::Whitespace, start, stop);
                None
            }
            In::Constant if is_constant(c) => Some(state),
            In::Constant => {
                self.emit(Token::KeywordConstant, start, stop);
                None
            }
            In::Number { .. } if is_integer(c) => Some(state),
            In::Number { .. } if is_float(c) => Some(In::Number { float: true }),
            In::Number { float } => {
                let token = if float {
                    Token::NumberFloat
                } else {
                    Token::NumberInteger
                };
                self.emit(token, start, stop);
                None
            }
            In::Punctuation if is_punctuation(c) => Some(state),
            In::Punctuation => {
                self.emit(Token::Punctuation, start, stop);
                None
            }
            In::CommentSingle if c != '\n' => Some(state),
            In::CommentSingle => {
                self.emit_or_queue(Token::CommentSingle, start, stop);
                None
            }
            In::CommentMultiline { star } => Some(if c == '*' {
                In::CommentMultiline { star: true }
            } else if star && c == '/' {
                self.emit_or_queue(Token::CommentMultiline, start, next);
                In::Nothing
            } else {
                In::CommentMultiline { star: false }
            }),
            In::Slash if c == '/' => Some(In::CommentSingle),
            In::Slash if c == '*' => Some(In::CommentMultiline { star: false }),
            In::Slash => {
                self.flush(false);
                self.emit(Token::Error, start, stop);
                None
            }
            In::Nothing => None,
        }
    }

    /// The state after `c` (from `start` to `next`), which starts something.
    fn begin(&mut self, c: char, start: usize, next: usize) -> In {
        if c == '"' {
            In::String {
                escape: false,
                unicode: 0,
            }
        } else if is_whitespace(c) {
            In::Whitespace
        } else if matches!(c, 'f' | 'n' | 't') {
            self.flush(false);
            In::Constant
        } else if is_integer(c) {
            self.flush(false);
            In::Number { float: false }
        } else if c == ':' {
            self.flush(true);
            In::Punctuation
        } else if is_punctuation(c) {
            self.flush(false);
            In::Punctuation
        } else if c == '/' {
            In::Slash
        } else {
            self.flush(false);
            self.emit(Token::Error, start, next);
            In::Nothing
        }
    }
}

/// Lexes `t` (at `base` in the code), as `JsonLexer.get_tokens_unprocessed`.
pub(crate) fn lex(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    let mut lexer = Lexer {
        cx,
        base,
        queue: Vec::new(),
    };
    let mut state = In::Nothing;
    let mut start = 0;
    for (stop, c) in t.char_indices() {
        let next = stop + c.len_utf8();
        if let Some(after) = lexer.go_on(state, c, start, stop, next) {
            state = after;
            continue;
        }
        start = stop;
        state = lexer.begin(c, start, next);
    }
    // What is left.
    lexer.flush(false);
    let token = match state {
        In::String { .. } | In::CommentMultiline { .. } | In::Slash => Token::Error,
        In::Number { float: true } => Token::NumberFloat,
        In::Number { float: false } => Token::NumberInteger,
        In::Constant => Token::KeywordConstant,
        In::Whitespace => Token::Whitespace,
        In::Punctuation => Token::Punctuation,
        In::CommentSingle => Token::CommentSingle,
        In::Nothing => return,
    };
    lexer.emit(token, start, t.len());
}
