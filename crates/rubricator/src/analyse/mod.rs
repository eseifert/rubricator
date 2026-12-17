// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Pygments' choice of a lexer by file name and code: its analysers
//! (`analyse_text`, in `lexers.rs`), which score how much a text looks like
//! their language, on a text as Python sees it, and the choices made with
//! them (`get_lexer_for_filename(name, code)`, `guess_lexer_for_filename`).
//!
//! The analysers' regular expressions are data (`generated::ANALYSERS`,
//! from `grammars/analysers.toml`), named `CLASS.N`: the `N`th of the
//! analyser of lexer class `CLASS`. Searching for one is one pass over the
//! text, bounded by the budget of steps as lexing is.

mod lexers;

use std::cell::Cell;

use crate::Out;
use crate::custom::is_space;
use crate::data::{Grammar, Pattern};
use crate::engine::Cx;
use crate::tables;

/// The score of an analyser as `make_analysator` makes it: 0 for nothing,
/// else the value within 0 and 1.
fn clamp(v: f64) -> f64 {
    if v == 0.0 || v.is_nan() {
        0.0
    } else {
        v.clamp(0.0, 1.0)
    }
}

/// The score of the analyser of a lexer class for a text (0 if it has
/// none, as Pygments' default).
#[cfg(test)]
fn score(class: &str, text: &str) -> f64 {
    lexers::analyser(class).map_or(0.0, |f| clamp(f(Text(text, None))))
}

/// The scores above 0 of the analysers of all lexer classes for a text, in
/// the order `guess` tries them (by class name): each class's first alias
/// and its score.
pub(crate) fn scores(text: &str) -> impl Iterator<Item = (&'static str, f64)> + '_ {
    let found = Found::new();
    classes().filter_map(move |class| {
        let s = class.score(text, &found);
        (s > 0.0).then_some((class.alias, s))
    })
}

/// A text as analysers see it, and what searches of it found (if they
/// are kept: for the text all analysers get).
#[derive(Clone, Copy)]
struct Text<'a>(&'a str, Option<&'a Found>);

/// Whether each of the analysers' patterns matches a text, once searched
/// for: analysers of related lexers search for the same patterns (the
/// five of Lasso's lexers each for Lasso's).
struct Found(Vec<Cell<Option<bool>>>);

impl Found {
    fn new() -> Self {
        let n = crate::generated::ANALYSERS
            .grammar()
            .map_or(0, |g| g.patterns.len());
        Self(vec![Cell::new(None); n])
    }
}

impl<'a> Text<'a> {
    /// Whether pattern `name` matches: those that analysers search for
    /// anywhere, the others at the start.
    fn search(self, name: &str) -> bool {
        let Some((g, p, i)) = pattern(name) else {
            return false;
        };
        let known = self.1.and_then(|found| found.0.get(i));
        if let Some(found) = known.and_then(Cell::get) {
            return found;
        }
        let found = matches(g, p, self.0, &mut []);
        known.inspect(|k| k.set(Some(found)));
        found
    }

    /// Whether the text contains `s` (`s in text`).
    fn has(self, s: &str) -> bool {
        self.0.contains(s)
    }

    /// `text.startswith(s)`.
    fn starts(self, s: &str) -> bool {
        self.0.starts_with(s)
    }

    /// The first `n` characters (`text[:n]`).
    fn prefix(self, n: usize) -> Text<'a> {
        Text(prefix(self.0, n), None)
    }

    /// The number of matches of pattern `name`, one after the other
    /// (`len(re.findall(...))`).
    fn count(self, name: &str) -> usize {
        count(self.0, name)
    }
}

/// The first `n` characters of `s` (`s[:n]`).
fn prefix(s: &str, n: usize) -> &str {
    s.char_indices()
        .nth(n)
        .map_or(s, |(i, _)| s.get(..i).unwrap_or(s))
}

/// `s.strip()`: without Python's whitespace at both ends.
fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `s.splitlines()`: the lines without their ends.
fn lines(s: &str) -> impl Iterator<Item = &str> {
    crate::lines::split(s).map(crate::lines::without_end)
}

