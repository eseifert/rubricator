// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `TNTLexer` (Typographic Number Theory), which is Python code,
//! not rules: a recursive descent over formulas, rules and line references,
//! line by line, with Python's failures (`IndexError` past the end of the
//! text, `AssertionError` where the syntax does not fit, `RecursionError`)
//! deciding what is an error. Its data has the lexer's patterns (`rules`,
//! `linenos`, `comment`) and sets of characters (as lists of words).

use crate::Token;
use crate::data::Grammar;
use crate::engine::Cx;
use crate::generated::TNT_DATA;

/// The most nested calls of the descent, as Python's limit of recursion
/// allows them (996 through `pygments.lex`; a few more or less elsewhere).
const MAX_DEPTH: usize = 996;

/// Why a step fails, as Python's exceptions.
enum Fail {
    /// `IndexError`: past the end of the text.
    Index,
    /// `AssertionError`: the syntax does not fit.
    Assert,
    /// `RecursionError`.
    Recursion,
}

type Step = Result<usize, Fail>;

/// A match of a pattern: where it ends, and its groups 1 and 2 (in
/// characters).
type Match = (usize, [Option<(usize, usize)>; 2]);

/// The sets of characters, by the order of the lists of words in the data.
#[derive(Clone, Copy)]
enum Set {
    Logic,
    Negators,
    Numbers,
    Operators,
    Primes,
    Quantifiers,
    Variables,
    Whitespace,
}

struct Tnt<'a, 'o> {
    g: &'a Grammar,
    cx: &'a mut Cx<'o>,
    t: &'a str,
    /// The text's characters (Python indexes them), and where each starts.
    chars: Vec<char>,
    bytes: Vec<usize>,
    /// The tokens so far (`self.cur`): type, first and last character.
    cur: Vec<(Token, usize, usize)>,
    depth: usize,
}

impl Tnt<'_, '_> {
    fn at(&self, i: usize) -> Result<char, Fail> {
        self.chars.get(i).copied().ok_or(Fail::Index)
    }

    fn is(&self, set: Set, c: char) -> bool {
        let mut buf = [0; 4];
        self.g
            .words
            .get(set as usize)
            .is_some_and(|w| w.contains(c.encode_utf8(&mut buf).as_bytes()))
    }

    fn push(&mut self, token: Token, start: usize, end: usize) {
        self.cur.push((token, start, end));
    }

    /// Pattern `name` at character `start`: the character its match ends at,
    /// and its groups' bounds in characters.
    fn pattern(&mut self, name: &str, start: usize) -> Option<Match> {
        let mut slots = [usize::MAX; 6];
        let b = self.t.as_bytes();
        let from = self.bytes.get(start).copied()?;
        let p = self.g.pattern(name)?;
        let end = crate::interp::pattern(self.g, p, b, from, self.cx, &mut slots)?;
        let char_of = |byte: usize| self.bytes.partition_point(|&x| x < byte);
        let group =
            |i: usize| crate::engine::span(&slots, i).map(|(a, e)| (char_of(a), char_of(e)));
        Some((char_of(end), [group(1), group(2)]))
    }

    /// Enters a call of the descent, as Python's stack of frames does.
    fn enter(&mut self) -> Result<(), Fail> {
        if self.depth >= MAX_DEPTH {
            return Err(Fail::Recursion);
        }
        self.depth += 1;
        Ok(())
    }

    /// `whitespace`: space from `start` (required if `required`).
    fn whitespace(&mut self, start: usize, required: bool) -> Step {
        let mut end = start;
        while let Some(&c) = self.chars.get(end) {
            if !self.is(Set::Whitespace, c) {
                break;
            }
            end += 1;
        }
        if required && end == start {
            return Err(Fail::Assert);
        }
        if end != start {
            self.push(Token::Text, start, end);
        }
        Ok(end)
    }

    fn variable(&mut self, start: usize) -> Step {
        self.enter()?;
        let result = self.variable_in(start);
        self.depth -= 1;
        result
    }

    fn variable_in(&mut self, start: usize) -> Step {
        if !self.is(Set::Variables, self.at(start)?) {
            return Err(Fail::Assert);
        }
        let mut end = start + 1;
        while self.is(Set::Primes, self.at(end)?) {
            end += 1;
        }
        self.push(Token::NameVariable, start, end);
        Ok(end)
    }

    fn term(&mut self, start: usize) -> Step {
        self.enter()?;
        let result = self.term_in(start);
        self.depth -= 1;
        result
    }

