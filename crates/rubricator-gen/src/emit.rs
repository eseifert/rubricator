// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A lexer as data (`model`): per state the tables of an automaton (which
//! the library runs to find the rule that matches and the end of the
//! match), the looks, the automata of the rules with groups, and what each
//! rule does, as Pygments' `RegexLexer.get_tokens_unprocessed` does it.

use std::collections::{HashMap, VecDeque};

use indexmap::IndexMap;

use crate::charset::CharSet;
use crate::dfa::{self, Atoms, Dfa, Tree};
use crate::grammar::{Grammar, Group, Override, Rule};
use crate::model;
use crate::nfa::{self, Inst, LookDef, Looks, Nfa};
use crate::parse::{self, Assert, Flags, Node};
use crate::tokens;

/// The data of the lexer of `grammar` (named `name`), and the other
/// grammars whose lexers it uses; `other` gives the states of another
/// grammar (by its name), as [`reachable`] lists them.
pub(crate) fn lexer(
    grammar: &Grammar,
    extra: &Override,
    name: &str,
    other: &Other<'_>,
) -> Result<(model::Grammar, Vec<String>), String> {
    let flags = Flags::from_letters(&grammar.flags)?;
    let states = if grammar.states.is_empty() {
        Vec::new()
    } else {
        reachable(grammar, &extra.entry_states())?
    };
    let mut emitter = Emitter::new(extra, other);
    let mut parsed = Vec::with_capacity(states.len());
    for name in &states {
        let rules = grammar.states.get(name).ok_or(format!("no state {name}"))?;
        let mut regexes = Vec::with_capacity(rules.len());
        for rule in rules {
            let regex = parse::parse(&rule.pattern, flags)
                .map_err(|e| format!("state {name}, pattern {:?}: {e}", rule.pattern))?;
            regexes.push(regex);
        }
        if let Some((d, ascii)) = default_shortcut(rules, &regexes)
            && let Some(rule) = rules.get(d)
            && rule.pop == Some(1)
            && rule.push.as_ref().is_none_or(Vec::is_empty)
        {
            emitter.popped.insert(name.clone(), ascii);
        }
        parsed.push((name, rules, regexes));
    }
    for (id, (name, rules, regexes)) in parsed.into_iter().enumerate() {
        let find = emitter
            .state(id, name, &regexes)
            .map_err(|e| format!("state {name}: {e}"))?;
        let state = emitter.state_model(rules, &regexes, &states, (id, name), find)?;
        emitter.model.states.push(state);
    }
    emitter.patterns(grammar)?;
    emitter.lookarounds()?;
    for remap in &extra.remap {
        let tokens = remap
            .tokens
            .iter()
            .map(|t| emitter.token(t))
            .collect::<Result<_, _>>()?;
        let words = match &remap.words {
            Some(list) => Some(id(grammar
                .words
                .get_index_of(list)
                .ok_or(format!("remap: no list of words {list}"))?)?),
            None => None,
        };
        let to = emitter.token(&remap.to)?;
        emitter.model.remaps.push(model::Remap {
            tokens,
            words,
            lowercase: remap.lowercase,
            strip: remap.strip.clone(),
            contains: remap.contains.clone(),
            to,
        });
    }
    emitter.model.sourced = sourced(grammar, extra)?;
    let mut model = emitter.model;
    name.clone_into(&mut model.name);
    model.title.clone_from(&grammar.name);
    model.aliases.clone_from(&grammar.aliases);
    model.extended = grammar.extended;
    model.filter.clone_from(&extra.filter);
    model.context.clone_from(&extra.context);
    model.start.clone_from(&extra.start);
    model.start_options = extra
        .start_option
        .iter()
        .map(|o| (o.option.clone(), o.value.clone(), o.state.clone()))
        .collect();
    model.variants = extra
        .variant
        .iter()
        .map(|v| (v.option.clone(), v.value.clone(), v.grammar.clone()))
        .collect();
    model.words = grammar.words.values().cloned().collect();
    Ok((model, emitter.uses))
}

/// The lists of words that the lexer's own options change, with their
/// sources and the options (see `grammar::WordOption`).
fn sourced(grammar: &Grammar, extra: &Override) -> Result<Vec<model::Sourced>, String> {
    let mut out: Vec<model::Sourced> = Vec::new();
    for o in &extra.word_option {
        let list = grammar
            .words
            .get_index_of(&o.words)
            .ok_or(format!("word_option: no list of words {}", o.words))?;
        let sources = grammar.word_sources.get(&o.words).ok_or(format!(
            "word_option: {} has no sources (snapshot it again)",
            o.words
        ))?;
        let kind = model::WordOption::KINDS
            .iter()
            .position(|k| *k == o.kind)
            .ok_or(format!("word_option: no kind {}", o.kind))?;
        let (on, names) = match (&o.default, o.kind.as_str()) {
            (toml::Value::Boolean(on), "switch") => (*on, Vec::new()),
            (toml::Value::Array(list), "off" | "only" | "add" | "remove") => (
                false,
                list.iter()
                    .map(|v| {
                        v.as_str()
                            .map(str::to_owned)
                            .ok_or("word_option: a default not text")
                    })
                    .collect::<Result<_, _>>()?,
            ),
            _ => {
                return Err(format!(
                    "word_option {}: a default of the wrong kind",
                    o.option
                ));
            }
        };
        let ids = o
            .sources
            .iter()
            .map(|s| {
                let i = sources.names.iter().position(|n| n == s);
                id(i.ok_or(format!("word_option {}: no source {s}", o.option))?)
            })
            .collect::<Result<_, _>>()?;
        let option = model::WordOption {
            option: o.option.clone(),
            kind: u8::try_from(kind).map_err(|e| e.to_string())?,
            invert: o.invert,
            on,
            list: names,
            sources: ids,
        };
        let list = id(list)?;
        if let Some(entry) = out.iter_mut().find(|s| s.list == list) {
            entry.options.push(option);
            continue;
        }
        let pieces = sources
            .pieces
            .iter()
            .map(|p| {
                Ok((
                    id(p.end)?,
                    p.sources
                        .iter()
                        .map(|&s| id(s))
                        .collect::<Result<_, String>>()?,
                ))
            })
            .collect::<Result<_, String>>()?;
        out.push(model::Sourced {
            list,
            names: sources.names.clone(),
            pieces,
            options: vec![option],
        });
    }
    Ok(out)
}

/// The values of a callback's closure, in order: a string is a state of
/// the lexer (`states`, by id) if it names one, else a token type.
fn arguments(
    emitter: &mut Emitter<'_>,
    args: Option<&IndexMap<String, toml::Value>>,
    states: &[String],
) -> Result<Vec<model::Arg>, String> {
    let mut out = Vec::new();
    for (name, value) in args.into_iter().flatten() {
        out.push(match value {
            toml::Value::Boolean(b) => model::Arg::Bool(*b),
            toml::Value::Integer(i) => model::Arg::Int(*i),
            toml::Value::String(text) => match states.iter().position(|s| s == text) {
                Some(state) => model::Arg::State(id(state)?),
                None => model::Arg::Token(emitter.token(text)?),
            },
            _ => return Err(format!("argument {name} of a callback: {value}")),
        });
    }
    Ok(out)
}

/// The states `root` and the `entries` lead to, root first, in the order
/// they are found.
pub(crate) fn reachable(grammar: &Grammar, entries: &[String]) -> Result<Vec<String>, String> {
    let mut found = vec!["root".to_owned()];
    found.extend(entries.iter().filter(|e| *e != "root").cloned());
    let mut queue: VecDeque<String> = found.iter().cloned().collect();
    while let Some(name) = queue.pop_front() {
        let rules = grammar
            .states
            .get(&name)
            .ok_or(format!("no state {name}"))?;
        let mut targets: Vec<&String> = Vec::new();
        for rule in rules {
            targets.extend(rule.push.iter().flatten());
            if rule.using.as_deref() == Some("this") {
                targets.extend(rule.state.iter().flatten());
            }
            for group in rule.groups.iter().flatten() {
                if let Group::Using {
                    using,
                    state: Some(state),
                } = group
                    && using == "this"
                {
                    targets.extend(state);
                }
            }
        }
        for target in targets {
            if !target.starts_with('#') && !found.contains(target) {
                found.push(target.clone());
                queue.push_back(target.clone());
            }
        }
    }
    if found.len() > usize::from(u16::MAX) {
        return Err("too many states".into());
    }
    Ok(found)
}

/// The states of another grammar (by its name), as [`reachable`] lists
/// them.
pub(crate) type Other<'a> = dyn Fn(&str) -> Result<Vec<String>, String> + 'a;

/// The stack of states of a list of this grammar's states.
type StackFn<'a> = dyn Fn(Option<&Vec<String>>) -> Result<Vec<u16>, String> + 'a;

/// A number as an id of the data (at most `u16::MAX - 1`; that is none).
fn id(n: usize) -> Result<u16, String> {
    u16::try_from(n)
        .ok()
        .filter(|&n| n < u16::MAX)
        .ok_or_else(|| format!("{n} items, too many"))
}

struct Emitter<'o> {
    /// The hand-written functions for the callbacks.
    callbacks: &'o IndexMap<String, String>,
    /// Whether rules with large bounds are gates in all states.
    gate_bounds: bool,
    /// The rules (state, rule) that the backtracking matcher checks.
    checked: Vec<(usize, usize)>,
    /// The states of another grammar (by its name), as `reachable` lists
    /// them.
    other: &'o Other<'o>,
    /// The other grammars whose lexers this one uses.
    uses: Vec<String>,
    looks: Looks,
    /// The data so far.
    model: model::Grammar,
    atoms: HashMap<Atoms, u16>,
    sets: HashMap<CharSet, u16>,
    tokens: HashMap<String, u16>,
    /// The states whose default rule only pops them, with the ASCII
    /// characters that their other rules need (see [`default_shortcut`]).
    popped: HashMap<String, u128>,
}