/// `c.isalnum()`.
fn is_alnum(c: char) -> bool {
    c != '_' && crate::engine::word(Some(u32::from(c)), false)
}

/// `s.split()`: the words between Python's whitespace.
fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_space).filter(|w| !w.is_empty())
}

/// The analysers' grammar and its pattern of this name, found by a search
/// in their names, sorted once (there are hundreds).
fn pattern(name: &str) -> Option<(&'static Grammar, &'static Pattern, usize)> {
    static SORTED: std::sync::OnceLock<Vec<(&'static str, usize)>> = std::sync::OnceLock::new();
    let g = crate::generated::ANALYSERS.grammar()?;
    let sorted = SORTED.get_or_init(|| {
        let mut sorted: Vec<_> = (g.patterns.iter().map(|p| p.name.as_str()))
            .zip(0..)
            .collect();
        sorted.sort_unstable_by_key(|&(name, _)| name);
        sorted
    });
    let i = sorted.binary_search_by_key(&name, |&(n, _)| n).ok()?;
    let &(_, i) = sorted.get(i)?;
    Some((g, g.patterns.get(i)?, i))
}

/// Whether `s` lacks the text that every match of pattern `p` has (so that
/// it does not match): one fast search instead of the pattern's automaton,
/// as most texts lack most analysers' marks.
fn lacks_literal(p: &Pattern, s: &str) -> bool {
    !p.literal.is_empty() && !s.contains(p.literal.as_str())
}

/// Whether pattern `name` of the analysers matches `s` (from its start, or
/// anywhere for a pattern searched for), with the bounds of its groups in
/// `groups` (start and end of each, from group 0).
fn find(s: &str, name: &str, groups: &mut [usize]) -> bool {
    pattern(name).is_some_and(|(g, p, _)| matches(g, p, s, groups))
}

/// Whether pattern `p` matches `s` ([`find`] by the pattern).
fn matches(g: &Grammar, p: &Pattern, s: &str, groups: &mut [usize]) -> bool {
    if lacks_literal(p, s) {
        return false;
    }
    let mut out = Out::default();
    let mut cx = Cx::new(&mut out, s);
    if groups.is_empty() {
        // Whether it matches: its groups are not needed.
        crate::interp::pattern_end(g, p, s.as_bytes(), 0, &mut cx).is_some()
    } else {
        crate::interp::pattern(g, p, s.as_bytes(), 0, &mut cx, groups).is_some()
    }
}

/// The text of group 1 of each match of pattern `name` (searched for) in
/// `s`, each after the last (as `re.findall` gives them for a pattern with
/// one group).
fn found_groups<'s>(s: &'s str, name: &str) -> Vec<&'s str> {
    let Some((g, p, _)) = pattern(name) else {
        return Vec::new();
    };
    if lacks_literal(p, s) {
        return Vec::new();
    }
    let mut out = Out::default();
    let mut cx = Cx::new(&mut out, s);
    let (mut found, mut at) = (Vec::new(), 0);
    let mut groups = [usize::MAX; 4];
    while at <= s.len()
        && let Some(end) = crate::interp::pattern(g, p, s.as_bytes(), at, &mut cx, &mut groups)
    {
        let [_, _, start, stop] = groups;
        found.push(s.get(start..stop).unwrap_or_default());
        at = if end > at {
            end
        } else {
            at + s
                .get(at..)
                .and_then(|r| r.chars().next())
                .map_or(1, char::len_utf8)
        };
    }
    found
}

/// The number of matches of pattern `name` (searched for) in `s`, each after
/// the last (as `re.findall` finds them).
fn count(s: &str, name: &str) -> usize {
    let Some((g, p, _)) = pattern(name) else {
        return 0;
    };
    if lacks_literal(p, s) {
        return 0;
    }
    let mut out = Out::default();
    let mut cx = Cx::new(&mut out, s);
    let (mut n, mut at) = (0, 0);
    while at <= s.len()
        && let Some(end) = crate::interp::pattern(g, p, s.as_bytes(), at, &mut cx, &mut [])
    {
        n += 1;
        // An empty match moves on by a character.
        at = if end > at {
            end
        } else {
            at + s
                .get(at..)
                .and_then(|r| r.chars().next())
                .map_or(1, char::len_utf8)
        };
    }
    n
}