    fn term_in(&mut self, start: usize) -> Step {
        let c = self.at(start)?;
        if c == 'S' {
            let mut end = start + 1;
            while self.at(end)? == 'S' {
                end += 1;
            }
            self.push(Token::NumberInteger, start, end);
            return self.term(end);
        }
        if c == '0' {
            self.push(Token::NumberInteger, start, start + 1);
            return Ok(start + 1);
        }
        if self.is(Set::Variables, c) {
            return self.variable(start);
        }
        if c == '(' {
            self.push(Token::Punctuation, start, start + 1);
            let start = self.term(start + 1)?;
            if !self.is(Set::Operators, self.at(start)?) {
                return Err(Fail::Assert);
            }
            self.push(Token::Operator, start, start + 1);
            let start = self.term(start + 1)?;
            if self.at(start)? != ')' {
                return Err(Fail::Assert);
            }
            self.push(Token::Punctuation, start, start + 1);
            return Ok(start + 1);
        }
        Err(Fail::Assert)
    }

    fn formula(&mut self, start: usize) -> Step {
        self.enter()?;
        let result = self.formula_in(start);
        self.depth -= 1;
        result
    }

    fn formula_in(&mut self, start: usize) -> Step {
        let c = self.at(start)?;
        if self.is(Set::Negators, c) {
            let mut end = start + 1;
            while self.is(Set::Negators, self.at(end)?) {
                end += 1;
            }
            self.push(Token::Operator, start, end);
            return self.formula(end);
        }
        if self.is(Set::Quantifiers, c) {
            self.push(Token::KeywordDeclaration, start, start + 1);
            let start = self.variable(start + 1)?;
            if self.at(start)? != ':' {
                return Err(Fail::Assert);
            }
            self.push(Token::Punctuation, start, start + 1);
            return self.formula(start + 1);
        }
        if c == '<' {
            self.push(Token::Punctuation, start, start + 1);
            let start = self.formula(start + 1)?;
            if !self.is(Set::Logic, self.at(start)?) {
                return Err(Fail::Assert);
            }
            self.push(Token::Operator, start, start + 1);
            let start = self.formula(start + 1)?;
            if self.at(start)? != '>' {
                return Err(Fail::Assert);
            }
            self.push(Token::Punctuation, start, start + 1);
            return Ok(start + 1);
        }
        let start = self.term(start)?;
        if self.at(start)? != '=' {
            return Err(Fail::Assert);
        }
        self.push(Token::Operator, start, start + 1);
        self.term(start + 1)
    }

    /// `rule`: the name of a rule, with the number in it (of `carry over`
    /// or `axiom`).
    fn rule(&mut self, start: usize) -> Step {
        let Some((end, groups)) = self.pattern("rules", start) else {
            return Err(Fail::Assert);
        };
        // The first group that took part, by its start.
        let mut taken: Vec<(usize, usize)> = groups.into_iter().flatten().collect();
        taken.sort_unstable();
        match taken.first() {
            Some(&(a, e)) => {
                self.push(Token::Keyword, start, a);
                self.push(Token::NumberInteger, a, e);
                if e != end {
                    self.push(Token::Keyword, e, end);
                }
            }
            None => self.push(Token::Keyword, start, end),
        }
        Ok(end)
    }

    /// `lineno`: a reference to lines (`(` up to the first digit, the
    /// numbers, `)`).
    fn lineno(&mut self, start: usize) -> Step {
        let mut end = start;
        while !self.is(Set::Numbers, self.at(end)?) {
            end += 1;
        }
        // The search for a digit may cross many lines, again on each line
        // (Pygments takes quadratic time there): it takes from the budget.
        self.cx.fuel = self.cx.fuel.saturating_sub(end - start);
        self.push(Token::Punctuation, start, start + 1);
        self.push(Token::Text, start + 1, end);
        let Some((m_end, _)) = self.pattern("linenos", end) else {
            return Err(Fail::Assert);
        };
        if self.at(m_end)? != ')' {
            return Err(Fail::Assert);
        }
        self.push(Token::NumberInteger, end, m_end);
        self.push(Token::Punctuation, m_end, m_end + 1);
        Ok(m_end + 1)
    }

    /// `error_till_line_end`: an error up to the line end, and the space
    /// after it.
    fn error_till_line_end(&mut self, start: usize) -> usize {
        let mut end = start;
        while self.chars.get(end).is_some_and(|&c| c != '\n') {
            end += 1;
        }
        if end != start {
            self.push(Token::Error, start, end);
        }
        self.whitespace(end, false).unwrap_or(end)
    }

