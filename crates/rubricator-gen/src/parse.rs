// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A parser of Python's regular expressions, as `re._parser` reads them
//! (`CPython` 3.14), into a syntax tree whose character sets already apply
//! the flags (ignoring case, `.` matching line ends, ASCII classes).
//!
//! Backreferences (`\\1`, `(?P=name)`) and conditional groups
//! (`(?(1)yes|no)`) are parsed, for rules that a backtracking matcher checks
//! (no finite automaton can match them). Not supported: atomic groups and
//! possessive repeats. `\N{...}` is not supported either (it needs
//! Unicode's names).

use crate::charset::{Category, CharSet};

/// Python's flags (`re.I`, `re.M`, `re.S`, `re.X`, `re.A`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct Flags {
    pub(crate) ignore_case: bool,
    pub(crate) multiline: bool,
    pub(crate) dotall: bool,
    pub(crate) verbose: bool,
    pub(crate) ascii: bool,
}

impl Flags {
    /// Sets the flag of `letter` (as in `(?i)`) to `on`.
    fn set(&mut self, letter: char, on: bool) -> Result<(), String> {
        match letter {
            'i' => self.ignore_case = on,
            'm' => self.multiline = on,
            's' => self.dotall = on,
            'x' => self.verbose = on,
            'a' => self.ascii = on,
            'u' => {}
            _ => return Err(format!("unsupported flag {letter:?}")),
        }
        Ok(())
    }

    pub(crate) fn from_letters(letters: &[String]) -> Result<Flags, String> {
        let mut flags = Flags::default();
        for letter in letters {
            let mut chars = letter.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => flags.set(c, true)?,
                _ => return Err(format!("bad flag {letter:?}")),
            }
        }
        Ok(flags)
    }
}

/// A zero-width assertion about the position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Assert {
    /// `\A`, and `^` without `re.M`.
    TextStart,
    /// `^` with `re.M`.
    LineStart,
    /// `\Z`.
    TextEnd,
    /// `$` without `re.M`: the end, or a line end that is the last character.
    TextEndOrFinalNewline,
    /// `$` with `re.M`.
    LineEnd,
    /// `\b` (`ascii`: with `re.A`).
    Boundary { ascii: bool },
    /// `\B`.
    NotBoundary { ascii: bool },
}

/// A node of the syntax tree.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Node {
    Empty,
    /// One character of the set.
    Set(CharSet),
    Concat(Vec<Node>),
    /// Alternatives, the first that matches preferred.
    Alt(Vec<Node>),
    Repeat {
        node: Box<Node>,
        min: u32,
        max: Option<u32>,
        greedy: bool,
    },
    /// A capturing group (numbered from 1).
    Group(u32, Box<Node>),
    Assert(Assert),
    /// A lookahead (`ahead`) or lookbehind, negated or not.
    Look {
        node: Box<Node>,
        ahead: bool,
        negate: bool,
    },
    /// Never matches (`(?!)`).
    Fail,
    /// What group `.0` matched (`\\1`, `(?P=name)`), ignoring case if
    /// `.1` (as Python compares the lowercase of each character).
    Backref(u32, bool),
    /// `yes` if the group has matched, else `no` (`(?(1)yes|no)`).
    Cond {
        group: u32,
        yes: Box<Node>,
        no: Box<Node>,
    },
}

/// A parsed regular expression.
#[derive(Debug, Clone)]
pub(crate) struct Regex {
    pub(crate) node: Node,
    /// The number of capturing groups.
    pub(crate) groups: u32,
}

/// Parses `pattern` as Python's `re.compile(pattern, flags)` would.
pub(crate) fn parse(pattern: &str, flags: Flags) -> Result<Regex, String> {
    let mut parser = Parser {
        chars: pattern.chars().collect(),
        pos: 0,
        groups: 0,
        names: Vec::new(),
    };
    let flags = parser.global_flags(flags)?;
    let node = parser.alternation(flags, 0)?;
    if parser.pos < parser.chars.len() {
        return Err(format!("unbalanced parenthesis at {}", parser.pos));
    }
    Ok(Regex {
        node,
        groups: parser.groups,
    })
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    groups: u32,
    /// The named groups.
    names: Vec<(String, u32)>,
}