/// `shebang_matches(text, regex)` of `pygments.util`, with pattern `name`
/// made of the regex: whether the first line is `#!` and the name of its
/// interpreter (the last part of it that does not start with `-`) matches.
fn shebang(t: Text<'_>, name: &str) -> bool {
    let first = t.0.split('\n').next().unwrap_or_default().to_lowercase();
    let Some(rest) = first.strip_prefix("#!") else {
        return false;
    };
    strip(rest)
        .split(['/', '\\', ' '])
        .rfind(|x| !x.is_empty() && !x.starts_with('-'))
        .is_some_and(|found| find(found, name, &mut []))
}

/// The name of the document type (`<!DOCTYPE name`), stripped, as
/// `doctype_matches` of `pygments.util` takes it.
fn doctype(t: Text<'_>) -> Option<&str> {
    let mut groups = [usize::MAX; 4];
    if !find(t.0, "util.doctype_lookup", &mut groups) {
        return None;
    }
    let [_, _, start, end] = groups;
    t.0.get(start..end).map(strip)
}

/// `html_doctype_matches(text)`.
fn html_doctype(t: Text<'_>) -> bool {
    doctype(t).is_some_and(|d| d.get(..4).is_some_and(|h| h.eq_ignore_ascii_case("html")))
}

/// `looks_like_xml(text)`: an XML declaration first, a document type, or a
/// tag closed again in the first 1000 characters.
fn looks_like_xml(t: Text<'_>) -> bool {
    t.search("util.xml_decl") || doctype(t).is_some() || t.prefix(1000).search("util.tag")
}

/// The base name of a path (the last part after `/` or `\`), as
/// `Lexer::for_filename` takes it, and its characters.
fn base_name(path: &str) -> (&str, Vec<char>) {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    (name, name.chars().collect())
}

/// One of Pygments' lexer classes.
struct Class {
    name: &'static str,
    /// Its first alias (empty if it has none).
    alias: &'static str,
    priority: f64,
    filenames: Vec<Glob>,
    alias_filenames: Vec<Glob>,
    analyser: Option<lexers::Analyser>,
}

impl Class {
    /// The score of its analyser for a text (0 if it has none, as
    /// Pygments' default).
    fn score(&self, text: &str, found: &Found) -> f64 {
        self.analyser
            .map_or(0.0, |f| clamp(f(Text(text, Some(found)))))
    }
}

/// Pygments' lexer classes (`tables::CLASSES`), read once.
fn classes() -> impl Iterator<Item = &'static Class> {
    static CLASSES: std::sync::OnceLock<Vec<Class>> = std::sync::OnceLock::new();
    CLASSES
        .get_or_init(|| {
            tables::CLASSES
                .split('\n')
                .filter_map(|line| {
                    let mut f = line.split('\t');
                    let name = f.next()?;
                    Some(Class {
                        name,
                        alias: f.next()?,
                        priority: f.next()?.parse().ok()?,
                        filenames: globs(f.next()?),
                        alias_filenames: globs(f.next()?),
                        analyser: lexers::analyser(name),
                    })
                })
                .collect()
        })
        .iter()
}