    /// One pass of the loop of `get_tokens_unprocessed`, from `start` and
    /// `end`, which it moves (as Python's variables, also when it fails);
    /// `orig` is the number of tokens to go back to if it fails past the
    /// end of the text.
    fn pass(
        &mut self,
        start: &mut usize,
        end: &mut usize,
        orig: &mut Option<usize>,
    ) -> Result<(), Fail> {
        while self.is(Set::Numbers, self.at(*end)?) {
            *end += 1;
        }
        if *end != *start {
            self.push(Token::NumberInteger, *start, *end);
            *orig = Some(self.cur.len());
            if let Ok(e) = self.whitespace(*end, true) {
                (*start, *end) = (e, e);
            } else {
                self.cur.truncate(orig.unwrap_or(0));
                let e = self.error_till_line_end(*end);
                (*start, *end) = (e, e);
                return Ok(());
            }
        }
        if let Some((m_end, _)) = self.pattern("comment", *start) {
            self.push(Token::Comment, *start, m_end);
            let e = self.error_till_line_end(m_end);
            (*start, *end) = (e, e);
            return Ok(());
        }
        if matches!(self.at(*start)?, '[' | ']') {
            self.push(Token::Keyword, *start, *start + 1);
            *start += 1;
            *end += 1;
        } else {
            *orig = Some(self.cur.len());
            match self.formula(*start) {
                Ok(e) => (*start, *end) = (e, e),
                Err(Fail::Index) => return Err(Fail::Index),
                Err(_) => {
                    self.cur.truncate(orig.unwrap_or(0));
                    while !self.is(Set::Whitespace, self.at(*end)?) {
                        *end += 1;
                    }
                    self.push(Token::Error, *start, *end);
                    *start = *end;
                }
            }
        }
        *orig = Some(self.cur.len());
        if let Ok(e) = self.whitespace(*end, true) {
            (*start, *end) = (e, e);
        } else {
            self.cur.truncate(orig.unwrap_or(0));
            let e = self.error_till_line_end(*start);
            (*start, *end) = (e, e);
            return Ok(());
        }
        *orig = Some(self.cur.len());
        match self.rule(*start) {
            Ok(e) => (*start, *end) = (e, e),
            Err(Fail::Index) => return Err(Fail::Index),
            Err(_) => {
                self.cur.truncate(orig.unwrap_or(0));
                let e = self.error_till_line_end(*start);
                (*start, *end) = (e, e);
                return Ok(());
            }
        }
        let e = self.whitespace(*end, false).unwrap_or(*end);
        (*start, *end) = (e, e);
        if self.at(*start)? == '(' {
            *orig = Some(self.cur.len());
            match self.lineno(*start) {
                Ok(e) => (*start, *end) = (e, e),
                Err(Fail::Index) => return Err(Fail::Index),
                Err(_) => {
                    self.cur.truncate(orig.unwrap_or(0));
                    let e = self.error_till_line_end(*start);
                    (*start, *end) = (e, e);
                    return Ok(());
                }
            }
            let e = self.whitespace(*start, false).unwrap_or(*start);
            (*start, *end) = (e, e);
        }
        Ok(())
    }
}

/// `TNTLexer.get_tokens_unprocessed`. Where Pygments' loop would go round
/// forever (failing past the end of the text without moving on), the rest
/// is an error. The tokens go out in the order of the text; text that no
/// token covers is plain text.
pub(crate) fn lex(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    let Some(g) = TNT_DATA.grammar() else {
        cx.push(Token::Text, base, base + t.len());
        return;
    };
    let chars: Vec<char> = t.chars().collect();
    let mut bytes: Vec<usize> = t.char_indices().map(|(i, _)| i).collect();
    bytes.push(t.len());
    let mut tnt = Tnt {
        g,
        cx,
        t,
        chars,
        bytes,
        cur: Vec::new(),
        depth: 0,
    };
    let first = tnt.whitespace(0, false).unwrap_or(0);
    let (mut start, mut end) = (first, first);
    let mut orig = None;
    while start <= end && end < tnt.chars.len() {
        let before = (start, end, tnt.cur.len());
        tnt.cx.fuel = tnt.cx.fuel.saturating_sub(1);
        if tnt.pass(&mut start, &mut end, &mut orig).is_err() {
            if let Some(orig) = orig {
                tnt.cur.truncate(orig);
            }
            tnt.error_till_line_end(start);
            if (start, end) == (before.0, before.1) {
                // Pygments would fail the same way again, forever.
                let len = tnt.chars.len();
                tnt.cur.truncate(before.2);
                tnt.push(Token::Error, start, len);
                break;
            }
        }
        if tnt.cx.fuel == 0 {
            break;
        }
    }
    emit(&mut tnt, base);
}

/// Pushes the tokens in the order of the text: plain text where none
/// covers it (where the budget ran out), and once where Pygments repeats
/// tokens (after a failure past the end of the text, it goes on before
/// tokens it has given).
fn emit(tnt: &mut Tnt<'_, '_>, base: usize) {
    let byte = |i: usize| tnt.bytes.get(i).copied().unwrap_or(tnt.t.len());
    let mut at = 0;
    let cur = std::mem::take(&mut tnt.cur);
    for (token, start, end) in cur {
        let (start, end) = (byte(start), byte(end));
        if end < at || (end == at && start < end) {
            continue;
        }
        let start = start.max(at);
        if start > at {
            tnt.cx.push(Token::Text, base + at, base + start);
        }
        tnt.cx.push(token, base + start, base + end);
        at = end;
    }
    if at < tnt.t.len() {
        tnt.cx.push(Token::Text, base + at, base + tnt.t.len());
    }
}