/// What an escape outside a class stands for.
enum Escape {
    Char(u32),
    Set(CharSet),
    Assert(Assert),
    Backref(u32),
}

const WHITESPACE: &[char] = &[' ', '\t', '\n', '\r', '\u{b}', '\u{c}'];

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn error<T>(&self, message: &str) -> Result<T, String> {
        Err(format!("{message} at {}", self.pos))
    }

    /// Flags at the start of the pattern (`(?i)`) apply to all of it.
    fn global_flags(&mut self, mut flags: Flags) -> Result<Flags, String> {
        loop {
            let rest: String = self.chars.iter().skip(self.pos).take(2).collect();
            if rest != "(?" {
                return Ok(flags);
            }
            let mut end = self.pos + 2;
            while self.chars.get(end).is_some_and(|c| "aiLmsux".contains(*c)) {
                end += 1;
            }
            if end == self.pos + 2 || self.chars.get(end) != Some(&')') {
                return Ok(flags);
            }
            for i in self.pos + 2..end {
                if let Some(&c) = self.chars.get(i) {
                    flags.set(c, true)?;
                }
            }
            self.pos = end + 1;
        }
    }

    /// `a|b|c`, up to a `)` or the end.
    fn alternation(&mut self, flags: Flags, depth: usize) -> Result<Node, String> {
        if depth > 200 {
            return self.error("too deeply nested");
        }
        let mut alternatives = vec![self.concatenation(flags, depth)?];
        while self.eat('|') {
            alternatives.push(self.concatenation(flags, depth)?);
        }
        Ok(if alternatives.len() == 1 {
            alternatives.pop().unwrap_or(Node::Empty)
        } else {
            Node::Alt(alternatives)
        })
    }

    fn concatenation(&mut self, flags: Flags, depth: usize) -> Result<Node, String> {
        let mut items: Vec<Node> = Vec::new();
        // Whether the last item is a repeat (written as one, not in a group).
        let mut repeated = false;
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            self.pos += 1;
            if flags.verbose {
                if WHITESPACE.contains(&c) {
                    continue;
                }
                if c == '#' {
                    while let Some(c) = self.next() {
                        if c == '\n' {
                            break;
                        }
                    }
                    continue;
                }
            }
            let item = match c {
                '\\' => match self.escape(flags)? {
                    Escape::Char(c) => literal(c, flags),
                    Escape::Set(set) => Node::Set(set),
                    Escape::Assert(a) => Node::Assert(a),
                    Escape::Backref(group) => self.backref(group, flags)?,
                },
                '[' => self.class(flags)?,
                '.' => Node::Set(if flags.dotall {
                    CharSet::full()
                } else {
                    CharSet::single(u32::from('\n')).negate()
                }),
                '^' => Node::Assert(if flags.multiline {
                    Assert::LineStart
                } else {
                    Assert::TextStart
                }),
                '$' => Node::Assert(if flags.multiline {
                    Assert::LineEnd
                } else {
                    Assert::TextEndOrFinalNewline
                }),
                '(' => match self.group(flags, depth)? {
                    Some(node) => node,
                    None => continue,
                },
                '*' | '+' | '?' | '{' => {
                    let start = self.pos;
                    let Some((min, max)) = self.quantifier(c) else {
                        // `{` that does not start a repeat is itself.
                        self.pos = start;
                        repeated = false;
                        items.push(literal(u32::from('{'), flags));
                        continue;
                    };
                    let greedy = !self.eat('?');
                    if self.peek() == Some('+') {
                        return self.error("possessive repeats are not supported");
                    }
                    let Some(last) = items.pop() else {
                        return self.error("nothing to repeat");
                    };
                    if matches!(last, Node::Assert(_)) {
                        return self.error("nothing to repeat");
                    }
                    if repeated {
                        return self.error("multiple repeat");
                    }
                    repeated = true;
                    items.push(Node::Repeat {
                        node: Box::new(last),
                        min,
                        max,
                        greedy,
                    });
                    continue;
                }
                c => literal(u32::from(c), flags),
            };
            repeated = false;
            items.push(item);
        }
        Ok(match items.len() {
            0 => Node::Empty,
            1 => items.pop().unwrap_or(Node::Empty),
            _ => Node::Concat(items),
        })
    }

    /// The bounds of the repeat `c` starts; None for a `{` that is a
    /// literal (the position is then somewhere after it).
    fn quantifier(&mut self, c: char) -> Option<(u32, Option<u32>)> {
        match c {
            '*' => Some((0, None)),
            '+' => Some((1, None)),
            '?' => Some((0, Some(1))),
            _ => {
                if self.peek() == Some('}') {
                    return None;
                }
                let lo = self.digits();
                let hi = if self.eat(',') {
                    self.digits()
                } else {
                    lo.clone()
                };
                if !self.eat('}') {
                    return None;
                }
                let min = if lo.is_empty() { 0 } else { lo.parse().ok()? };
                let max = if hi.is_empty() {
                    None
                } else {
                    Some(hi.parse().ok()?)
                };
                Some((min, max))
            }
        }
    }

    fn digits(&mut self) -> String {
        let mut out = String::new();
        while let Some(c) = self.peek().filter(char::is_ascii_digit) {
            out.push(c);
            self.pos += 1;
        }
        out
    }

    /// After `(`: a group, a lookaround, flags or a comment (None).
    fn group(&mut self, flags: Flags, depth: usize) -> Result<Option<Node>, String> {
        let mut inner = flags;
        let mut capture = true;
        let mut look = None;
        let mut name = None;
        if self.eat('?') {
            match self.next() {
                Some('P') => {
                    if self.eat('<') {
                        name = Some(self.name('>')?);
                    } else if self.eat('=') {
                        let name = self.name(')')?;
                        let Some(&(_, group)) = self.names.iter().find(|(n, _)| *n == name) else {
                            return self.error("unknown group name");
                        };
                        return self.backref(group, flags).map(Some);
                    } else {
                        return self.error("unknown extension");
                    }
                }
                Some(':') => capture = false,
                Some('#') => {
                    while self.next().is_some_and(|c| c != ')') {}
                    return Ok(None);
                }
                Some('=') => look = Some((true, false)),
                Some('!') => look = Some((true, true)),
                Some('<') => match self.next() {
                    Some('=') => look = Some((false, false)),
                    Some('!') => look = Some((false, true)),
                    _ => return self.error("unknown extension"),
                },
                Some('(') => return self.conditional(inner, depth).map(Some),
                Some('>') => return self.error("atomic groups are not supported"),
                Some(c) if "aiLmsux-".contains(c) => {
                    capture = false;
                    let mut on = c != '-';
                    let mut c = c;
                    loop {
                        if c == '-' {
                            on = false;
                        } else {
                            inner.set(c, on)?;
                        }
                        match self.next() {
                            Some(':') => break,
                            Some(')') => return self.error("global flags not at the start"),
                            Some(next) if "aiLmsux-".contains(next) => c = next,
                            _ => return self.error("bad inline flags"),
                        }
                    }
                }
                _ => return self.error("unknown extension"),
            }
        }
        let index = if capture && look.is_none() {
            self.groups += 1;
            if let Some(name) = name {
                self.names.push((name, self.groups));
            }
            Some(self.groups)
        } else {
            None
        };
        let node = self.alternation(inner, depth + 1)?;
        if !self.eat(')') {
            return self.error("missing )");
        }
        Ok(Some(match (look, index) {
            (Some((_, true)), _) if node == Node::Empty => Node::Fail,
            (Some((ahead, negate)), _) => Node::Look {
                node: Box::new(node),
                ahead,
                negate,
            },
            (None, Some(index)) => Node::Group(index, Box::new(node)),
            (None, None) => node,
        }))
    }

    /// A conditional group after `(?(`: its group (by number or name), the
    /// pattern if the group matched and the pattern if not (empty if none).
    fn conditional(&mut self, flags: Flags, depth: usize) -> Result<Node, String> {
        let name = self.name(')')?;
        let group = if !name.is_empty() && name.chars().all(|c| c.is_ascii_digit()) {
            name.parse().unwrap_or(u32::MAX)
        } else {
            match self.names.iter().find(|(n, _)| *n == name) {
                Some(&(_, group)) => group,
                None => return self.error("unknown group name"),
            }
        };
        if group == 0 || group > self.groups {
            return self.error("invalid group reference");
        }
        let yes = self.concatenation(flags, depth + 1)?;
        let no = if self.eat('|') {
            self.concatenation(flags, depth + 1)?
        } else {
            Node::Empty
        };
        if self.peek() == Some('|') {
            return self.error("conditional backref with more than two branches");
        }
        if !self.eat(')') {
            return self.error("missing )");
        }
        Ok(Node::Cond {
            group,
            yes: Box::new(yes),
            no: Box::new(no),
        })
    }

    /// The name of a group, up to `end`.
    fn name(&mut self, end: char) -> Result<String, String> {
        let mut name = String::new();
        loop {
            match self.next() {
                Some(c) if c == end => return Ok(name),
                Some(c) => name.push(c),
                None => return self.error("missing end of group name"),
            }
        }
    }

    /// A backreference to a group that is closed.
    fn backref(&self, group: u32, flags: Flags) -> Result<Node, String> {
        if group == 0 || group > self.groups {
            return self.error("invalid group reference");
        }
        Ok(Node::Backref(group, flags.ignore_case))
    }

    /// After `\` outside a class.
    fn escape(&mut self, flags: Flags) -> Result<Escape, String> {
        let Some(c) = self.next() else {
            return self.error("bad escape (end of pattern)");
        };
        let category = |cat: Category, negate: bool| {
            let set = cat.set(flags.ascii);
            Escape::Set(if negate { set.negate() } else { set })
        };
        Ok(match c {
            'A' => Escape::Assert(Assert::TextStart),
            'Z' => Escape::Assert(Assert::TextEnd),
            'b' => Escape::Assert(Assert::Boundary { ascii: flags.ascii }),
            'B' => Escape::Assert(Assert::NotBoundary { ascii: flags.ascii }),
            'd' => category(Category::Digit, false),
            'D' => category(Category::Digit, true),
            's' => category(Category::Space, false),
            'S' => category(Category::Space, true),
            'w' => category(Category::Word, false),
            'W' => category(Category::Word, true),
            '0' => Escape::Char(self.octal(2)),
            '1'..='9' => {
                // Three octal digits are a character, anything else a
                // backreference.
                let octal = |c: Option<char>| c.is_some_and(|c| ('0'..='7').contains(&c));
                if c <= '7' && octal(self.peek()) && octal(self.chars.get(self.pos + 1).copied()) {
                    self.pos -= 1;
                    let value = self.octal(3);
                    if value > 0o377 {
                        return self.error("octal escape out of range");
                    }
                    Escape::Char(value)
                } else {
                    // A group: one digit, or two.
                    let mut group = c.to_digit(10).unwrap_or(0);
                    if let Some(d) = self.peek().and_then(|d| d.to_digit(10)) {
                        self.pos += 1;
                        group = group * 10 + d;
                    }
                    Escape::Backref(group)
                }
            }
            c => Escape::Char(self.char_escape(c)?),
        })
    }

    /// The escapes of characters, in and outside classes (after `\c`).
    fn char_escape(&mut self, c: char) -> Result<u32, String> {
        Ok(match c {
            'a' => 7,
            'f' => 0xc,
            'n' => 0xa,
            'r' => 0xd,
            't' => 9,
            'v' => 0xb,
            'x' => self.hex(2)?,
            'u' => self.hex(4)?,
            'U' => {
                let value = self.hex(8)?;
                if value > crate::charset::MAX {
                    return self.error("bad escape");
                }
                value
            }
            'N' => return self.error("\\N{...} is not supported"),
            c if c.is_ascii_alphanumeric() => return self.error("bad escape"),
            c => u32::from(c),
        })
    }

    fn hex(&mut self, digits: usize) -> Result<u32, String> {
        let mut value = 0;
        for _ in 0..digits {
            match self.next().and_then(|c| c.to_digit(16)) {
                Some(d) => value = value * 16 + d,
                None => return self.error("incomplete escape"),
            }
        }
        Ok(value)
    }

    /// Up to `digits` octal digits (at least one, the current character).
    fn octal(&mut self, digits: usize) -> u32 {
        let mut value = 0;
        for i in 0..digits {
            match self.peek().and_then(|c| c.to_digit(8)) {
                Some(d) if i < digits => {
                    value = value * 8 + d;
                    self.pos += 1;
                }
                _ => break,
            }
        }
        value
    }

    /// After `[`.
    fn class(&mut self, flags: Flags) -> Result<Node, String> {
        let negate = self.eat('^');
        // Literal characters and ranges (case applies), and categories.
        let mut chars = CharSet::empty();
        let mut categories = CharSet::empty();
        let mut first = true;
        loop {
            let Some(c) = self.next() else {
                return self.error("unterminated character set");
            };
            if c == ']' && !first {
                break;
            }
            first = false;
            let lo = match self.class_item(c, flags)? {
                Ok(c) => c,
                Err(set) => {
                    categories = categories.union(&set);
                    if self.peek() == Some('-')
                        && self.chars.get(self.pos + 1).is_some_and(|&c| c != ']')
                    {
                        return self.error("bad character range");
                    }
                    continue;
                }
            };
            if self.peek() == Some('-') {
                self.pos += 1;
                match self.next() {
                    None => return self.error("unterminated character set"),
                    Some(']') => {
                        chars = chars.union(&CharSet::from_ranges([(lo, lo), (0x2d, 0x2d)]));
                        break;
                    }
                    Some(c) => {
                        let Ok(hi) = self.class_item(c, flags)? else {
                            return self.error("bad character range");
                        };
                        if hi < lo {
                            return self.error("bad character range");
                        }
                        chars = chars.union(&CharSet::range(lo, hi));
                    }
                }
            } else {
                chars = chars.union(&CharSet::single(lo));
            }
        }
        if flags.ignore_case {
            chars = chars.case_insensitive(flags.ascii);
        }
        let set = chars.union(&categories);
        Ok(Node::Set(if negate { set.negate() } else { set }))
    }

    /// An item of a class: a character, or the set of a category.
    fn class_item(&mut self, c: char, flags: Flags) -> Result<Result<u32, CharSet>, String> {
        if c != '\\' {
            return Ok(Ok(u32::from(c)));
        }
        let Some(c) = self.next() else {
            return self.error("unterminated character set");
        };
        let category = |cat: Category, negate: bool| {
            let set = cat.set(flags.ascii);
            Ok(Err(if negate { set.negate() } else { set }))
        };
        match c {
            'd' => category(Category::Digit, false),
            'D' => category(Category::Digit, true),
            's' => category(Category::Space, false),
            'S' => category(Category::Space, true),
            'w' => category(Category::Word, false),
            'W' => category(Category::Word, true),
            'b' => Ok(Ok(8)),
            '0'..='7' => {
                self.pos -= 1;
                let value = self.octal(3);
                if value > 0o377 {
                    return self.error("octal escape out of range");
                }
                Ok(Ok(value))
            }
            '8' | '9' => self.error("bad escape"),
            c => Ok(Ok(self.char_escape(c)?)),
        }
    }
}