/// A file name pattern, sorted by what it takes to match it.
enum Glob {
    /// A name without wildcards: the name itself.
    Name(&'static str),
    /// `*` and a name without wildcards: names that end in it.
    Suffix(&'static str),
    /// Any other (`fnmatch`), with its pattern.
    Other(&'static str, Vec<char>),
}

impl Glob {
    /// Whether the pattern has a `*` (which `get_lexer_for_filename`
    /// rates lower).
    fn has_star(&self) -> bool {
        match self {
            Glob::Name(_) => false,
            Glob::Suffix(_) => true,
            Glob::Other(p, _) => p.contains('*'),
        }
    }

    /// Whether it matches a base name (also given as characters).
    fn matches(&self, name: &str, chars: &[char]) -> bool {
        match self {
            Glob::Name(p) => *p == name,
            Glob::Suffix(rest) => name.ends_with(rest),
            Glob::Other(_, p) => crate::fnmatch(p, chars),
        }
    }
}

/// The patterns of a list of `tables::CLASSES`.
fn globs(list: &'static str) -> Vec<Glob> {
    let wild = |p: &str| p.contains(['*', '?', '[']);
    list.split('\x1f')
        .filter(|p| !p.is_empty())
        .map(|p| match p.strip_prefix('*') {
            _ if !wild(p) => Glob::Name(p),
            Some(rest) if !wild(rest) => Glob::Suffix(rest),
            _ => Glob::Other(p, p.chars().collect()),
        })
        .collect()
}

/// Whether one of the patterns matches the base name.
fn any_match(globs: &[Glob], name: &str, chars: &[char]) -> bool {
    globs.iter().any(|g| g.matches(name, chars))
}

/// The first alias of the lexer class Pygments picks for a file name and
/// code (`get_lexer_for_filename(name, code)`): of the lexers with a file
/// name pattern that matches, the best by the score of its analyser for the
/// code (its priority if there is no code), plus a half for a pattern
/// without `*`, then by class name.
pub(crate) fn for_filename(path: &str, code: &str) -> Option<&'static str> {
    let (name, chars) = base_name(path);
    let mut best: Option<(f64, &str, &str)> = None;
    let found = Found::new();
    for class in classes() {
        for glob in &class.filenames {
            if !glob.matches(name, &chars) {
                continue;
            }
            let bonus = if glob.has_star() { 0.0 } else { 0.5 };
            let rating = if code.is_empty() {
                class.priority + bonus
            } else {
                class.score(code, &found) + bonus
            };
            if best.is_none_or(|(r, c, _)| (rating, class.name) >= (r, c)) {
                best = Some((rating, class.name, class.alias));
            }
        }
    }
    best.map(|(_, _, alias)| alias)
}

/// How `guess_lexer_for_filename` ranks a lexer class.
type Rank<'a> = (f64, bool, f64, &'a str);

/// The first alias of the lexer class Pygments guesses for a file name and
/// code (`guess_lexer_for_filename`): of the lexers with a file name
/// pattern (or alias pattern) that matches, the only one, else the best by
/// the score of its analyser, whether the pattern is a file name pattern
/// (not if the lexer also has a matching alias pattern), its priority and
/// class name. Pygments takes a lexer that scores 1 at once, the first of
/// a set: of several, which one depends on the hashes of the classes; this
/// takes the best of them.
pub(crate) fn guess_for_filename(path: &str, code: &str) -> Option<&'static str> {
    let (name, chars) = base_name(path);
    let matching: Vec<_> = classes()
        .filter_map(|class| {
            let primary = any_match(&class.filenames, name, &chars);
            let secondary = any_match(&class.alias_filenames, name, &chars);
            (primary || secondary).then_some((class, primary && !secondary))
        })
        .collect();
    if let [(class, _)] = matching.as_slice() {
        return Some(class.alias);
    }
    // The score, whether the pattern is primary, the priority, the class.
    let mut best: Option<(Rank<'_>, &str)> = None;
    let found = Found::new();
    for (class, primary) in matching {
        let rank = (
            class.score(code, &found),
            primary,
            class.priority,
            class.name,
        );
        if best.as_ref().is_none_or(|(r, _)| rank >= *r) {
            best = Some((rank, class.alias));
        }
    }
    best.map(|(_, alias)| alias)
}

/// The file type of a Vim modeline in a line, as `modeline_re.search`
/// finds it (`(?:vi|vim|ex)(?:[<=>]?\d*)?:.*(?:ft|filetype|syn|syntax)=([^:\s]+)`):
/// after the first `vi:`, `vim:` or `ex:` (maybe with a version), the
/// value of the last `ft=`, `filetype=`, `syn=` or `syntax=`.
fn modeline(line: &str) -> Option<&str> {
    let b = line.as_bytes();
    // The end of the `vi:` (`vim<=703:`, ...) at `p`, if there is one.
    let prefix = |p: usize| {
        ["vi", "vim", "ex"].iter().find_map(|k| {
            let mut at = p + k.len();
            if b.get(p..at).is_none_or(|w| w != k.as_bytes()) {
                return None;
            }
            if matches!(b.get(at), Some(b'<' | b'=' | b'>')) {
                at += 1;
            }
            while b.get(at).is_some_and(u8::is_ascii_digit) {
                at += 1;
            }
            (b.get(at) == Some(&b':')).then_some(at + 1)
        })
    };
    let start = (0..b.len()).find_map(prefix)?;
    // `.*` takes all it can: the last key with a value.
    let value_at = |k: usize| {
        ["ft", "filetype", "syn", "syntax"].iter().find_map(|key| {
            let rest = line.get(k..)?.strip_prefix(key)?.strip_prefix('=')?;
            let n = rest
                .find(|c: char| c == ':' || is_space(c))
                .unwrap_or(rest.len());
            rest.get(..n).filter(|v| !v.is_empty())
        })
    };
    (start..b.len()).rev().find_map(value_at)
}

/// `get_filetype_from_buffer`: the file type of a modeline in the last five
/// lines (from the last), else in the first six (from the sixth).
fn filetype(code: &str) -> Option<&str> {
    let all: Vec<&str> = lines(code).collect();
    let last = all.iter().rev().take(5);
    let first = (0..=5).rev().filter_map(|i| all.get(i));
    last.chain(first).find_map(|line| modeline(line))
}

/// `guess_lexer`: the lexer a modeline names (if Pygments has one of that
/// name), else the first whose analyser scores 1, in the order of their
/// class names, else the one that scores highest (the first of those), if
/// any scores more than 0: its first alias (empty if it has none), or None.
pub(crate) fn guess(code: &str) -> Option<&'static str> {
    if let Some(name) = filetype(code)
        && crate::is_pygments_name(name)
    {
        // Pygments' lexer of that name; None where rubricator lacks it.
        return crate::generated::by_alias(&name.to_lowercase())
            .and_then(|info| info.aliases.first().copied());
    }
    let mut best: Option<(f64, &str)> = None;
    let found = Found::new();
    for class in classes() {
        let rv = class.score(code, &found);
        // Scores are at most 1 (Pygments compares `rv == 1.0`).
        if rv >= 1.0 {
            return Some(class.alias);
        }
        if best.is_none_or(|(s, _)| rv > s) && rv > 0.0 {
            best = Some((rv, class.alias));
        }
    }
    best.map(|(_, alias)| alias)
}

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::float_cmp)]
mod tests {
    use std::collections::HashMap;
    use std::path::Path;