impl<'o> Emitter<'o> {
    fn new(extra: &'o Override, other: &'o Other<'o>) -> Emitter<'o> {
        Emitter {
            callbacks: &extra.callbacks,
            gate_bounds: extra.gate_bounds,
            checked: Vec::new(),
            other,
            uses: Vec::new(),
            looks: Looks::default(),
            model: model::Grammar::default(),
            atoms: HashMap::new(),
            sets: HashMap::new(),
            tokens: HashMap::new(),
            popped: HashMap::new(),
        }
    }

    /// The id of a token type (by Pygments' name; the data has the name of
    /// the variant of `rubricator::Token`).
    fn token(&mut self, name: &str) -> Result<u16, String> {
        let variant = tokens::variant(name)?;
        if let Some(&t) = self.tokens.get(variant) {
            return Ok(t);
        }
        let t = id(self.model.tokens.len())?;
        self.model.tokens.push(variant.to_owned());
        self.tokens.insert(variant.to_owned(), t);
        Ok(t)
    }

    fn atoms(&mut self, atoms: &Atoms) -> Result<u16, String> {
        if let Some(&a) = self.atoms.get(atoms) {
            return Ok(a);
        }
        let a = id(self.model.atoms.len())?;
        self.model.atoms.push(model::Atoms {
            ascii: atoms.ascii.clone(),
            other: atoms.other.clone(),
        });
        self.atoms.insert(atoms.clone(), a);
        Ok(a)
    }

    fn set(&mut self, set: &CharSet) -> Result<u16, String> {
        if let Some(&s) = self.sets.get(set) {
            return Ok(s);
        }
        let mut ascii: u128 = 0;
        let mut other = Vec::new();
        for &(lo, hi) in set.ranges() {
            for c in lo..=hi.min(0x7f) {
                ascii |= 1 << c;
            }
            if hi >= 0x80 {
                other.push((lo.max(0x80), hi));
            }
        }
        let s = id(self.model.sets.len())?;
        self.model.sets.push(model::Set { ascii, other });
        self.sets.insert(set.clone(), s);
        Ok(s)
    }

    /// The automata of the rules of state `id` (`name`), and how the state
    /// finds its rule: by the automaton, or by it with gates (see
    /// [`Emitter::gates`]) checked by the backtracking matcher or by a list
    /// of words, going on with the rules after a rule that does not match.
    fn state(
        &mut self,
        id: usize,
        name: &str,
        regexes: &[parse::Regex],
    ) -> Result<model::Find, String> {
        // Word gates only where the automata are too large without them.
        let (modes, root, fallbacks) = match self.automata(name, regexes, false) {
            Err(e) if e.starts_with(dfa::TOO_LARGE) => self.automata(name, regexes, true)?,
            other => other?,
        };
        let table = self.dfa(&root)?;
        if fallbacks.is_empty() {
            return Ok(model::Find::Dfa(table));
        }
        let mut list = Vec::new();
        for (k, fallback) in fallbacks {
            let rule = regexes.get(k).ok_or("no rule")?;
            let check = if let Some(Gate::Words(_, Some(words))) = modes.get(k) {
                let list = self::id(self.model.words.len())?;
                self.model.words.push(words.clone());
                model::Check::Words(list)
            } else {
                check_backtracking(&rule.node).map_err(|e| format!("pattern {k}: {e}"))?;
                let nfa = nfa::build(&[&rule.node], &mut self.looks, true)?;
                let prog = self.prog(&nfa, rule.groups)?;
                if let (Some(Gate::Unbounded), Some(most)) = (modes.get(k), least_bound(&rule.node))
                {
                    // Its groups are found as those of other rules: the
                    // matcher does not run where the match is short.
                    model::Check::Long(prog, most)
                } else {
                    self.checked.push((id, k));
                    model::Check::Prog(prog)
                }
            };
            let fallback = match fallback {
                Some(dfa) => Some(self.dfa(&dfa)?),
                None => None,
            };
            list.push(model::Gate {
                rule: self::id(k)?,
                check,
                fallback,
            });
        }
        Ok(model::Find::Gated(table, list))
    }

    /// How the rules of a state are in its automaton (with word gates if
    /// `words`), the automaton, and for each gate the automaton of the rules
    /// after it (if any).
    #[allow(clippy::type_complexity)]
    fn automata(
        &mut self,
        name: &str,
        regexes: &[parse::Regex],
        words: bool,
    ) -> Result<(Vec<Gate>, Dfa, Vec<(usize, Option<Dfa>)>), String> {
        let (gated, unordered, modes, root) = self.gates(name, regexes, words)?;
        let mut fallbacks = Vec::new();
        for (k, mode) in modes.iter().enumerate() {
            if *mode == Gate::No {
                continue;
            }
            let next = k + 1;
            let fallback = if next < gated.len() {
                Some(self.build_dfa(
                    gated.get(next..).unwrap_or_default(),
                    unordered.get(next..).unwrap_or_default(),
                )?)
            } else {
                None
            };
            fallbacks.push((k, fallback));
        }
        Ok((modes, root, fallbacks))
    }

    /// The patterns of the lexer's Python code.
    fn patterns(&mut self, grammar: &Grammar) -> Result<(), String> {
        for (name, pattern) in &grammar.patterns {
            let flags = Flags::from_letters(&pattern.flags)?;
            let mut regex = parse::parse(&pattern.pattern, flags)
                .map_err(|e| format!("pattern {name} ({:?}): {e}", pattern.pattern))?;
            let literal = if pattern.search {
                literal(&regex.node)
            } else {
                String::new()
            };
            if pattern.search {
                // Any characters first, as few as may be: the first match
                // from the position on, found in one pass.
                let node = std::mem::replace(&mut regex.node, parse::Node::Empty);
                regex.node = parse::Node::Concat(vec![
                    parse::Node::Repeat {
                        node: Box::new(parse::Node::Set(crate::charset::CharSet::full())),
                        min: 0,
                        max: None,
                        greedy: false,
                    },
                    node,
                ]);
            }
            let mut p = self
                .pattern(name, &regex)
                .map_err(|e| format!("pattern {name}: {e}"))?;
            p.literal = literal;
            self.model.patterns.push(p);
        }
        Ok(())
    }

    /// A pattern of the lexer's Python code, matched as `re.match` matches
    /// it (at a position), with its groups.
    fn pattern(&mut self, name: &str, regex: &parse::Regex) -> Result<model::Pattern, String> {
        let alone = match self.state_dfa(std::slice::from_ref(&regex.node), &[false]) {
            _ if has_backref(&regex.node) => None,
            Ok(dfa) => Some(dfa),
            Err(e) if e.starts_with(dfa::TOO_LARGE) => None,
            Err(e) => return Err(e),
        };
        if let Some(dfa) = alone {
            return Ok(model::Pattern {
                name: name.to_owned(),
                dfa,
                prog: None,
                groups: self.slots(regex, false)?,
                literal: String::new(),
            });
        }
        check_backtracking(&regex.node)?;
        let dfa = self.state_dfa(&[gate(&regex.node)], &[false])?;
        let nfa = nfa::build(&[&regex.node], &mut self.looks, true)?;
        let prog = self.prog(&nfa, regex.groups)?;
        Ok(model::Pattern {
            name: name.to_owned(),
            dfa,
            prog: Some(prog),
            groups: self.slots(regex, true)?,
            literal: String::new(),
        })
    }

    /// The rules of a state as its automaton has them (each as it is, or a
    /// gate), whether their threads need no order, how each is in it, and
    /// the automaton.
    fn gates(
        &mut self,
        name: &str,
        regexes: &[parse::Regex],
        words: bool,
    ) -> Result<Gated, String> {
        let mut found = false;
        let mut modes: Vec<Gate> = regexes
            .iter()
            .map(|r| {
                if has_backref(&r.node) {
                    Gate::Prefix(0)
                } else if let Some((node, list)) = word_gate(&r.node).filter(|_| words) {
                    found = true;
                    Gate::Words(Box::new(node), list)
                } else {
                    Gate::No
                }
            })
            .collect();
        if words && !found {
            return Err(format!(
                "{} {} states (and no word gates)",
                dfa::TOO_LARGE,
                GATED_KERNELS
            ));
        }
        if self.gate_bounds {
            for (mode, regex) in modes.iter_mut().zip(regexes) {
                if *mode == Gate::No && least_bound(&regex.node).is_some() {
                    *mode = Gate::Unbounded;
                }
            }
        }
        self.gated(name, regexes, modes)
    }

    /// [`Emitter::gates`] from these modes of the rules on.
    fn gated(
        &mut self,
        name: &str,
        regexes: &[parse::Regex],
        mut modes: Vec<Gate>,
    ) -> Result<Gated, String> {
        // Rules with backreferences are gates in the automata (see `gate`),
        // checked by the backtracking matcher; so are the largest rules of
        // a state whose automaton would be too large otherwise: first those
        // with large bounds, then the heaviest, whole (their threads without
        // order among them, which keeps the automaton small), then, if that
        // does not do, their start.
        loop {
            let gated: Vec<Node> = regexes
                .iter()
                .zip(&modes)
                .map(|(r, mode)| match mode {
                    Gate::Prefix(0) => gate(&r.node),
                    Gate::Prefix(n) => prefix(&r.node, *n),
                    Gate::Unbounded => unbounded(&r.node),
                    Gate::Words(node, _) => (**node).clone(),
                    Gate::No => guard(&r.node),
                })
                .collect();
            let unordered: Vec<bool> = modes
                .iter()
                .zip(regexes)
                .map(|(m, r)| matches!(m, Gate::Prefix(n) if *n > 0 || !has_backref(&r.node)))
                .collect();
            let started = std::time::Instant::now();
            let built = self.build_dfa(&gated, &unordered);
            if std::env::var_os("RUBRICATOR_GEN_DEBUG").is_some() {
                eprintln!(
                    "state {name}: {:?} {:?} {:?}",
                    started.elapsed(),
                    built.as_ref().err(),
                    modes
                        .iter()
                        .enumerate()
                        .filter(|(_, m)| **m != Gate::No)
                        .collect::<Vec<_>>()
                );
            }
            match built {
                Ok(table) => return Ok((gated, unordered, modes, table)),
                Err(e) if e.starts_with(dfa::TOO_LARGE) => {
                    let mut bounded = false;
                    for (mode, regex) in modes.iter_mut().zip(regexes) {
                        if *mode == Gate::No && has_large_bound(&regex.node) {
                            *mode = match least_bound(&regex.node) {
                                Some(_) => Gate::Unbounded,
                                None => Gate::Prefix(pieces(&regex.node)),
                            };
                            bounded = true;
                        }
                    }
                    if bounded {
                        continue;
                    }
                    for (mode, regex) in modes.iter_mut().zip(regexes) {
                        if *mode == Gate::Unbounded {
                            *mode = Gate::Prefix(pieces(&regex.node));
                            bounded = true;
                        }
                    }
                    if bounded {
                        continue;
                    }
                    // A new gate (whole) for the heaviest rule that has none
                    // (by its repeats without bound, which make automata
                    // grow, then by its size), if it has about as many as the
                    // heaviest; else the gate of the most pieces shorter by a
                    // piece.
                    let weight = |r: usize| {
                        regexes
                            .get(r)
                            .map_or((0, 0), |r| (repeats(&r.node), size(&r.node)))
                    };
                    let heaviest = (0..regexes.len()).map(weight).max().unwrap_or((0, 0));
                    let new = (0..regexes.len())
                        .filter(|&r| modes.get(r) == Some(&Gate::No))
                        .max_by_key(|&r| weight(r))
                        .filter(|&r| weight(r).0 * 2 >= heaviest.0 && heaviest.0 > 0);
                    let shorter = (0..regexes.len())
                        .filter(|&r| matches!(modes.get(r), Some(Gate::Prefix(n)) if *n > 0))
                        .max_by_key(|&r| {
                            let n = match modes.get(r) {
                                Some(Gate::Prefix(n)) => *n,
                                _ => 0,
                            };
                            (n, gated.get(r).map_or(0, size))
                        });
                    match (new, shorter) {
                        (Some(r), _) => {
                            if let (Some(m), Some(regex)) = (modes.get_mut(r), regexes.get(r)) {
                                *m = Gate::Prefix(pieces(&regex.node));
                            }
                        }
                        (None, Some(r)) => {
                            if let Some(Gate::Prefix(n)) = modes.get_mut(r) {
                                *n -= 1;
                            }
                        }
                        (None, None) => {
                            // The heaviest of the others, whole.
                            let r = (0..regexes.len())
                                .filter(|&r| modes.get(r) == Some(&Gate::No))
                                .max_by_key(|&r| weight(r))
                                .ok_or(e)?;
                            if let (Some(m), Some(regex)) = (modes.get_mut(r), regexes.get(r)) {
                                *m = Gate::Prefix(pieces(&regex.node));
                            }
                        }
                    }
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// State `id` (`name`) as data: how it finds its rule, its default rule
    /// where that wins without the automaton (see [`default_shortcut`];
    /// not for states that are only pushed where that is known), and the
    /// actions of its rules.
    fn state_model(
        &mut self,
        rules: &[Rule],
        regexes: &[parse::Regex],
        states: &[String],
        (id, name): (usize, &str),
        find: model::Find,
    ) -> Result<model::State, String> {
        let shortcut = match default_shortcut(rules, regexes) {
            Some((d, ascii)) if !self.popped.contains_key(name) => Some((self::id(d)?, ascii)),
            _ => None,
        };
        let mut actions = Vec::with_capacity(rules.len());
        for (r, (rule, regex)) in rules.iter().zip(regexes).enumerate() {
            actions.push(
                self.action(rule, regex, states, id, r)
                    .map_err(|e| format!("state {name}, pattern {:?}: {e}", rule.pattern))?,
            );
        }
        Ok(model::State {
            name: name.to_owned(),
            find,
            shortcut,
            rules: actions,
        })
    }

    /// The automaton of the rules of a state (or of those from one on).
    fn state_dfa(&mut self, rules: &[Node], unordered: &[bool]) -> Result<u16, String> {
        let dfa = self.build_dfa(rules, unordered)?;
        self.dfa(&dfa)
    }

    /// [`Emitter::state_dfa`], not yet in the model.
    fn build_dfa(&mut self, rules: &[Node], unordered: &[bool]) -> Result<Dfa, String> {
        // Gates keep the automaton smaller.
        let limit = if unordered.contains(&true) {
            GATED_KERNELS
        } else {
            dfa::MAX_KERNELS
        };
        let nodes: Vec<&Node> = rules.iter().collect();
        let mut nfa = nfa::build(&nodes, &mut self.looks, false)?;
        for (slot, &u) in nfa.unordered.iter_mut().zip(unordered) {
            *slot = u;
        }
        dfa::build(&nfa, &self.looks, limit)
    }

    /// The tables of the automaton (see `engine::Dfa` in the library).
    fn dfa(&mut self, dfa: &Dfa) -> Result<u16, String> {
        let atoms = self.atoms(&dfa.atoms)?;
        let t = Tables::new(dfa)?;
        let d = id(self.model.dfas.len())?;
        self.model.dfas.push(model::Dfa {
            atoms,
            starts: t.starts,
            terminals: t.terminals,
            leaves: t.leaves,
            trees: t.trees,
            stays: t.stays,
            table: t.table,
            dense: t.dense,
            width: id(t.width)?,
            hot: id(t.hot)?,
            plain: id(t.plain)?,
        });
        Ok(d)
    }

    /// How the groups of a rule's match are found: by the backtracking
    /// matcher that checked it, from the bounds of the match, or by a
    /// program.
    fn slots(&mut self, regex: &parse::Regex, checked: bool) -> Result<model::Groups, String> {
        Ok(model::Groups {
            slots: id(2 * (regex.groups as usize + 1))?,
            find: self.find_groups(regex, checked)?,
        })
    }

    fn find_groups(&mut self, regex: &parse::Regex, checked: bool) -> Result<model::Slots, String> {
        if checked {
            return Ok(model::Slots::Marks);
        }
        if regex.groups == 0 {
            return Ok(model::Slots::Layout(Vec::new()));
        }
        if let Some((pieces, ascii)) = layout(&regex.node) {
            let mut list = Vec::new();
            for piece in pieces {
                list.push(match piece {
                    Piece::Fixed(g, w) => model::Piece::Fixed(id(g as usize)?, id(w as usize)?),
                    Piece::Run(g, set, max) => {
                        model::Piece::Run(id(g as usize)?, self.set(&set)?, max.unwrap_or(u32::MAX))
                    }
                    Piece::Rest(g) => model::Piece::Rest(id(g as usize)?),
                    Piece::Maybe(g) => model::Piece::Maybe(id(g as usize)?),
                    Piece::Span(g, n) => model::Piece::Span(id(g as usize)?, id(n as usize)?),
                });
            }
            if ascii {
                // The program, which has the layout for matches of ASCII
                // characters.
                let nfa = nfa::build(&[&regex.node], &mut self.looks, true)?;
                let p = self.prog(&nfa, regex.groups)?;
                if let Some(prog) = self.model.progs.get_mut(usize::from(p)) {
                    prog.ascii = Some(list);
                }
                return Ok(model::Slots::Captures(p));
            }
            return Ok(model::Slots::Layout(list));
        }
        let nfa = nfa::build(&[&regex.node], &mut self.looks, true)?;
        Ok(model::Slots::Captures(self.prog(&nfa, regex.groups)?))
    }

    /// The lexer and the stack of states of `using(...)`: this lexer's
    /// (`own` makes its stacks) or another's (`using`, a grammar's name).
    fn using(
        &mut self,
        using: &str,
        state: Option<&Vec<String>>,
        own: &StackFn<'_>,
    ) -> Result<model::Using, String> {
        if using == "this" {
            return Ok(model::Using {
                lexer: "this".to_owned(),
                stack: own(state)?,
            });
        }
        let states = (self.other)(using)?;
        let mut stack = Vec::new();
        for name in state.into_iter().flatten() {
            let id = states
                .iter()
                .position(|s| s == name)
                .ok_or(format!("no state {name} in {using}"))?;
            stack.push(self::id(id)?);
        }
        if !self.uses.iter().any(|u| u == using) {
            self.uses.push(using.to_owned());
        }
        Ok(model::Using {
            lexer: using.to_owned(),
            stack,
        })
    }

    /// What a rule does: its tokens and its changes of the stack.
    fn action(
        &mut self,
        rule: &Rule,
        regex: &parse::Regex,
        states: &[String],
        state: usize,
        index: usize,
    ) -> Result<model::Action, String> {
        let state_id = |name: &String| {
            states
                .iter()
                .position(|s| s == name)
                .ok_or(format!("no state {name}"))
                .and_then(id)
        };
        // The stack that `using` gives the lexer: as Pygments' snapshot has
        // it, or none for the lexer's start.
        let stack = |list: Option<&Vec<String>>| -> Result<Vec<u16>, String> {
            list.into_iter().flatten().map(state_id).collect()
        };
        let checked = self.checked.contains(&(state, index));
        let kind = if let Some(callback) = &rule.callback {
            let function = self.callbacks.get(callback).ok_or(format!(
                "callback {callback} needs a hand-written replacement"
            ))?;
            let slots = self.slots(regex, checked)?;
            let args = arguments(self, rule.args.as_ref(), states)?;
            model::Kind::Callback(function.clone(), slots, args)
        } else if let Some(token) = &rule.token {
            model::Kind::Token(self.token(token)?)
        } else if let Some(using) = &rule.using {
            model::Kind::Using(self.using(using, rule.state.as_ref(), &stack)?)
        } else if let Some(groups) = &rule.groups {
            if groups.len() > regex.groups as usize {
                return Err("bygroups with more actions than groups".into());
            }
            let slots = self.slots(regex, checked)?;
            let mut list = Vec::with_capacity(groups.len());
            for group in groups {
                list.push(match group {
                    Group::Skip(false) => model::Group::Skip,
                    Group::Skip(true) => return Err("bad group action true".into()),
                    Group::Token(token) => model::Group::Token(self.token(token)?),
                    Group::Using { using, state } => {
                        model::Group::Using(self.using(using, state.as_ref(), &stack)?)
                    }
                    Group::Callback { callback, args } => {
                        let function = self.callbacks.get(callback).ok_or(format!(
                            "callback {callback} needs a hand-written replacement"
                        ))?;
                        // As `bygroups` calls it, with the group as its match,
                        // in any lexer.
                        let function = function.clone();
                        model::Group::Callback(function, arguments(self, args.as_ref(), states)?)
                    }
                });
            }
            model::Kind::Groups(slots, list)
        } else {
            model::Kind::Nothing
        };
        let pop = rule
            .pop
            .map(|n| u32::try_from(n).map_err(|_| "pop too far"))
            .transpose()?;
        let pushes = rule.push.as_deref().unwrap_or_default();
        let mut push = Vec::with_capacity(pushes.len());
        for (i, name) in pushes.iter().enumerate() {
            push.push(match name.as_str() {
                "#pop" => model::Push::Pop,
                "#push" => model::Push::PushTop,
                name => {
                    let target = state_id(&name.to_owned())?;
                    match self.popped.get(name) {
                        // The last state pushed, which would pop itself right
                        // away (its default rule) unless the next character
                        // is one its other rules need, is pushed only then.
                        Some(&ascii) if i + 1 == pushes.len() => model::Push::Unless(target, ascii),
                        _ => model::Push::State(target),
                    }
                }
            });
        }
        Ok(model::Action { kind, pop, push })
    }

    /// The program of a rule with groups (for `engine::captures` and
    /// `engine::backtrack` in the library).
    fn prog(&mut self, nfa: &Nfa, groups: u32) -> Result<u16, String> {
        // Splits in two, the further targets in added steps.
        let mut insts: Vec<Step> = Vec::with_capacity(nfa.insts.len());
        let mut extra: Vec<Step> = Vec::new();
        let base = nfa.insts.len();
        for inst in &nfa.insts {
            insts.push(match inst {
                Inst::Set(set, next) => Step::Set(*set, *next),
                Inst::Save(slot, next) => Step::Save(*slot as usize, *next),
                Inst::Look(look, next) => Step::Look(*look, *next),
                Inst::Backref(group, ignore_case, next) => {
                    Step::Backref(*group as usize, *ignore_case, *next)
                }
                Inst::SubLook(negate, body, next) => Step::SubLook(*negate, *body, *next),
                Inst::Cond(group, yes, no) => Step::Cond(*group as usize, *yes, *no),
                Inst::Match(_) => Step::Match,
                Inst::Fail => Step::Fail,
                Inst::Split(targets) => match targets.as_slice() {
                    [] => Step::Fail,
                    [only] => Step::Split(*only, *only),
                    [first, rest @ ..] => {
                        let mut second = rest.last().copied().unwrap_or(*first);
                        for &target in rest.iter().rev().skip(1) {
                            extra.push(Step::Split(target, second));
                            second = base + extra.len() - 1;
                        }
                        Step::Split(*first, second)
                    }
                },
            });
        }
        insts.extend(extra);
        if insts.len() >= usize::from(u16::MAX) {
            return Err("automaton of the groups too large".into());
        }
        let settled = settled(&insts, 2 * (groups as usize + 1));
        let mut out = Vec::with_capacity(insts.len());
        for inst in &insts {
            out.push(match *inst {
                Step::Set(set, next) => {
                    let set = nfa.sets.get(set).ok_or("bad set")?;
                    model::Inst::Set(self.set(set)?, id(next)?)
                }
                Step::Split(a, b) => model::Inst::Split(id(a)?, id(b)?),
                Step::Save(slot, next) => model::Inst::Save(id(slot)?, id(next)?),
                Step::Look(look, next) => model::Inst::Look(id(look)?, id(next)?),
                Step::Backref(group, ignore_case, next) => {
                    model::Inst::Backref(id(group)?, ignore_case, id(next)?)
                }
                Step::SubLook(negate, body, next) => {
                    model::Inst::SubLook(negate, id(body)?, id(next)?)
                }
                Step::Cond(group, yes, no) => model::Inst::Cond(id(group)?, id(yes)?, id(no)?),
                Step::Match => model::Inst::Match,
                Step::Fail => model::Inst::Fail,
            });
        }
        let p = id(self.model.progs.len())?;
        self.model.progs.push(model::Prog {
            start: id(nfa.start)?,
            slots: id(2 * (groups as usize + 1))?,
            insts: out,
            settled,
            ascii: None,
        });
        Ok(p)
    }

    /// The looks: tests of a character, or automata of lookarounds.
    fn lookarounds(&mut self) -> Result<(), String> {
        let mut i = 0;
        while let Some(def) = self.looks.defs.get(i).cloned() {
            let look = match def {
                LookDef::Assert(assert) => match assert {
                    Assert::TextStart => model::Look::TextStart,
                    Assert::LineStart => model::Look::LineStart,
                    Assert::TextEnd => model::Look::TextEnd,
                    Assert::TextEndOrFinalNewline => model::Look::TextEndOrFinalNewline,
                    Assert::LineEnd => model::Look::LineEnd,
                    Assert::Boundary { ascii } => model::Look::Boundary(ascii, false),
                    Assert::NotBoundary { ascii } => model::Look::Boundary(ascii, true),
                },
                LookDef::Around {
                    node,
                    ahead,
                    negate,
                } => {
                    if let Node::Set(set) = &node {
                        let set = self.set(set)?;
                        if ahead {
                            model::Look::Next(set, negate)
                        } else {
                            model::Look::Prev(set, negate)
                        }
                    } else if let Some(seqs) = sequences(&node) {
                        // A few short sequences: tested as they are.
                        let behind = if ahead {
                            None
                        } else {
                            Some(nfa::fixed_width(&node).ok_or("lookbehind of variable width")?)
                        };
                        let mut list = Vec::with_capacity(seqs.len());
                        for seq in seqs {
                            let mut steps = Vec::with_capacity(seq.len());
                            for step in seq {
                                steps.push(match step {
                                    SeqStep::Char(set) => model::Step::Char(self.set(&set)?),
                                    SeqStep::LineEnd => model::Step::LineEnd,
                                    SeqStep::TextEnd => model::Step::TextEnd,
                                });
                            }
                            list.push(steps);
                        }
                        model::Look::Seqs(list, behind, negate)
                    } else {
                        let width = if ahead {
                            0
                        } else {
                            nfa::fixed_width(&node).ok_or("lookbehind of variable width")?
                        };
                        let nfa = nfa::build(&[&node], &mut self.looks, false)?;
                        let dfa = dfa::build(&nfa, &self.looks, dfa::MAX_KERNELS)?;
                        let table = self.dfa(&dfa)?;
                        if ahead {
                            model::Look::Ahead(table, negate)
                        } else {
                            model::Look::Behind(width, table, negate)
                        }
                    }
                }
            };
            self.model.looks.push(look);
            i += 1;
        }
        Ok(())
    }
}

/// A piece of a rule whose groups follow from its match (`engine::Piece`).
enum Piece {
    Fixed(u32, u32),
    Run(u32, CharSet, Option<u32>),
    Rest(u32),
    /// The rest, from an optional group that cannot match nothing: it took
    /// no part in the match if the rest is empty.
    Maybe(u32),
    /// A group whose bounds are those of the next pieces (that many).
    Span(u32, u32),
}

/// The pieces of a pattern that is a sequence of groups and other pieces
/// whose bounds follow from the match, if it is one: from the start, pieces
/// of fixed width and runs of a set that what follows cannot start with (or
/// greedy runs that Python's regular expression takes whole: before what
/// can match nothing anywhere, see [`always_empty`], or right before the
/// rest, where it can do without their characters, see [`sheds`]); then at
/// most one other piece; then pieces of fixed width and runs of a set that
/// what comes before cannot end with (found from the end). Where that
/// fails, any part is a run of the characters it can match, and then a
/// group of such pieces before the rest is a span of them (only then: the
/// rest costs nothing, a run or a span's pieces a look at each of their
/// characters). Where all that fails, the same for matches of ASCII
/// characters only (true then): the sets of the runs and what is around
/// them need to be apart only there (as `\s` and `\w` are).
fn layout(node: &Node) -> Option<(Vec<Piece>, bool)> {
    [false, true].into_iter().find_map(|ascii| {
        let fit = |any, spread| layout_with(node, Fit { any, spread, ascii });
        fit(false, false)
            .or_else(|| fit(true, false))
            .or_else(|| fit(true, true))
            .map(|pieces| (pieces, ascii))
    })
}

/// What [`layout_with`] may do: any part is a run of its characters if
/// `any` (see [`as_run`]); groups of simple pieces are spread into them if
/// `spread`; the sets of runs need to be apart from what is around them only
/// on ASCII characters if `ascii`.
#[derive(Clone, Copy)]
struct Fit {
    any: bool,
    spread: bool,
    ascii: bool,
}

/// [`layout`], as `fit` allows.
fn layout_with(node: &Node, fit: Fit) -> Option<Vec<Piece>> {
    let Fit { any, spread, ascii } = fit;
    let items = match node {
        Node::Concat(items) => items.as_slice(),
        node => std::slice::from_ref(node),
    };
    let flat = spread_groups(items, any, spread)?;
    let nodes: Vec<&Node> = flat.iter().map(|f| f.node).collect();
    let mut pieces = Vec::with_capacity(flat.len());
    let mut rest = false;
    // The pieces still to come of the current span.
    let mut in_span = 0;
    for (i, &Flat { node: item, span }) in flat.iter().enumerate() {
        if let Some((group, count)) = span {
            if rest {
                return None;
            }
            pieces.push(Piece::Span(group, count));
            in_span = count;
        }
        let spanned = in_span > 0;
        in_span = in_span.saturating_sub(1);
        if let Node::Repeat {
            node,
            min: 0,
            max: Some(1),
            ..
        } = item
            && let Node::Group(group, inner) = &**node
            && !has_group(inner)
            && !first_of(inner).1
        {
            if rest || spanned {
                return None;
            }
            rest = true;
            pieces.push(Piece::Maybe(*group));
            continue;
        }
        let (group, inner) = match item {
            Node::Group(i, inner) => (*i, &**inner),
            item => (0, item),
        };
        if has_group(inner) {
            return None;
        }
        let zero_width = matches!(inner, Node::Look { .. } | Node::Assert(_));
        if zero_width && group != 0 {
            return None;
        }
        let width = if zero_width {
            Some(0)
        } else {
            nfa::fixed_width(inner)
        };
        if let Some(width) = width {
            if width >= u32::from(NONE) {
                return None;
            }
            pieces.push(Piece::Fixed(group, width));
            continue;
        }
        if let Some((set, max, greedy)) = as_run(inner, any) {
            // Before the rest, what follows must not start with the set (or
            // be the rest, which can do without its characters); after it,
            // what comes before must not end with it.
            let apart = if rest {
                last_of_seq(nodes.get(..i).unwrap_or_default())
            } else {
                first_of_seq(nodes.get(i + 1..).unwrap_or_default())
            };
            let after = nodes.get(i + 1..).unwrap_or_default();
            let before_rest = !rest
                && greedy
                && (after.iter().all(|node| always_empty(node))
                    || nodes.get(i + 1).is_some_and(|next| sheds(next, &set))
                        && flat.get(i + 1).is_some_and(|f| f.span.is_none()));
            let mut common = apart.intersect(&set);
            if ascii {
                common = common.intersect(&CharSet::range(0, 0x7f));
            }
            if common.ranges().is_empty() || before_rest {
                pieces.push(Piece::Run(group, set, max));
                continue;
            }
        }
        if rest || spanned {
            return None;
        }
        rest = true;
        pieces.push(Piece::Rest(group));
    }
    if !rest {
        last_run_as_rest(&mut pieces);
    }
    Some(pieces)
}

/// Makes the last run of a layout without a rest, with only fixed pieces
/// after it (and not in a span), the rest: that costs nothing, a run a look
/// at each of its characters.
fn last_run_as_rest(pieces: &mut [Piece]) {
    let Some(k) = pieces
        .iter()
        .rposition(|piece| !matches!(piece, Piece::Fixed(..)))
    else {
        return;
    };
    let in_span = pieces
        .iter()
        .take(k)
        .enumerate()
        .any(|(j, piece)| matches!(*piece, Piece::Span(_, count) if k <= j + count as usize));
    if !in_span
        && let Some(last) = pieces.get_mut(k)
        && let Piece::Run(group, ..) = *last
    {
        *last = Piece::Rest(group);
    }
}

/// The set, the most characters (if limited) and the greediness of the run
/// that `node` is, for its bounds: a repeat of a set; or one character of a
/// subset of it, then a repeat of it (`[a-zA-Z_]\w*`), whose bounds in a
/// match are those of a run of the set; or if `any`, anything, as a run of
/// the characters it can match (`\d+(?:_\d+)*`), whose bounds in a match are
/// those of a run of them if what follows cannot start with one (taken as
/// not greedy: [`sheds`] needs a repeat).
fn as_run(node: &Node, any: bool) -> Option<(CharSet, Option<u32>, bool)> {
    fn repeat(node: &Node) -> Option<(&CharSet, Option<u32>, bool)> {
        match node {
            Node::Repeat {
                node, max, greedy, ..
            } => match &**node {
                Node::Set(set) => Some((set, *max, *greedy)),
                _ => None,
            },
            _ => None,
        }
    }
    if let Some((set, max, greedy)) = repeat(node) {
        return Some((set.clone(), max, greedy));
    }
    if let Node::Concat(items) = node
        && let [head, tail] = items.as_slice()
        && nfa::fixed_width(head) == Some(1)
        && let Some((set, max, greedy)) = repeat(tail)
        && first_of(head).0.intersect(set) == first_of(head).0
    {
        return Some((set.clone(), max.map(|m| m.saturating_add(1)), greedy));
    }
    if any {
        return Some((alphabet(node)?, None, false));
    }
    None
}

/// The characters that a match of `node` consists of, if it has no groups
/// or backreferences.
fn alphabet(node: &Node) -> Option<CharSet> {
    match node {
        Node::Empty | Node::Fail | Node::Assert(_) | Node::Look { .. } => Some(CharSet::empty()),
        Node::Set(set) => Some(set.clone()),
        Node::Concat(items) | Node::Alt(items) => {
            items.iter().try_fold(CharSet::empty(), |all, item| {
                Some(all.union(&alphabet(item)?))
            })
        }
        Node::Repeat { node, .. } => alphabet(node),
        Node::Group(..) | Node::Backref(..) | Node::Cond { .. } => None,
    }
}

/// An item of a sequence for [`layout`]: a node, and the span of a group
/// that starts with it (its group, and its number of items).
struct Flat<'a> {
    node: &'a Node,
    span: Option<(u32, u32)>,
}

/// The items of a sequence, with the groups of simple pieces (of fixed
/// width or runs, see [`as_run`] for `any`; but not of fixed width in all,
/// which is one piece) spread into them, if `spread`.
fn spread_groups(items: &[Node], any: bool, spread: bool) -> Option<Vec<Flat<'_>>> {
    let simple = |n: &Node| nfa::fixed_width(n).is_some() || as_run(n, any).is_some();
    let mut flat = Vec::with_capacity(items.len());
    for item in items {
        if spread
            && let Node::Group(group, inner) = item
            && let Node::Concat(sub) = &**inner
            && sub.len() > 1
            && !has_group(inner)
            && nfa::fixed_width(inner).is_none()
            && sub.iter().all(simple)
        {
            let count = u32::try_from(sub.len()).ok()?;
            for (k, node) in sub.iter().enumerate() {
                let span = (k == 0).then_some((*group, count));
                flat.push(Flat { node, span });
            }
        } else {
            flat.push(Flat {
                node: item,
                span: None,
            });
        }
    }
    Some(flat)
}

/// Whether a match of `node` that starts with a character of `set` is that
/// character and another match (so that a greedy run of the set before it
/// takes what Python's regular expression would: the rest still matches
/// after the longest run). Each alternative starts with a greedy run of a
/// superset of `set`, with nothing after it that can start with `set`; or
/// is a repeat of such a thing that cannot match nothing.
fn sheds(node: &Node, set: &CharSet) -> bool {
    match node {
        Node::Group(_, inner) => sheds(inner, set),
        Node::Alt(items) => items.iter().all(|item| sheds(item, set)),
        Node::Concat(items) => match items.split_first() {
            Some((
                Node::Repeat {
                    node,
                    min: 0,
                    max: None,
                    ..
                },
                after,
            )) => {
                matches!(&**node, Node::Set(s) if s.intersect(set) == *set)
                    && first(after).intersect(set).ranges().is_empty()
            }
            _ => false,
        },
        Node::Repeat { node, min, .. } => *min >= 1 && sheds(node, set) && !first_of(node).1,
        _ => false,
    }
}

/// Whether `node` can match nothing anywhere (with no test of what is
/// around): after a greedy run, Python's regular expression takes all of
/// it if what follows is such.
fn always_empty(node: &Node) -> bool {
    match node {
        Node::Empty => true,
        Node::Concat(items) => items.iter().all(always_empty),
        Node::Alt(items) => items.iter().any(always_empty),
        Node::Repeat { node, min, .. } => *min == 0 || always_empty(node),
        Node::Group(_, node) => always_empty(node),
        Node::Set(_)
        | Node::Assert(_)
        | Node::Look { .. }
        | Node::Fail
        | Node::Backref(..)
        | Node::Cond { .. } => false,
    }
}

/// [`first`] of a sequence of references.
fn first_of_seq(items: &[&Node]) -> CharSet {
    let mut out = CharSet::empty();
    for item in items {
        let (set, nullable) = first_of(item);
        out = out.union(&set);
        if !nullable {
            break;
        }
    }
    out
}

/// [`last`] of a sequence of references.
fn last_of_seq(items: &[&Node]) -> CharSet {
    let mut out = CharSet::empty();
    for item in items.iter().rev() {
        let (set, nullable) = last_of(item);
        out = out.union(&set);
        if !nullable {
            break;
        }
    }
    out
}

/// The characters that a match of the sequence can end with (all of them
/// before zero-width pieces and pieces that may match nothing).
fn last(items: &[Node]) -> CharSet {
    let mut out = CharSet::empty();
    for item in items.iter().rev() {
        let (set, nullable) = last_of(item);
        out = out.union(&set);
        if !nullable {
            break;
        }
    }
    out
}

/// The characters a match of `node` can end with, and whether it can match
/// nothing.
pub(crate) fn last_of(node: &Node) -> (CharSet, bool) {
    match node {
        Node::Concat(items) => {
            let set = last(items);
            (set, items.iter().all(|item| first_of(item).1))
        }
        Node::Group(_, inner) => last_of(inner),
        Node::Alt(items) => {
            items
                .iter()
                .fold((CharSet::empty(), false), |(set, nullable), item| {
                    let (s, n) = last_of(item);
                    (set.union(&s), nullable || n)
                })
        }
        Node::Repeat { node, min, .. } => {
            let (set, nullable) = last_of(node);
            (set, nullable || *min == 0)
        }
        node => first_of(node),
    }
}

/// The characters that a match of the sequence can start with (all of
/// them past zero-width pieces and pieces that may match nothing).
fn first(items: &[Node]) -> CharSet {
    let mut out = CharSet::empty();
    for item in items {
        let (set, nullable) = first_of(item);
        out = out.union(&set);
        if !nullable {
            break;
        }
    }
    out
}

/// The characters a match of `node` can start with, and whether it can
/// match nothing.
pub(crate) fn first_of(node: &Node) -> (CharSet, bool) {
    match node {
        Node::Empty | Node::Assert(_) | Node::Look { .. } => (CharSet::empty(), true),
        Node::Fail => (CharSet::empty(), false),
        Node::Backref(..) => (CharSet::full(), true),
        Node::Cond { yes, no, .. } => {
            let (a, m) = first_of(yes);
            let (b, n) = first_of(no);
            (a.union(&b), m || n)
        }
        Node::Set(set) => (set.clone(), false),
        Node::Group(_, inner) => first_of(inner),
        Node::Concat(items) => {
            let set = first(items);
            (set, items.iter().all(|item| first_of(item).1))
        }
        Node::Alt(items) => {
            items
                .iter()
                .fold((CharSet::empty(), false), |(set, nullable), item| {
                    let (s, n) = first_of(item);
                    (set.union(&s), nullable || n)
                })
        }
        Node::Repeat { node, min, .. } => {
            let (set, nullable) = first_of(node);
            (set, nullable || *min == 0)
        }
    }
}

/// Whether the pattern has a backreference or a conditional group (which
/// only the backtracking matcher matches).
pub(crate) fn has_backref(node: &Node) -> bool {
    match node {
        Node::Backref(..) | Node::Cond { .. } => true,
        Node::Concat(items) | Node::Alt(items) => items.iter().any(has_backref),
        Node::Repeat { node, .. } | Node::Look { node, .. } | Node::Group(_, node) => {
            has_backref(node)
        }
        Node::Empty | Node::Set(_) | Node::Assert(_) | Node::Fail => false,
    }
}

/// How a rule is in the automaton of its state.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Gate {
    /// As it is.
    No,
    /// As a gate (checked by the backtracking matcher): its first pieces
    /// (see [`prefix`]), whose threads need no order among them, or with
    /// none, its start (see [`gate`]).
    Prefix(usize),
    /// As a gate for a list of words (see [`word_gate`]): the pattern with
    /// a run of their characters in place of the list, and the words if a
    /// lookup in them checks it (else the backtracking matcher does).
    Words(Box<Node>, Option<Vec<String>>),
    /// The rule without its large bounds, otherwise as it is: where its
    /// match is no longer than the least of them (see [`least_bound`]), it
    /// is the rule's match too, and needs no check.
    Unbounded,
}

/// The rules of a state as its automaton has them, and the automaton (see
/// [`Emitter::gates`]).
type Gated = (Vec<Node>, Vec<bool>, Vec<Gate>, Dfa);

/// The most kernels of the automaton of a state with gates.
const GATED_KERNELS: usize = 4000;

/// The number of pieces of a pattern (see [`prefix`]).
fn pieces(node: &Node) -> usize {
    match node {
        Node::Concat(items) => items.len(),
        _ => 1,
    }
}

/// The first `n` pieces of a pattern (a sequence), without large bounds,
/// which match where it matches.
fn prefix(node: &Node, n: usize) -> Node {
    match node {
        Node::Concat(items) => Node::Concat(items.iter().take(n).map(unbounded).collect()),
        node => unbounded(node),
    }
}

/// The least upper bound of a repeat that is large: an automaton counts up
/// to it, for each way that the other rules of its state go on meanwhile.
const LARGE_BOUND: u32 = 32;

/// Whether a pattern has a repeat with a large bound that [`unbounded`]
/// drops.
fn has_large_bound(node: &Node) -> bool {
    match node {
        Node::Concat(items) | Node::Alt(items) => items.iter().any(has_large_bound),
        Node::Repeat { node, max, .. } => {
            max.is_some_and(|max| max >= LARGE_BOUND) || has_large_bound(node)
        }
        Node::Group(_, node) => has_large_bound(node),
        _ => false,
    }
}

/// The least of a pattern's large bounds, where a match of the pattern
/// without them (see [`unbounded`]) of at most as many bytes is its match
/// too: each time round a repeat takes a character, so none goes past its
/// bound in it, and the ways to match that come before it fail with the
/// bounds as without. None if a repeat may match nothing, or the pattern
/// refers to its groups.
fn least_bound(node: &Node) -> Option<u16> {
    /// Lowers `least` to the bounds in `node`, a part of `root`; false if a
    /// repeat with one may match nothing.
    fn lower(node: &Node, root: &Node, least: &mut u32) -> bool {
        match node {
            Node::Concat(items) | Node::Alt(items) => {
                items.iter().all(|item| lower(item, root, least))
            }
            Node::Repeat { node, max, .. } => {
                let large = max.filter(|&max| max >= LARGE_BOUND);
                *least = large.unwrap_or(u32::MAX).min(*least);
                (large.is_none() || !may_be_empty(node, root, 0)) && lower(node, root, least)
            }
            Node::Group(_, node) => lower(node, root, least),
            _ => true,
        }
    }
    let mut least = u32::MAX;
    (!has_backref(node) && lower(node, node, &mut least) && least < u32::MAX)
        .then(|| u16::try_from(least).unwrap_or(u16::MAX))
}

/// A pattern without its large bounds (`.{1,500}` as `.+`), which matches
/// where it matches. Those in lookarounds stay: without them, a negated one
/// would match less.
fn unbounded(node: &Node) -> Node {
    match node {
        Node::Concat(items) => Node::Concat(items.iter().map(unbounded).collect()),
        Node::Alt(items) => Node::Alt(items.iter().map(unbounded).collect()),
        Node::Group(i, node) => Node::Group(*i, Box::new(unbounded(node))),
        Node::Repeat {
            node,
            min,
            max,
            greedy,
        } => Node::Repeat {
            node: Box::new(unbounded(node)),
            min: *min,
            max: max.filter(|&max| max < LARGE_BOUND),
            greedy: *greedy,
        },
        node => node.clone(),
    }
}

/// The number of repeats without bound of a pattern.
fn repeats(node: &Node) -> usize {
    match node {
        Node::Concat(items) | Node::Alt(items) => items.iter().map(repeats).sum(),
        Node::Repeat { node, max, .. } => usize::from(max.is_none()) + repeats(node),
        Node::Look { node, .. } | Node::Group(_, node) => repeats(node),
        _ => 0,
    }
}

/// The size of the syntax tree of a pattern (repeats counted as often as
/// they repeat at least, once more if they may repeat further).
fn size(node: &Node) -> usize {
    match node {
        Node::Concat(items) | Node::Alt(items) => items.iter().map(size).sum::<usize>() + 1,
        Node::Repeat { node, min, max, .. } => {
            let times = (*min as usize).max(1) + usize::from(*max != Some(*min));
            size(node).saturating_mul(times.min(64))
        }
        Node::Look { node, .. } | Node::Group(_, node) => size(node) + 1,
        _ => 1,
    }
}

/// A pattern without backreferences that matches the start of every match
/// of `node` (where `node` matches, it matches): what comes before the first
/// backreference, or, for a pattern without, up to its first piece that is
/// not of width zero. The automaton of a state has it in place of the rule;
/// if it wins, the backtracking matcher checks the rule.
fn gate(node: &Node) -> Node {
    if !has_backref(node) {
        return match node {
            Node::Concat(items) => {
                let mut out = Vec::new();
                for item in items {
                    out.push(item.clone());
                    if nfa::fixed_width(item) != Some(0) {
                        break;
                    }
                }
                Node::Concat(out)
            }
            node => node.clone(),
        };
    }
    match node {
        Node::Concat(items) => {
            let mut out = Vec::new();
            for item in items {
                if has_backref(item) {
                    out.push(gate(item));
                    break;
                }
                out.push(item.clone());
            }
            Node::Concat(out)
        }
        Node::Alt(items) => Node::Alt(items.iter().map(gate).collect()),
        Node::Group(i, inner) => Node::Group(*i, Box::new(gate(inner))),
        Node::Repeat { node, min, .. } if *min > 0 => gate(node),
        _ => Node::Empty,
    }
}

/// The most words of a word gate.
const MAX_WORDS: usize = 60_000;

/// The fewest characters of the words of a list that a word gate is for.
const MIN_LIST_CHARS: usize = 200;

/// A rule with a long list of words in it (Pygments' `words(...)`): the
/// pattern with a run of the characters of the words in place of the list
/// (which matches wherever the rule does, so the automaton finds the rule
/// where it may match), and the words if a lookup in them checks the
/// match, else the backtracking matcher does. A lookup does where the rule
/// is the list of words of word characters and a word boundary after it
/// (`words(..., suffix=r'\b')`), with only assertions besides: where a
/// word of such a list matches, it is the whole run of word characters.
fn word_gate(node: &Node) -> Option<(Node, Option<Vec<String>>)> {
    let items = match node {
        Node::Concat(items) => items.clone(),
        node => vec![node.clone()],
    };
    // The piece with the longest list.
    let (i, mut words) = items
        .iter()
        .enumerate()
        .filter(|(_, n)| nfa::fixed_width(n) != Some(0))
        .filter_map(|(j, n)| Some((j, finite(n)?)))
        .filter(|(_, w)| w.len() >= 2 && w.iter().map(String::len).sum::<usize>() >= MIN_LIST_CHARS)
        .max_by_key(|(_, w)| w.iter().map(String::len).sum::<usize>())?;
    if words.iter().any(String::is_empty) {
        return None;
    }
    words.sort();
    words.dedup();
    let alone = items
        .iter()
        .enumerate()
        .all(|(j, n)| j == i || nfa::fixed_width(n) == Some(0));
    let lookup = match items.get(i + 1) {
        Some(Node::Assert(Assert::Boundary { ascii })) if alone => {
            let flags = Flags {
                ascii: *ascii,
                ..Flags::default()
            };
            let word = match parse::parse(r"\w", flags).ok()?.node {
                Node::Set(set) => Some(set),
                Node::Concat(items) => match items.as_slice() {
                    [Node::Set(set)] => Some(set.clone()),
                    _ => None,
                },
                _ => None,
            };
            word.filter(|word| {
                words
                    .iter()
                    .all(|w| w.chars().all(|c| word.contains(u32::from(c))))
            })
        }
        _ => None,
    };
    let chars = lookup.clone().unwrap_or_else(|| {
        CharSet::from_ranges(
            words
                .iter()
                .flat_map(|w| w.chars())
                .map(|c| (u32::from(c), u32::from(c))),
        )
    });
    let mut gated = items;
    if let Some(item) = gated.get_mut(i) {
        *item = Node::Repeat {
            node: Box::new(Node::Set(chars)),
            min: 1,
            max: None,
            greedy: true,
        };
    }
    Some((Node::Concat(gated), lookup.map(|_| words)))
}

/// The strings that `node` matches, if they are few ([`MAX_WORDS`] at most)
/// and it has no assertions.
fn finite(node: &Node) -> Option<Vec<String>> {
    let out = match node {
        Node::Empty => vec![String::new()],
        Node::Set(set) => {
            let n: u32 = set.ranges().iter().map(|&(lo, hi)| hi - lo + 1).sum();
            if n > 64 {
                return None;
            }
            let mut chars = Vec::new();
            for &(lo, hi) in set.ranges() {
                for c in lo..=hi {
                    chars.push(char::from_u32(c)?.to_string());
                }
            }
            chars
        }
        Node::Group(_, inner) => finite(inner)?,
        Node::Alt(items) => {
            let mut all = Vec::new();
            for item in items {
                all.extend(finite(item)?);
                if all.len() > MAX_WORDS {
                    return None;
                }
            }
            all
        }
        Node::Concat(items) => {
            let mut all = vec![String::new()];
            for item in items {
                let next = finite(item)?;
                if all.len().saturating_mul(next.len()) > MAX_WORDS {
                    return None;
                }
                all = all
                    .iter()
                    .flat_map(|a| next.iter().map(move |b| format!("{a}{b}")))
                    .collect();
            }
            all
        }
        Node::Repeat {
            node,
            min,
            max: Some(max),
            ..
        } if *max <= 4 => {
            let one = finite(node)?;
            let mut all = Vec::new();
            let mut times = vec![String::new()];
            for k in 0..=*max {
                if k >= *min {
                    all.extend(times.iter().cloned());
                }
                if times.len().saturating_mul(one.len()) > MAX_WORDS {
                    return None;
                }
                times = times
                    .iter()
                    .flat_map(|a| one.iter().map(move |b| format!("{a}{b}")))
                    .collect();
            }
            all
        }
        _ => return None,
    };
    (out.len() <= MAX_WORDS).then_some(out)
}

/// The rule that matches nothing and gives nothing (Pygments' `default`),
/// if a state has one, and the ASCII characters (a bit each) that one of
/// the rules before it needs at the position to match, if they all need
/// one: where there is another character, or none, the default rule wins.
fn default_shortcut(rules: &[Rule], regexes: &[parse::Regex]) -> Option<(usize, u128)> {
    let d = regexes.iter().position(|r| {
        matches!(&r.node, Node::Empty) || matches!(&r.node, Node::Concat(v) if v.is_empty())
    })?;
    let rule = rules.get(d)?;
    if rule.token.is_some()
        || rule.callback.is_some()
        || rule.groups.is_some()
        || rule.using.is_some()
    {
        return None;
    }
    let mut needed = CharSet::empty();
    for regex in regexes.get(..d)? {
        needed = needed.union(&needs(&regex.node)?);
    }
    let mut ascii = 0u128;
    for c in 0..128u32 {
        if needed.contains(c) {
            ascii |= 1 << c;
        }
    }
    Some((d, ascii))
}

/// The characters that must be at the position for `node` to match there,
/// if it cannot match without one (a superset).
fn needs(node: &Node) -> Option<CharSet> {
    match node {
        Node::Concat(items) => {
            let mut out = CharSet::empty();
            for item in items {
                if zero_width(item) {
                    // A lookahead that needs a character needs it here; other
                    // assertions need nothing of it.
                    if let Some(set) = needs(item) {
                        return Some(out.union(&set));
                    }
                    continue;
                }
                let (set, nullable) = first_of(item);
                out = out.union(&set);
                if !nullable {
                    return Some(out);
                }
            }
            None
        }
        Node::Alt(items) => items
            .iter()
            .try_fold(CharSet::empty(), |out, item| Some(out.union(&needs(item)?))),
        Node::Look {
            node,
            ahead: true,
            negate: false,
        } => needs(node),
        Node::Fail => Some(CharSet::empty()),
        Node::Empty | Node::Assert(_) | Node::Look { .. } | Node::Backref(..) => None,
        node => {
            let (set, nullable) = first_of(node);
            (!nullable).then_some(set)
        }
    }
}

/// A step of a sequence of a lookaround (see [`sequences`]).
#[derive(Clone)]
enum SeqStep {
    Char(CharSet),
    LineEnd,
    TextEnd,
}

/// The most sequences and steps that [`sequences`] makes of a pattern.
const MAX_SEQS: usize = 8;
const MAX_STEPS: usize = 8;

/// The pattern as a few short sequences of characters of sets and of line
/// or text ends, one of which it matches (if it is one).
fn sequences(node: &Node) -> Option<Vec<Vec<SeqStep>>> {
    let out = match node {
        Node::Empty => vec![Vec::new()],
        Node::Set(set) => vec![vec![SeqStep::Char(set.clone())]],
        Node::Assert(Assert::LineEnd) => vec![vec![SeqStep::LineEnd]],
        Node::Assert(Assert::TextEnd) => vec![vec![SeqStep::TextEnd]],
        Node::Group(_, inner) => sequences(inner)?,
        Node::Alt(items) => {
            let mut out = Vec::new();
            for item in items {
                out.extend(sequences(item)?);
            }
            out
        }
        Node::Concat(items) => {
            let mut out = vec![Vec::new()];
            for item in items {
                let next = sequences(item)?;
                let mut product = Vec::new();
                for a in &out {
                    for b in &next {
                        let mut seq: Vec<SeqStep> = a.clone();
                        seq.extend(b.iter().cloned());
                        product.push(seq);
                    }
                }
                if product.len() > MAX_SEQS {
                    return None;
                }
                out = product;
            }
            out
        }
        Node::Repeat {
            node,
            min,
            max: Some(max),
            ..
        } if *max <= 2 => {
            let one = sequences(node)?;
            let mut out = Vec::new();
            for times in *min..=*max {
                let mut seqs = vec![Vec::new()];
                for _ in 0..times {
                    let mut product = Vec::new();
                    for a in &seqs {
                        for b in &one {
                            let mut seq: Vec<SeqStep> = a.clone();
                            seq.extend(b.iter().cloned());
                            product.push(seq);
                        }
                    }
                    if product.len() > MAX_SEQS {
                        return None;
                    }
                    seqs = product;
                }
                out.extend(seqs);
            }
            out
        }
        _ => return None,
    };
    (out.len() <= MAX_SEQS && out.iter().all(|s| s.len() <= MAX_STEPS)).then_some(out)
}

/// The most nodes of what follows lookbehinds that [`guard`] tests first.
const GUARD_SIZE: usize = 16;

/// The pattern with a test of what follows its start first, if it starts
/// with lookbehinds of more than a character (tested at the position by
/// automata of their own) and what follows them is small: `L R` matches
/// where `(?=R) L R` matches, and where `R` does not match (mostly), the
/// lookbehinds need not be tested (Ruby's regular expression literals after
/// some twenty words, at every token after a space).
fn guard(node: &Node) -> Node {
    let Node::Concat(items) = node else {
        return node.clone();
    };
    let Some((first, rest)) = items.split_first() else {
        return node.clone();
    };
    let rest = Node::Concat(rest.iter().map(without_groups).collect());
    if !zero_width(first)
        || !long_lookbehind(first)
        || size(&rest) > GUARD_SIZE
        || has_look(&rest)
        || has_backref(&rest)
    {
        return node.clone();
    }
    let mut guarded = vec![Node::Look {
        node: Box::new(rest),
        ahead: true,
        negate: false,
    }];
    guarded.extend(items.iter().cloned());
    Node::Concat(guarded)
}

/// Whether the pattern never consumes a character (and has no groups).
fn zero_width(node: &Node) -> bool {
    match node {
        Node::Empty | Node::Assert(_) | Node::Look { .. } => true,
        Node::Concat(items) | Node::Alt(items) => items.iter().all(zero_width),
        _ => false,
    }
}

/// Whether the pattern has a lookbehind of more than one character.
fn long_lookbehind(node: &Node) -> bool {
    match node {
        Node::Look {
            node, ahead: false, ..
        } => nfa::fixed_width(node) != Some(1),
        Node::Concat(items) | Node::Alt(items) => items.iter().any(long_lookbehind),
        _ => false,
    }
}

/// Whether the pattern has a lookaround or an assertion.
fn has_look(node: &Node) -> bool {
    match node {
        Node::Look { .. } | Node::Assert(_) => true,
        Node::Concat(items) | Node::Alt(items) => items.iter().any(has_look),
        Node::Repeat { node, .. } | Node::Group(_, node) => has_look(node),
        Node::Cond { yes, no, .. } => has_look(yes) || has_look(no),
        Node::Empty | Node::Set(_) | Node::Fail | Node::Backref(..) => false,
    }
}

/// The pattern with its groups as plain parentheses.
fn without_groups(node: &Node) -> Node {
    match node {
        Node::Group(_, inner) => without_groups(inner),
        Node::Concat(items) => Node::Concat(items.iter().map(without_groups).collect()),
        Node::Alt(items) => Node::Alt(items.iter().map(without_groups).collect()),
        Node::Repeat {
            node,
            min,
            max,
            greedy,
        } => Node::Repeat {
            node: Box::new(without_groups(node)),
            min: *min,
            max: *max,
            greedy: *greedy,
        },
        Node::Look {
            node,
            ahead,
            negate,
        } => Node::Look {
            node: Box::new(without_groups(node)),
            ahead: *ahead,
            negate: *negate,
        },
        node => node.clone(),
    }
}

/// Whether the backtracking matcher matches `node` as Python does: it has
/// no repeat of what may match nothing (where Python ends the repeat).
fn check_backtracking(node: &Node) -> Result<(), String> {
    check_repeats(node, node)
}

/// [`check_backtracking`] of `node`, a part of `root`.
fn check_repeats(node: &Node, root: &Node) -> Result<(), String> {
    match node {
        Node::Repeat { node, max, .. } => {
            if max.is_none() && may_be_empty(node, root, 0) {
                return Err("repeat of what may match nothing, with a backreference".into());
            }
            check_repeats(node, root)
        }
        Node::Concat(items) | Node::Alt(items) => {
            items.iter().try_for_each(|item| check_repeats(item, root))
        }
        Node::Look { node, .. } | Node::Group(_, node) => check_repeats(node, root),
        Node::Cond { yes, no, .. } => {
            check_repeats(yes, root)?;
            check_repeats(no, root)
        }
        _ => Ok(()),
    }
}

/// Whether `node` (a part of `root`) may match nothing: a backreference if
/// its group may (Raku's `(?P<c>[(<[{])(?P=c)*` repeats one that may not).
fn may_be_empty(node: &Node, root: &Node, depth: usize) -> bool {
    if depth > 64 {
        return true;
    }
    let empty = |n: &Node| may_be_empty(n, root, depth + 1);
    match node {
        Node::Empty | Node::Assert(_) | Node::Look { .. } => true,
        Node::Fail | Node::Set(_) => false,
        Node::Group(_, inner) => empty(inner),
        Node::Concat(items) => items.iter().all(empty),
        Node::Alt(items) => items.iter().any(empty),
        Node::Repeat { node, min, .. } => *min == 0 || empty(node),
        Node::Backref(group, _) => group_of(root, *group).is_none_or(empty),
        Node::Cond { yes, no, .. } => empty(yes) || empty(no),
    }
}

/// The pattern of group `index` in `node`.
fn group_of(node: &Node, index: u32) -> Option<&Node> {
    match node {
        Node::Group(i, inner) if *i == index => Some(inner),
        Node::Group(_, inner)
        | Node::Repeat { node: inner, .. }
        | Node::Look { node: inner, .. } => group_of(inner, index),
        Node::Concat(items) | Node::Alt(items) => {
            items.iter().find_map(|item| group_of(item, index))
        }
        Node::Cond { yes, no, .. } => group_of(yes, index).or_else(|| group_of(no, index)),
        _ => None,
    }
}

fn has_group(node: &Node) -> bool {
    match node {
        Node::Group(..) | Node::Backref(..) | Node::Cond { .. } => true,
        Node::Concat(items) | Node::Alt(items) => items.iter().any(has_group),
        Node::Repeat { node, .. } | Node::Look { node, .. } => has_group(node),
        Node::Empty | Node::Set(_) | Node::Assert(_) | Node::Fail => false,
    }
}

/// A step of the automaton of a rule with groups, splits in two.
#[derive(Debug, Clone, Copy)]
enum Step {
    Set(usize, usize),
    Split(usize, usize),
    Save(usize, usize),
    Look(usize, usize),
    Backref(usize, bool, usize),
    SubLook(bool, usize, usize),
    /// Goes on with `.1` if group `.0` has matched, else with `.2`.
    Cond(usize, usize, usize),
    Match,
    Fail,
}

/// Per step, the slots that every way to the match records after its last
/// character and that are all it records (`u64::MAX` if not so).
fn settled(insts: &[Step], slots: usize) -> Vec<u64> {
    let n = insts.len();
    if slots >= 64 {
        return vec![u64::MAX; n];
    }
    let fix = |init: Vec<u64>, step: &dyn Fn(&[u64], Step) -> u64| {
        let mut values = init;
        loop {
            let mut changed = false;
            for (i, &inst) in insts.iter().enumerate() {
                let v = step(&values, inst);
                if values.get(i) != Some(&v) {
                    if let Some(slot) = values.get_mut(i) {
                        *slot = v;
                    }
                    changed = true;
                }
            }
            if !changed {
                return values;
            }
        }
    };
    let at = |values: &[u64], i: usize| values.get(i).copied().unwrap_or(0);
    // Whether a character may be consumed further on (1) or not (0).
    let consumes = fix(vec![0; n], &|v, inst| match inst {
        Step::Set(..) | Step::Backref(..) => 1,
        Step::Split(a, b) | Step::Cond(_, a, b) => at(v, a) | at(v, b),
        Step::Save(_, next) | Step::Look(_, next) | Step::SubLook(.., next) => at(v, next),
        Step::Match | Step::Fail => 0,
    });
    let any = fix(vec![0; n], &|v, inst| match inst {
        Step::Save(slot, next) => 1 << slot | at(v, next),
        Step::Split(a, b) | Step::Cond(_, a, b) => at(v, a) | at(v, b),
        Step::Set(_, next)
        | Step::Look(_, next)
        | Step::Backref(.., next)
        | Step::SubLook(.., next) => at(v, next),
        Step::Match | Step::Fail => 0,
    });
    let must = fix(vec![u64::MAX; n], &|v, inst| match inst {
        Step::Save(slot, next) => 1 << slot | at(v, next),
        Step::Split(a, b) | Step::Cond(_, a, b) => at(v, a) & at(v, b),
        Step::Set(_, next)
        | Step::Look(_, next)
        | Step::Backref(.., next)
        | Step::SubLook(.., next) => at(v, next),
        Step::Match => 0,
        Step::Fail => u64::MAX,
    });
    // Whether every slot recorded further on is recorded after the last
    // character (1).
    let late = fix(vec![1; n], &|v, inst| match inst {
        Step::Save(_, next) => u64::from(at(&consumes, next) == 0) & at(v, next),
        Step::Split(a, b) | Step::Cond(_, a, b) => at(v, a) & at(v, b),
        Step::Set(_, next)
        | Step::Look(_, next)
        | Step::Backref(.., next)
        | Step::SubLook(.., next) => at(v, next),
        Step::Match | Step::Fail => 1,
    });
    (0..n)
        .map(|i| {
            if at(&late, i) == 1 && at(&any, i) == at(&must, i) {
                at(&any, i)
            } else {
                u64::MAX
            }
        })
        .collect()
}

/// No next state, no rule, no exception.
const NONE: u16 = u16::MAX;

/// The tables of an automaton for `engine::Dfa`.
struct Tables {
    /// The first terminal leaf (they come last).
    terminals: u16,
    starts: Vec<u16>,
    leaves: Vec<(u16, u16, u16, u16, u32, u16)>,
    /// The masks of ASCII characters that lead leaves back to themselves,
    /// and whether all other characters do (the first is the mask 1).
    stays: Vec<(u128, bool)>,
    trees: Vec<(u16, u16, u16)>,
    table: Vec<u16>,
    /// The rows of the hot leaves, `width` entries each.
    dense: Vec<u16>,
    width: usize,
    /// The number of hot leaves (they come first).
    hot: usize,
    /// The number of plain leaves (the first of the hot ones).
    plain: usize,
}

/// The most bytes of rows of hot leaves per automaton.
const DENSE_BUDGET: usize = 16 * 1024;

impl Tables {
    #[allow(clippy::too_many_lines)]
    fn new(dfa: &Dfa) -> Result<Tables, String> {
        let width = dfa.atoms.count;
        // The first leaves (the hot ones) get rows of their own, as many as
        // the budget has room for.
        let hot = DENSE_BUDGET / (2 * width.max(1));
        let (dfa, terminals, plain) = terminals_last(dfa, hot);
        let hot = hot.min(terminals);
        let dfa = &dfa;
        let leaves = dfa.leaves.len();
        // States: the leaves, then the nodes of the trees.
        let mut trees: Vec<(u16, u16, u16)> = Vec::new();
        // Those that go on with other kernels after those.
        let mut ids: Vec<Option<u16>> = vec![None; dfa.kernels.len()];
        for later in [false, true] {
            for (k, tree) in dfa.kernels.iter().enumerate() {
                if has_kernel(tree) == later {
                    let id = flatten(tree, leaves, &mut trees, &ids)?;
                    if let Some(slot) = ids.get_mut(k) {
                        *slot = Some(id);
                    }
                }
            }
        }
        let kernels: Vec<u16> = ids.into_iter().map(|id| id.unwrap_or(NONE)).collect();
        if leaves + trees.len() >= usize::from(NONE) {
            return Err("automaton too large for its tables".into());
        }
        let rows: Vec<Vec<u16>> = dfa
            .leaves
            .iter()
            .map(|leaf| {
                leaf.next
                    .iter()
                    .map(|n| n.and_then(|k| kernels.get(k).copied()).unwrap_or(NONE))
                    .collect()
            })
            .collect();
        // Rows used most first, so that the others can be one of them with
        // an exception.
        let mut frequency: HashMap<&Vec<u16>, usize> = HashMap::new();
        for row in rows.iter().skip(hot) {
            *frequency.entry(row).or_default() += 1;
        }
        let mut order: Vec<usize> = (hot..rows.len()).collect();
        order.sort_by_key(|&i| {
            std::cmp::Reverse(
                rows.get(i)
                    .and_then(|r| frequency.get(r))
                    .copied()
                    .unwrap_or(0),
            )
        });
        let mut table: Vec<u16> = Vec::new();
        let mut dense: HashMap<Vec<u16>, u32> = HashMap::new();
        // A dense row with one atom masked, for rows that differ there.
        let mut masked: HashMap<(usize, Vec<u16>), u32> = HashMap::new();
        let mut placed: Vec<(u16, u16, u32)> = vec![(NONE, NONE, 0); rows.len()];
        for i in order {
            let Some(row) = rows.get(i) else { continue };
            let found = dense
                .get(row)
                .map(|&offset| (NONE, NONE, offset))
                .or_else(|| {
                    (0..width).find_map(|a| {
                        let mut key = row.clone();
                        let to = std::mem::replace(key.get_mut(a)?, NONE - 1);
                        masked.get(&(a, key)).map(|&offset| (a as u16, to, offset))
                    })
                });
            let entry = if let Some(entry) = found {
                entry
            } else {
                let offset = u32::try_from(table.len()).map_err(|_| "table too large")?;
                table.extend(row);
                dense.insert(row.clone(), offset);
                for a in 0..width {
                    let mut key = row.clone();
                    if let Some(slot) = key.get_mut(a) {
                        *slot = NONE - 1;
                    }
                    masked.entry((a, key)).or_insert(offset);
                }
                (NONE, NONE, offset)
            };
            if let Some(slot) = placed.get_mut(i) {
                *slot = entry;
            }
        }
        let mut stays: Vec<(u128, bool)> = Vec::new();
        let mut stay_of = Vec::with_capacity(rows.len());
        for (leaf, row) in rows.iter().enumerate() {
            let stays_at = |atom: u8| {
                row.get(usize::from(atom))
                    .is_some_and(|&next| usize::from(next) == leaf)
            };
            let mut mask: u128 = 0;
            for (c, &atom) in dfa.atoms.ascii.iter().enumerate() {
                if stays_at(atom) {
                    mask |= 1 << c;
                }
            }
            let other = dfa.atoms.other.iter().all(|&(_, atom)| stays_at(atom));
            let mask = (mask, other);
            stay_of.push(if mask.0 == 0 {
                0
            } else if let Some(i) = stays.iter().position(|&m| m == mask) {
                i + 1
            } else {
                stays.push(mask);
                stays.len()
            });
        }
        let stay_of: Vec<u16> = stay_of
            .into_iter()
            .map(u16::try_from)
            .collect::<Result<_, _>>()
            .map_err(|_| "too many masks")?;
        Ok(Tables {
            dense: rows.iter().take(hot).flatten().copied().collect(),
            width,
            hot,
            plain,
            terminals: u16::try_from(terminals).map_err(|_| "too many leaves")?,
            stays,
            starts: {
                let mut starts: Vec<u16> = dfa
                    .starts
                    .iter()
                    .map(|&k| kernels.get(k).copied().unwrap_or(NONE))
                    .collect();
                if starts.windows(2).all(|w| w.first() == w.get(1)) {
                    starts.truncate(1);
                }
                starts
            },
            leaves: dfa
                .leaves
                .iter()
                .zip(placed)
                .zip(stay_of)
                .map(|((leaf, (atom, to, offset)), stay)| {
                    let rule = |r: Option<u32>| r.map_or(NONE, |r| r as u16);
                    (rule(leaf.delayed), rule(leaf.eoi), atom, to, offset, stay)
                })
                .collect(),
            trees,
            table,
        })
    }
}

/// The tree with its leaves renumbered.
fn renumber(tree: &Tree, new_index: &[usize]) -> Tree {
    match tree {
        Tree::Leaf(leaf) => Tree::Leaf(new_index.get(*leaf).copied().unwrap_or(*leaf)),
        Tree::Look(look, yes, no) => Tree::Look(
            *look,
            Box::new(renumber(yes, new_index)),
            Box::new(renumber(no, new_index)),
        ),
        Tree::LookBefore(look, yes, no) => Tree::LookBefore(
            *look,
            Box::new(renumber(yes, new_index)),
            Box::new(renumber(no, new_index)),
        ),
        Tree::Kernel(k) => Tree::Kernel(*k),
        Tree::Dead => Tree::Dead,
    }
}

/// The automaton with its terminal leaves (which lead nowhere) last, the
/// number of the others, and the number of plain leaves among the first
/// `hot` (which come first): those without a match before their last
/// character and without characters that lead back to themselves, which
/// `engine::run` steps through in its tightest loop.
fn terminals_last(dfa: &Dfa, hot: usize) -> (Dfa, usize, usize) {
    let terminal = |leaf: &dfa::Leaf| leaf.next.iter().all(Option::is_none);
    let plain = |l: usize| {
        dfa.leaves.get(l).is_some_and(|leaf| {
            leaf.delayed.is_none()
                && !leaf
                    .next
                    .iter()
                    .flatten()
                    .any(|&k| matches!(dfa.kernels.get(k), Some(Tree::Leaf(to)) if *to == l))
        })
    };
    // The leaves in the order a search breadth first from the starts finds
    // them (the first are those near the start of a token, which run the
    // most), then those it does not find.
    let mut seen = vec![false; dfa.leaves.len()];
    let mut order: Vec<usize> = Vec::with_capacity(dfa.leaves.len());
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut visit = |tree: &Tree, order: &mut Vec<usize>, queue: &mut VecDeque<usize>| {
        let mut trees = vec![tree];
        while let Some(t) = trees.pop() {
            match t {
                Tree::Leaf(l) => {
                    if let Some(s) = seen.get_mut(*l)
                        && !*s
                    {
                        *s = true;
                        order.push(*l);
                        queue.push_back(*l);
                    }
                }
                Tree::Look(_, yes, no) | Tree::LookBefore(_, yes, no) => {
                    trees.push(no);
                    trees.push(yes);
                }
                Tree::Kernel(k) => trees.extend(dfa.kernels.get(*k)),
                Tree::Dead => {}
            }
        }
    };
    for &k in &dfa.starts {
        if let Some(tree) = dfa.kernels.get(k) {
            visit(tree, &mut order, &mut queue);
        }
    }
    while let Some(l) = queue.pop_front() {
        for k in dfa
            .leaves
            .get(l)
            .iter()
            .flat_map(|leaf| leaf.next.iter().flatten())
        {
            if let Some(tree) = dfa.kernels.get(*k) {
                visit(tree, &mut order, &mut queue);
            }
        }
    }
    let mut rest: Vec<usize> = (0..dfa.leaves.len())
        .filter(|&i| !order.contains(&i))
        .collect();
    order.append(&mut rest);
    order.sort_by_key(|&i| dfa.leaves.get(i).is_some_and(terminal));
    let terminals = order
        .iter()
        .filter(|&&i| !dfa.leaves.get(i).is_some_and(terminal))
        .count();
    let hot = hot.min(terminals);
    if let Some(first) = order.get_mut(..hot) {
        first.sort_by_key(|&i| !plain(i));
    }
    let plains = order.iter().take(hot).filter(|&&i| plain(i)).count();
    let mut new_index = vec![0; order.len()];
    for (new, &old) in order.iter().enumerate() {
        if let Some(slot) = new_index.get_mut(old) {
            *slot = new;
        }
    }
    let leaves: Vec<dfa::Leaf> = order
        .iter()
        .filter_map(|&i| dfa.leaves.get(i).cloned())
        .collect();
    (
        Dfa {
            atoms: dfa.atoms.clone(),
            starts: dfa.starts.clone(),
            kernels: dfa
                .kernels
                .iter()
                .map(|t| renumber(t, &new_index))
                .collect(),
            leaves,
        },
        terminals,
        plains,
    )
}

/// The state of a decision tree: its leaf, or its root node (added to
/// `trees`, numbered after the `leaves`).
/// Kernels (`Tree::Kernel`) are the states `kernels` has for them. A look
/// tested where the last character started has `BEFORE` set.
fn flatten(
    tree: &Tree,
    leaves: usize,
    trees: &mut Vec<(u16, u16, u16)>,
    kernels: &[Option<u16>],
) -> Result<u16, String> {
    match tree {
        Tree::Leaf(leaf) => u16::try_from(*leaf).map_err(|_| "too many leaves".into()),
        Tree::Kernel(k) => kernels
            .get(*k)
            .copied()
            .flatten()
            .ok_or_else(|| "kernel not flattened yet".into()),
        Tree::Dead => Ok(NONE),
        Tree::Look(look, yes, no) | Tree::LookBefore(look, yes, no) => {
            let yes = flatten(yes, leaves, trees, kernels)?;
            let no = flatten(no, leaves, trees, kernels)?;
            let mut look = u16::try_from(*look)
                .ok()
                .filter(|&l| l < BEFORE)
                .ok_or("too many looks")?;
            if matches!(tree, Tree::LookBefore(..)) {
                look |= BEFORE;
            }
            trees.push((look, yes, no));
            u16::try_from(leaves + trees.len() - 1).map_err(|_| "too many states".into())
        }
    }
}

/// The bit of a tree node's look that tests it where the last character
/// started (`engine::BEFORE`).
const BEFORE: u16 = 0x8000;

/// Whether the tree goes on with other kernels' trees.
fn has_kernel(tree: &Tree) -> bool {
    match tree {
        Tree::Kernel(_) => true,
        Tree::Look(_, yes, no) | Tree::LookBefore(_, yes, no) => has_kernel(yes) || has_kernel(no),
        Tree::Leaf(_) | Tree::Dead => false,
    }
}

/// The longest text that every match of `node` has, one character after
/// the other (empty if none; of several as long, the last, as the later
/// parts of a pattern tend to be rarer: `flash.` of `import\s+flash\.`):
/// characters that are sets of one, as a case that is not ignored gives
/// them, in sequences, groups and repeats of at least one; what matches
/// nothing (assertions, lookarounds) keeps a run going, anything else ends
/// it.
fn literal(node: &parse::Node) -> String {
    let mut runs = vec![String::new()];
    runs_of(node, &mut runs);
    runs.into_iter().max_by_key(String::len).unwrap_or_default()
}

/// Adds the characters of `node` to the last run, or starts new runs.
fn runs_of(node: &parse::Node, runs: &mut Vec<String>) {
    use parse::Node;
    match node {
        Node::Set(set) => match set.ranges() {
            [(lo, hi)] if lo == hi => match char::from_u32(*lo) {
                Some(c) => runs.last_mut().into_iter().for_each(|r| r.push(c)),
                None => runs.push(String::new()),
            },
            _ => runs.push(String::new()),
        },
        Node::Concat(nodes) => nodes.iter().for_each(|n| runs_of(n, runs)),
        Node::Group(_, inner) => runs_of(inner, runs),
        // At least one: its text, which more of it may follow.
        Node::Repeat { node, min, .. } if *min >= 1 => {
            runs_of(node, runs);
            runs.push(String::new());
        }
        Node::Empty | Node::Assert(_) | Node::Look { .. } => {}
        _ => runs.push(String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::{Node, finite, word_gate};
    use crate::parse::{Flags, parse};

    /// A pattern of `words` as Pygments makes them (an alternation), between
    /// `before` and `after`.
    fn rule(before: &str, words: &[String], after: &str) -> Node {
        let list = words.join("|").replace('.', r"\.");
        parse(&format!("{before}({list}){after}"), Flags::default()).map_or(Node::Fail, |r| r.node)
    }

    fn words(prefix: &str) -> Vec<String> {
        (0..60).map(|i| format!("{prefix}{i}")).collect()
    }

    #[test]
    fn a_list_before_a_word_boundary_is_looked_up() {
        let list = words("word_");
        let gate = word_gate(&rule(r"(?<!\.)", &list, r"\b"));
        let mut sorted = list.clone();
        sorted.sort();
        assert_eq!(gate.and_then(|(_, w)| w), Some(sorted));
    }

    #[test]
    fn other_lists_are_checked_by_backtracking() {
        // Words with dots, other pieces of width, another assertion after.
        for node in [
            rule("", &words("H5.f"), r"\b"),
            rule(r"(\s*)", &words("word_"), r"\b"),
            rule(r"\\", &words("word_"), r"(?=\d|[^\w\-])"),
        ] {
            let gate = word_gate(&node);
            assert!(matches!(gate, Some((_, None))), "{gate:?}");
        }
    }

    #[test]
    fn short_lists_are_no_gates() {
        let short = ["if".to_owned(), "else".to_owned()];
        assert!(word_gate(&rule("", &short, r"\b")).is_none());
    }

    #[test]
    fn repeats_of_backreferences_to_groups_that_match_something() {
        use super::check_backtracking;
        let node = |p: &str| parse(p, Flags::default()).map_or(Node::Fail, |r| r.node);
        assert!(check_backtracking(&node("(?P<c>[(<])(?P=c)*")).is_ok());
        assert!(check_backtracking(&node("(a+)(\\1)*")).is_ok());
        assert!(check_backtracking(&node("(a*)(\\1)*")).is_err());
        assert!(check_backtracking(&node("(a)(\\1|)*")).is_err());
    }

    #[test]
    fn gates_do_not_count() {
        use super::{has_large_bound, least_bound, prefix};
        let node = |p: &str| parse(p, Flags::default()).map_or(Node::Fail, |r| r.node);
        let same = |a: &Node, b: &str| assert_eq!(format!("{a:?}"), format!("{:?}", node(b)));
        same(&prefix(&node("`.{1,500}?`_"), 3), "`.+?`");
        same(&prefix(&node(r"((?:a\s+){1,32})\("), 2), r"((?:a\s+)+)\(");
        // Small bounds stay, and those in lookarounds.
        same(&prefix(&node("a{1,31}"), 1), "a{1,31}");
        same(&prefix(&node("(?!a{0,100}b)a"), 2), "(?!a{0,100}b)a");
        // Matches that need no check: not longer than the least bound.
        let least = |p: &str| least_bound(&node(p));
        assert_eq!(least(r"(`.{1,500}?`)(:[a-z]{1,50}?:)?"), Some(50));
        assert_eq!(least(r"(?:a\s+){1,32}\("), Some(32));
        assert_eq!(least(r"(?:a*\s*){1,32}\("), None);
        assert_eq!(least(r"(a)b{1,40}\1"), None);
        assert_eq!(least("a{1,31}"), None);
        assert!(has_large_bound(&node(r"(?:a\s+){1,32}")));
        assert!(!has_large_bound(&node("(?!a{0,100}b)a{2,}")));
    }

    #[test]
    fn finite_languages() {
        let node = |p: &str| parse(p, Flags::default()).map_or(Node::Fail, |r| r.node);
        let mut found = finite(&node("a(?:b|cd)?[xy]")).unwrap_or_default();
        found.sort();
        assert_eq!(found, ["abx", "aby", "acdx", "acdy", "ax", "ay"]);
        assert!(finite(&node("a+")).is_none());
        assert!(finite(&node(r"a\b")).is_none());
    }

    #[test]
    fn literals_that_every_match_has() {
        let literal = |p: &str| {
            let regex =
                crate::parse::parse(p, crate::parse::Flags::from_letters(&[]).unwrap()).unwrap();
            super::literal(&regex.node)
        };
        assert_eq!(literal(r"\bimport\s+flash\."), "flash.");
        assert_eq!(literal(r#"^\s*#include [<"]"#), "#include ");
        assert_eq!(literal(r"(?i)select\s+x"), "");
        assert_eq!(literal(r"ab(?:c|d)ef+g"), "ef");
        assert_eq!(literal(r"x(?=yz)w"), "xw");
        assert_eq!(literal(r"(?:abc)?d"), "d");
    }
}