/// A literal character, with the flags.
fn literal(c: u32, flags: Flags) -> Node {
    let set = CharSet::single(c);
    Node::Set(if flags.ignore_case {
        set.case_insensitive(flags.ascii)
    } else {
        set
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pattern: &str) -> Node {
        parse(pattern, Flags::default()).unwrap().node
    }

    fn set(chars: &str) -> Node {
        Node::Set(CharSet::from_ranges(
            chars.chars().map(|c| (u32::from(c), u32::from(c))),
        ))
    }

    #[test]
    fn basics() {
        assert_eq!(p("a"), set("a"));
        assert_eq!(p("ab"), Node::Concat(vec![set("a"), set("b")]));
        assert_eq!(p("a|"), Node::Alt(vec![set("a"), Node::Empty]));
        assert_eq!(p("[]a-]"), set("]a-"));
        assert_eq!(p("[a\\]]"), set("a]"));
        assert_eq!(p("x{"), Node::Concat(vec![set("x"), set("{")]));
        assert_eq!(p("x{,"), Node::Concat(vec![set("x"), set("{"), set(",")]));
        assert_eq!(
            p("x{,2}?"),
            Node::Repeat {
                node: Box::new(set("x")),
                min: 0,
                max: Some(2),
                greedy: false
            }
        );
        assert_eq!(p("\\101\\0"), Node::Concat(vec![set("A"), set("\0")]));
        assert_eq!(p("(?:a)(b)").clone(), {
            Node::Concat(vec![set("a"), Node::Group(1, Box::new(set("b")))])
        });
        assert_eq!(p("(?#c)a"), set("a"));
        assert_eq!(p("(?!)"), Node::Fail);
        assert!(parse("a**", Flags::default()).is_err());
        let group = || Node::Group(1, Box::new(set("a")));
        assert_eq!(
            p("(a)\\1"),
            Node::Concat(vec![group(), Node::Backref(1, false)])
        );
        assert_eq!(
            p("(?P<n>a)(?P=n)"),
            Node::Concat(vec![group(), Node::Backref(1, false)])
        );
        assert!(parse("\\1(a)", Flags::default()).is_err());
        assert!(parse("(a)(?P=m)", Flags::default()).is_err());
        assert!(parse("^*", Flags::default()).is_err());
    }

    #[test]
    fn conditional_groups() {
        let cond = |yes: Node, no: Node| Node::Cond {
            group: 1,
            yes: Box::new(yes),
            no: Box::new(no),
        };
        let group = || Node::Group(1, Box::new(set("a")));
        assert_eq!(
            p("(a)(?(1)b|c)"),
            Node::Concat(vec![group(), cond(set("b"), set("c"))])
        );
        assert_eq!(
            p("(?P<n>a)(?(n)b)"),
            Node::Concat(vec![group(), cond(set("b"), Node::Empty)])
        );
        for bad in [
            "(?(1)a)",
            "(a)(?(2)b)",
            "(a)(?(1)b|c|d)",
            "(a)(?(m)b)",
            "(a)(?(1)b",
        ] {
            assert!(parse(bad, Flags::default()).is_err(), "{bad}");
        }
    }

    #[test]
    fn flags() {
        assert_eq!(p("(?i)k"), p("[kK\u{212a}]"));
        assert_eq!(p("(?i:a)b"), Node::Concat(vec![set("aA"), set("b")]));
        assert_eq!(p("(?x) a # c\n b"), Node::Concat(vec![set("a"), set("b")]));
        let m = Flags {
            multiline: true,
            ..Flags::default()
        };
        assert_eq!(
            parse("^$", m).unwrap().node,
            Node::Concat(vec![
                Node::Assert(Assert::LineStart),
                Node::Assert(Assert::LineEnd)
            ])
        );
    }
}