    use super::{classes, for_filename, guess, guess_for_filename, score, scores};

    /// Pygments' fixtures (`scripts/gen_cases.py`): texts (corpus files and
    /// strings), the analysers' scores above 0, and the lexer classes it
    /// picks for file names with them.
    fn fixtures() -> (Vec<String>, serde_json::Value) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let json: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("tests/analysers.json")).unwrap(),
        )
        .unwrap();
        let mut texts: Vec<String> = json["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| std::fs::read_to_string(root.join(f.as_str().unwrap())).unwrap())
            .collect();
        texts.extend(
            json["texts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t.as_str().unwrap().to_owned()),
        );
        (texts, json)
    }

    #[test]
    fn scores_are_pygments() {
        let (texts, json) = fixtures();
        let mut want: HashMap<(usize, &str), f64> = HashMap::new();
        for s in json["scores"].as_array().unwrap() {
            want.insert(
                (s[0].as_u64().unwrap() as usize, s[1].as_str().unwrap()),
                s[2].as_f64().unwrap(),
            );
        }
        let mut wrong = Vec::new();
        for (i, text) in texts.iter().enumerate() {
            // The scores above 0, of every tenth text.
            if i % 10 == 0 {
                let listed: Vec<(&str, f64)> = scores(text).collect();
                let expected: Vec<(&str, f64)> = classes()
                    .filter_map(|c| want.get(&(i, c.name)).map(|&s| (c.alias, s)))
                    .filter(|&(_, s)| s > 0.0)
                    .collect();
                assert_eq!(listed, expected, "{text:?}");
            }
            for class in classes().map(|c| c.name) {
                let expected = want.get(&(i, class)).copied().unwrap_or(0.0);
                let got = score(class, text);
                if got != expected {
                    wrong.push(format!(
                        "{class} {got} (Pygments: {expected}) for {:?}",
                        text.chars().take(60).collect::<String>()
                    ));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} wrong:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    /// Every analyser takes time linear in the length of the text, also on
    /// units of hostile input repeated (openers never closed, and the
    /// starts of what analysers look for). Slow in a debug build: `cargo
    /// test --release -- --ignored`.
    #[test]
    #[ignore = "slow in debug builds; CI runs it in release"]
    fn analysers_are_linear() {
        const UNITS: &[&str] = &[
            "\"",
            "'",
            "`",
            "`a",
            "[a",
            "/*",
            "<!--",
            "(",
            "[",
            "{",
            "<",
            "<a ",
            "\\",
            "#",
            "$",
            "${",
            "{%",
            "{{",
            "{if ",
            "{foreach ",
            "#{if}(",
            "#{macro}(",
            "<!DOCTYPE ",
            "<a>",
            "<?xml ",
            "my ",
            "\n",
            " \t",
            "é",
            "\u{b85}",
            "#!/usr/bin/env ",
            "PROC ",
            "%a",
            ":-",
            "import ",
            "model {",
            "## Interface: ",
        ];
        let mut slow = Vec::new();
        for class in classes().map(|c| c.name) {
            if super::lexers::analyser(class).is_none() {
                continue;
            }
            for unit in UNITS {
                let time = |n: usize| {
                    let text = unit.repeat(n);
                    let start = std::time::Instant::now();
                    std::hint::black_box(score(class, &text));
                    start.elapsed()
                };
                let (small, large) = (time(1_000), time(8_000));
                // Eight times the text; quadratic time would take 64 times as long.
                if large > small * 24 + std::time::Duration::from_millis(30) {
                    slow.push(format!("{class} {unit:?}: {small:?}, then {large:?}"));
                }
            }
        }
        assert!(slow.is_empty(), "not linear:\n{}", slow.join("\n"));
    }

    #[test]
    fn choices_are_pygments() {
        let (texts, json) = fixtures();
        let alias = |class: &serde_json::Value| {
            class.as_str().and_then(|c| {
                classes()
                    .find(|class| class.name == c)
                    .map(|class| class.alias)
            })
        };
        let mut wrong = Vec::new();
        for c in json["choices"].as_array().unwrap() {
            let (name, text) = (
                c[0].as_str().unwrap(),
                &texts[c[1].as_u64().unwrap() as usize],
            );
            let found = for_filename(name, text);
            if found != alias(&c[2]) {
                wrong.push(format!("for {name}: {found:?}, Pygments {}", c[2]));
            }
            if c[3] != "?" {
                let guessed = guess_for_filename(name, text);
                if guessed != alias(&c[3]) {
                    wrong.push(format!("guess {name}: {guessed:?}, Pygments {}", c[3]));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} wrong:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    #[test]
    fn guesses_are_pygments() {
        let (texts, json) = fixtures();
        // A lexer by its first alias, if this build has it.
        let built = |alias: Option<&str>| {
            alias
                .and_then(crate::generated::by_alias)
                .and_then(|info| info.aliases.first().copied())
        };
        let mut wrong = Vec::new();
        for g in json["guesses"].as_array().unwrap() {
            let text = &texts[g[0].as_u64().unwrap() as usize];
            let want = built(g[1].as_str().and_then(|c| {
                classes()
                    .find(|class| class.name == c)
                    .map(|class| class.alias)
            }));
            let found = built(guess(text));
            if found != want {
                wrong.push(format!("{text:?}: {found:?}, Pygments {}", g[1]));
            }
        }
        assert!(
            wrong.is_empty(),
            "{} wrong:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }
}
