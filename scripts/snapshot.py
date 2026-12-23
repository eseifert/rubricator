#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Write snapshots of Pygments' lexers as TOML grammars (grammars/NAME.toml).

Usage: python3 -I scripts/snapshot.py [NAME...]

NAME is a name Pygments knows a lexer by; the snapshot is named after the
lexer's first alias. Without names, the snapshots in grammars/ are written
again (CI checks that this changes nothing).

A snapshot holds the lexer's processed rules (``RegexLexer._tokens``): each
state with its rules in order, includes expanded, ``inherit`` resolved,
``words()`` turned into the regular expressions Pygments makes of them, and
the states ``combined()`` makes (``_tmp_N``). The patterns are Pygments'
own, in Python's syntax; the lexer's flags apply to all of them. A rule is

- ``pattern``: the regular expression (``''`` for ``default()``);
- what it emits: ``token`` (a token type), ``groups`` (``bygroups``: per
  group a token type, ``false`` for none, or an inline table as below),
  ``using`` (``using(this)`` or ``using(OtherLexer)``: ``"this"`` or the
  other lexer's first alias, with ``state``, the stack it starts with, if
  given) or ``callback`` (any other Python function, by its qualified
  name: rubricator needs a hand-written replacement for it);
- the change of the state stack: ``pop = N`` (``#pop``, ``#pop:N``) or
  ``push = [...]`` (states, ``#pop`` and ``#push``, applied in order).

A callback that a function of the lexer makes (a closure, as YAML's
``save_indent(Text, start=True)``) is that function's name, with ``args``,
the values the closure has (token types by name), by name. ``extended =
true`` marks an ExtendedRegexLexer, whose callbacks move the position and
may change the stack themselves.

A DelegatingLexer (as ``html+django``) gets ``delegate``: the first aliases
of its root lexer and its language lexer, and the token type of what goes to
the root lexer (``needle``), and ``stack``, the states the language lexer
starts in, where an override gives them (``delegate_stack``: CSS and
JavaScript with Lasso pass it ``requiredelimiters``); it has no states.

A lexer that others use and that Pygments has no name for has an override
file with ``class`` (its qualified name) and ``feature`` (the feature of the
lexer that uses it); it is snapshot by the name of its file, and the lexers
that use it name it so. Where a lexer uses a lexer made with options that
change its rules (``using(this, i6t=...)`` in Inform 7), such a helper has
``options`` as well; the snapshot names the grammar whose rules are those of
the lexer made (``this`` if they are the lexer's own).

A lexer whose own ``get_tokens_unprocessed`` only starts in other states
than ``root`` (as Inform 6 templates) has an override file with ``start``,
the stack it starts with (which the snapshot checks).

A lexer whose own ``get_tokens_unprocessed`` only changes the types of
tokens by lists of words has an override file with ``remap``, the changes in
order (the first that applies to a token gives its type): ``tokens`` (the
types it applies to; any if none), ``words`` (the name of a list of
``[words]``; any text if none), ``lowercase`` and ``strip`` (characters
removed from the end) for the text, ``contains`` (text it must contain),
and ``to``, the new type. ``[words]`` may also name words themselves
(``literal:WORD``). Where the lexer's own options change a list of words
(the sources it is made of: C's ``stdlibhighlighting``, PHP's
``disabledmodules``, Luau's ``additional_builtins``), the override file has
``[[word_option]]``, one per list and option: ``words``, ``option``,
``kind`` (``switch``: on or off, ``invert`` for the other way round;
``off``: a list of the names of sources to leave out; ``only``: of those to
keep; ``add``, ``remove``: of words), ``default`` (Pygments') and
``sources``, the names of the sources it has a say on (all if none). Such a
list has named sources (each entry by its last part, or the keys of a dict
named as ``sources:MODULE.DICT``), kept apart in pieces of the words of the
same sources (``[word_sources]``); ``[word_defaults]`` names the attribute
of the lexer with the list Pygments makes with the default options, which
the snapshot checks. Where such a lexer derives from one that is no
RegexLexer (as JSON-LD from JSON), ``derive`` names that one: the lexer is
it, with the changes.

Where a lexer's own option puts a state on top of the stack its own
``get_tokens_unprocessed`` starts with (Typst's ``start``, PHP's
``startinline``), its override file says so: ``[[start_option]]`` with
``option``, ``value`` (a switch ``true`` or ``false``, a choice in
lowercase) and ``state`` (which the snapshot checks); with the default
options, the lexer lexes as its rules do. One that only keeps the text for its callbacks (as
PostgreSQL's) is in ``KEEPS_TEXT``. Where a lexer's own option gives it
other rules (C#'s ``unicodelevel``), its override file has
``[[variant]]`` with ``option``, ``value`` and ``grammar``, a helper of the
same class made with that option (which the snapshot checks).

A lexer whose names are faster to lex without counting their characters up to
the bounds of its rules has an override file with ``gate_bounds = true``
(JavaScript, TypeScript).

A lexer whose Python code does more than its rules has an override file,
``grammars/NAME.override.toml``, written by hand: ``filter`` names the
hand-written Rust function that does what the lexer's own
``get_tokens_unprocessed`` does to the tokens of its rules, ``lexer`` a
hand-written lexer in place of the whole of a lexer that is no RegexLexer
(the snapshot then has no states), ``callbacks`` the
Rust functions for its callbacks (by their qualified names), and ``words``
lists of words its Python code uses, ``context`` the hand-written type of the
context an ExtendedRegexLexer's callbacks share (as YamlLexerContext),
``entries`` states that hand-written code starts in, each the union of attributes of a lexer
made with the default options (``_functions``) or after a call of one of
its methods (``set_dialect(m2pim).reserved_words``) or of modules
(``pygments.lexers._cocoa_builtins.COCOA_INTERFACES``; pairs of words, and
the keys and values of dicts, become the two words with a space between
them), and ``patterns``
regular expressions its Python code uses (attributes of the lexer or of
modules, as for words, or ``{ format = "..." }``, a pattern put together
from attributes of the lexer, ``{ATTR}``). The snapshot gets those lists,
sorted, as ``[words]``, and the patterns with their flags as
``[patterns.NAME]``.
"""

import ast
import importlib
import inspect
import json
import os
import pathlib
import re
import sys
import textwrap
import tomllib

# Some of Pygments' lexers join sets of words into patterns (Standard ML's
# reserved words, wikitext's URL schemes), in the order of Python's string
# hashes, so a fixed seed keeps their snapshots the same from run to run.
# -I ignores PYTHONHASHSEED: the script runs itself again with the seed,
# isolated as -I isolates it (-P -s, no PYTHON* variables).
if sys.flags.hash_randomization:
    env = {k: v for k, v in os.environ.items() if not k.startswith("PYTHON")}
    os.execve(sys.executable, [sys.executable, "-P", "-s", *sys.argv], env | {"PYTHONHASHSEED": "0"})

import pygments
from pygments.lexer import DelegatingLexer, ExtendedRegexLexer, RegexLexer
from pygments.lexers import find_lexer_class_by_name
from pygments.token import _TokenType

PYGMENTS_VERSION = "2.21.1"
GRAMMARS = pathlib.Path("grammars")

# get_tokens_unprocessed of lexers that only keep the text for their
# callbacks (which get the text that a lexer lexes in rubricator).
KEEPS_TEXT = {
    # PostgreSQL's language_callback looks around a string for LANGUAGE.
    "pygments.lexers.sql.PostgresBase.get_tokens_unprocessed",
}

FLAGS = [(re.IGNORECASE, "i"), (re.MULTILINE, "m"), (re.DOTALL, "s"), (re.VERBOSE, "x"), (re.ASCII, "a")]


def token_name(token):
    """``Literal.String.Doc`` for ``Token.Literal.String.Doc``."""
    return ".".join(token) or "Token"


def closure(fn):
    return {name: cell.cell_contents for name, cell in zip(fn.__code__.co_freevars, fn.__closure__ or ())}


def helpers():
    """The grammars of the lexers that others use and that Pygments has no
    name for, with their override files (which give their ``class``, and
    ``options`` for a variant of a lexer made with options)."""
    out = {}
    for path in sorted(GRAMMARS.glob("*.override.toml")):
        extra = tomllib.loads(path.read_text(encoding="utf-8"))
        if "class" in extra:
            out[path.name.removesuffix(".override.toml")] = extra
    return out


def lexer_class(qualified):
    module, _, attr = qualified.rpartition(".")
    return getattr(importlib.import_module(module), attr)


def processed_rules(lexer):
    """A lexer's processed rules, to compare: per state, each rule's
    pattern, action and change of the stack."""
    return {state: [(r[0].__self__.pattern, r[1], r[2]) for r in rs] for state, rs in lexer._tokens.items()}


# The lexer being snapshot (for ``using(this, ...)`` with options).
CURRENT = []


def variant(cls, kwargs):
    """The grammar of the lexer that ``using(cls, **kwargs)`` makes, where
    the options change its rules (as Inform 7's ``i6t``): this lexer (for
    ``using(this)``) if its rules are this one's, else the lexer's own if
    its rules are those of the class without options, else a helper of a
    class and options with these rules."""
    made = processed_rules(cls(stripnl=False, **kwargs))
    if CURRENT and type(CURRENT[-1]) is cls and made == processed_rules(CURRENT[-1]):
        return "this"
    if made == processed_rules(cls(stripnl=False)):
        return name_of(cls)
    for name, extra in helpers().items():
        if "options" in extra and made == processed_rules(lexer_class(extra["class"])(stripnl=False, **extra["options"])):
            return name
    raise ValueError(f"using() with options {kwargs}: no grammar has these rules")


def name_of(cls):
    """The name of a lexer's grammar: its first alias, or for a lexer
    without one, the grammar whose override names its class."""
    if cls.aliases:
        return cls.aliases[0]
    qualified = f"{cls.__module__}.{cls.__qualname__}"
    found = next((n for n, e in helpers().items() if e["class"] == qualified and "options" not in e), None)
    if found is None:
        raise ValueError(f"{qualified} has no alias, and no override file names it as its class")
    return found


def using(fn):
    """The inline table of a ``using()`` callback, or None if fn is not one."""
    if fn.__qualname__ != "using.<locals>.callback":
        return None
    cells = closure(fn)
    kwargs = cells.get("kwargs") or {}
    other = cells.get("_other")
    out = {"using": "this" if other is None else name_of(other)}
    stack = cells["gt_kwargs"].get("stack")
    if kwargs in ({"_startinline": True}, {"startinline": True}):
        # PhpLexer's option (public, and private for its subclasses): its
        # get_tokens_unprocessed starts in "php".
        stack = ["root", "php"]
    elif kwargs:
        out["using"] = variant(type(CURRENT[-1]) if other is None else other, kwargs)
    if stack is not None:
        out["state"] = list(stack)
    return out


def unsurrogate(pattern):
    """The pattern with surrogates (which UTF-8, and so TOML, cannot hold,
    as in X++'s classes of identifier characters) as escapes ``\\uXXXX``,
    which Python's ``re`` reads as the same characters (an escaped surrogate,
    ``\\`` before it, is the character too)."""
    out, escaped = [], False
    for c in pattern:
        if "\ud800" <= c <= "\udfff":
            if escaped:
                out.pop()
            out.append(f"\\u{ord(c):04x}")
            escaped = False
        else:
            out.append(c)
            escaped = c == "\\" and not escaped
    return "".join(out)


def argument(v):
    """A value a callback closes over: a token type (by name), or a plain
    value."""
    if type(v) is _TokenType:
        return token_name(v)
    if isinstance(v, (bool, int, str)):
        return v
    raise ValueError(f"callback argument {v!r}")


def callback(fn):
    """A callback: using(), or a Python function by its qualified name; a
    function that a function of the lexer makes (a closure) by the name of
    that function, with the values it closes over (``args``, by name)."""
    out = using(fn)
    if out is not None:
        return out
    name = f"{fn.__module__}.{fn.__qualname__}"
    if name.endswith(".<locals>.callback"):
        out = {"callback": name.removesuffix(".<locals>.callback")}
        args = closure(fn)
        if args:
            out["args"] = {k: argument(v) for k, v in sorted(args.items())}
        return out
    return {"callback": name}


def action(rule, act):
    """The fields of a rule for its action (token type or callback)."""
    if act is None:
        return
    if type(act) is _TokenType:
        rule["token"] = token_name(act)
    elif act.__qualname__ == "bygroups.<locals>.callback":
        groups = []
        for item in closure(act)["args"]:
            if item is None:
                groups.append(False)
            elif type(item) is _TokenType:
                groups.append(token_name(item))
            else:
                groups.append(callback(item))
        rule["groups"] = groups
    else:
        rule.update(callback(act))


def new_state(rule, new):
    """The fields of a rule for its change of the state stack."""
    if new is None:
        return
    if isinstance(new, int):
        rule["pop"] = -new
    elif new == "#push":
        rule["push"] = ["#push"]
    else:
        rule["push"] = list(new)


def flags(value):
    return [letter for flag, letter in FLAGS if value & flag]


def override(name):
    """The override file of a grammar (empty if there is none)."""
    path = GRAMMARS / f"{name}.override.toml"
    return tomllib.loads(path.read_text(encoding="utf-8")) if path.exists() else {}


def word_lists(lexer, words, word_options, word_defaults):
    """The word lists the override file asks for, each sorted; pairs of
    words (as Vim's abbreviations and their commands, or the keys and values
    of a dict) as the two words with a space between them, sorted as
    pairs. A list that the lexer's own options change (``word_option``) has
    named sources instead: each entry of the list, named by its last part,
    or each key of a dict an entry names as ``sources:MODULE.DICT``. Its
    words are kept in pieces, each the words of the same sources, sorted
    piece by piece; the second result has, for each such list, the names
    of its sources and the pieces (where each ends and the sources it is
    of). With the options' defaults, a list must have the words of the
    attribute ``word_defaults`` names for it, if any."""
    out, sourced = {}, {}
    changed = {o["words"] for o in word_options}
    for name, entries in words.items():
        if name not in changed:
            found = [source(lexer, s) for s in entries]
            found = [sorted(f.items() if isinstance(f, dict) else set(f)) for f in found]
            items = sorted(set().union(*found))
            out[name] = [" ".join(w) if isinstance(w, tuple) else w for w in items]
            continue
        named = []
        for entry in entries:
            if entry.startswith("sources:"):
                named += [(k, set(v)) for k, v in source(lexer, entry.removeprefix("sources:")).items()]
            else:
                named.append((entry.rpartition(".")[2], set(source(lexer, entry))))
        names = [n for n, _ in named]
        if len(set(names)) != len(names):
            sys.exit(f"{name}: sources of the same name")
        # The words grouped by the sources that have them.
        of = {}
        for i, (_, ws) in enumerate(named):
            for w in ws:
                of.setdefault(w, []).append(i)
        groups = {}
        for w, ids in of.items():
            groups.setdefault(tuple(ids), []).append(w)
        items, pieces = [], []
        for ids in sorted(groups):
            items += sorted(groups[ids])
            pieces.append({"end": len(items), "sources": list(ids)})
        out[name] = items
        sourced[name] = {"names": names, "pieces": pieces}
        options = [o for o in word_options if o["words"] == name]
        for o in options:
            unknown = set(o.get("sources", [])) - set(names)
            if unknown:
                sys.exit(f"{name}: no sources {sorted(unknown)} for {o['option']}")
        if name in word_defaults:
            want = set(source(lexer, word_defaults[name]))
            got = default_words(names, pieces, items, options)
            if got != want:
                sys.exit(f"{name}: the options' defaults give {len(got)} words, not those of "
                         f"{word_defaults[name]} ({len(want)}; {sorted(got ^ want)[:5]})")
    return out, sourced


def default_words(names, pieces, items, options):
    """The words of a list with named sources under the defaults of the
    options that change it, as rubricator makes them: a source is on if
    each option that has a say on it lets it be (a switch, maybe inverted,
    that is on; a list of sources to leave out that does not name it, or of
    sources to keep that does); a piece is on if one of its sources is;
    then the words of ``add`` are added and those of ``remove`` removed."""
    def on(src):
        for o in options:
            if "sources" in o and src not in o["sources"]:
                continue
            kind, default = o["kind"], o["default"]
            if kind == "switch" and default == o.get("invert", False):
                return False
            if kind == "off" and src in default or kind == "only" and src not in default:
                return False
        return True
    flags = [on(n) for n in names]
    words, start = set(), 0
    for piece in pieces:
        if any(flags[i] for i in piece["sources"]):
            words.update(items[start:piece["end"]])
        start = piece["end"]
    for o in options:
        if o["kind"] == "add":
            words.update(o["default"])
        elif o["kind"] == "remove":
            words.difference_update(o["default"])
    return words


def source(lexer, name):
    """An attribute of the lexer, of a new lexer after a call of one of its
    methods (``METHOD(ARG, ...).ATTR``) or of a module (by its qualified
    name), or a word itself (``literal:WORD``); a string is a list of one
    word."""
    if name.startswith("literal:"):
        return [name.removeprefix("literal:")]
    if m := re.fullmatch(r"(\w+)\((.*)\)\.(\w+)", name):
        other = type(lexer)(stripnl=False)
        getattr(other, m[1])(*m[2].split(", "))
        return getattr(other, m[3])
    if "." in name:
        module, _, attr = name.rpartition(".")
        value = getattr(importlib.import_module(module), attr)
    else:
        value = getattr(lexer, name)
    # A string (as a shell session's continuation prompt) is one word.
    return [value] if isinstance(value, str) else value


class Attributes(dict):
    """The attributes of a lexer, for ``str.format_map``."""

    def __init__(self, lexer):
        super().__init__()
        self.lexer = lexer

    def __missing__(self, key):
        return getattr(self.lexer, key)


def matches(lexer, method, callee="re.match", flags=0):
    """The patterns of the calls of ``callee`` (as ``re.match`` or
    ``scanner.scan``) with a literal pattern in a method of the lexer, in the
    order of its source, compiled with ``flags`` (as REBOL's
    ``word_callback`` tries them on a word, or Delphi's scanner)."""
    obj, _, attr = callee.rpartition(".")
    tree = ast.parse(textwrap.dedent(inspect.getsource(getattr(type(lexer), method))))
    calls = [
        node
        for node in ast.walk(tree)
        if isinstance(node, ast.Call)
        and isinstance(node.func, ast.Attribute)
        and node.func.attr == attr
        and isinstance(node.func.value, ast.Name)
        and node.func.value.id == obj
    ]
    calls.sort(key=lambda node: (node.lineno, node.col_offset))
    if callee == "re.match" and any(len(node.args) != 2 or node.keywords for node in calls):
        raise ValueError(f"{method}: re.match with flags")
    return [re.compile(ast.literal_eval(node.args[0]), flags) for node in calls]


def patterns(lexer, names):
    """The patterns the override file asks for, with their flags: each an
    attribute (as words); as ``{ format = "..." }``, a pattern that the
    lexer's code puts together from its attributes (``{ATTR}``); or as
    ``{ matches = "METHOD" }``, those of the ``re.match`` calls of a method
    of the lexer, in order, as ``NAME_1``, ``NAME_2``, ... (with ``callee``,
    the calls of another function or method, as ``scanner.scan``, and
    ``flags``, the letters of the flags they are compiled with)."""
    out = {}
    for name, attr in names.items():
        if isinstance(attr, dict) and "matches" in attr:
            callee = attr.get("callee", "re.match")
            flag_bits = 0
            for letter in attr.get("flags", []):
                flag_bits |= dict((b, a) for a, b in FLAGS)[letter]
            for i, regex in enumerate(matches(lexer, attr["matches"], callee, flag_bits), 1):
                out[f"{name}_{i}"] = {"pattern": unsurrogate(regex.pattern), "flags": flags(regex.flags)}
            continue
        if isinstance(attr, dict):
            regex = re.compile(attr["format"].format_map(Attributes(lexer)))
        else:
            regex = source(lexer, attr)
        out[name] = {"pattern": unsurrogate(regex.pattern), "flags": flags(regex.flags)}
    return out


def delegate(lexer, extra):
    """What a DelegatingLexer delegates to, or None; with the stack of states
    the language lexer starts with if the override gives one (where the
    DelegatingLexer passes the language lexer an option that sets it)."""
    if not isinstance(lexer, DelegatingLexer):
        return None
    out = {
        "root": name_of(type(lexer.root_lexer)),
        "language": name_of(type(lexer.language_lexer)),
        "needle": token_name(lexer.needle),
    }
    if "delegate_stack" in extra:
        out["stack"] = extra["delegate_stack"]
    return out


def snapshot_states(cls, lexer, extra):
    """The states of a lexer's processed rules."""
    states = {}
    for name, rules in (getattr(lexer, "_tokens", {}) if "lexer" not in extra else {}).items():
        out = []
        for rex, act, new in rules:
            rule = {"pattern": unsurrogate(rex.__self__.pattern)}
            if rex.__self__.flags & ~re.UNICODE & ~cls.flags & ~re.compile(rex.__self__.pattern).flags:
                raise ValueError(f"flags of {rule['pattern']!r}")
            action(rule, act)
            new_state(rule, new)
            out.append(rule)
        states[name] = out
    return states


def grammar(cls, extra):
    # Processes the token definitions into _tokens (per instance for lexers
    # that pick them by their options, as C#'s).
    lexer = cls(stripnl=False, **extra.get("options", {}))
    CURRENT.append(lexer)
    try:
        states = snapshot_states(cls, lexer, extra)
    finally:
        CURRENT.pop()
    words, word_sources = word_lists(
        lexer, extra.get("words", {}), extra.get("word_option", []), extra.get("word_defaults", {})
    )
    return {
        # Helpers that Pygments has no name for go by their class.
        "name": cls.name or cls.__name__,
        "class": f"{cls.__module__}.{cls.__name__}",
        "aliases": list(cls.aliases),
        "filenames": list(cls.filenames),
        "mimetypes": list(cls.mimetypes),
        "flags": flags(getattr(cls, "flags", 0)),
        "extended": issubclass(cls, ExtendedRegexLexer),
        "delegate": None if "lexer" in extra else delegate(lexer, extra),
        "words": words,
        "word_sources": word_sources,
        "patterns": patterns(lexer, extra.get("patterns", {})),
        "states": states,
    }


def string(value):
    """A TOML string: literal if it can be, else basic with escapes."""
    if not re.search(r"[\x00-\x1f\x7f]", value):
        if "'" not in value:
            return f"'{value}'"
        if "'''" not in value and not value.startswith("'") and not value.endswith("'"):
            return f"'''{value}'''"
    return json.dumps(value, ensure_ascii=False).replace("\x7f", "\\u007f")


def value(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, str):
        return string(v)
    if isinstance(v, list):
        return "[" + ", ".join(value(x) for x in v) + "]"
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{key(k)} = {value(x)}" for k, x in v.items()) + " }"
    raise TypeError(v)


def key(k):
    return k if re.fullmatch(r"[A-Za-z0-9_-]+", k) else string(k)


def toml(g):
    # REUSE-IgnoreStart
    lines = [
        "# SPDX-FileCopyrightText: 2006-2025 the Pygments team",
        "# SPDX-License-Identifier: BSD-2-Clause",
        "",
        f"# Generated by scripts/snapshot.py from Pygments {pygments.__version__}; do not edit.",
        "",
    ]
    # REUSE-IgnoreEnd
    for k in ("name", "class", "aliases", "filenames", "mimetypes", "flags"):
        lines.append(f"{k} = {value(g[k])}")
    if g["extended"]:
        lines.append("extended = true")
    if g["delegate"]:
        lines.append(f"delegate = {value(g['delegate'])}")
    if g["words"]:
        lines.append("")
        lines.append("[words]")
        for name, words in g["words"].items():
            lines.append(f"{key(name)} = [")
            lines.extend(f"    {value(w)}," for w in words)
            lines.append("]")
    for name, sourced in g["word_sources"].items():
        lines.append("")
        lines.append(f"[word_sources.{key(name)}]")
        lines.append(f"names = {value(sourced['names'])}")
        lines.append("pieces = [")
        lines.extend(f"    {value(p)}," for p in sourced["pieces"])
        lines.append("]")
    for name, pattern in g["patterns"].items():
        lines.append("")
        lines.append(f"[patterns.{key(name)}]")
        for k, v in pattern.items():
            lines.append(f"{k} = {value(v)}")
    for name, rules in g["states"].items():
        for rule in rules:
            lines.append("")
            lines.append(f"[[states.{key(name)}]]")
            for k, v in rule.items():
                lines.append(f"{k} = {value(v)}")
    return "\n".join(lines) + "\n"


def main() -> None:
    if pygments.__version__ != PYGMENTS_VERSION:
        sys.exit(f"needs Pygments {PYGMENTS_VERSION}, not {pygments.__version__}")
    # The analysers' patterns (analysers.toml) are snapshot_analysers.py's.
    names = sys.argv[1:] or sorted(
        p.stem for p in GRAMMARS.glob("*.toml") if not p.stem.endswith(".override") and p.stem != "analysers"
    )
    GRAMMARS.mkdir(exist_ok=True)
    for name in names:
        extra = override(name)
        if "class" in extra:
            # A lexer of Pygments that is not one of its lexers by name (one
            # that others use), by its class.
            module, _, attr = extra["class"].rpartition(".")
            cls = getattr(importlib.import_module(module), attr)
            stem = name
        else:
            cls = find_lexer_class_by_name(name)
            stem = cls.aliases[0]
            extra = override(stem)
        if not issubclass(cls, (RegexLexer, DelegatingLexer)) and not {"lexer", "derive"} & extra.keys():
            sys.exit(f"{name}: {cls.__name__} is not a RegexLexer (and no lexer replaces it)")
        if (
            issubclass(cls, RegexLexer)
            and cls.get_tokens_unprocessed
            not in (RegexLexer.get_tokens_unprocessed, ExtendedRegexLexer.get_tokens_unprocessed)
            and not {"filter", "lexer", "context", "remap", "start", "start_option"} & extra.keys()
            and f"{cls.get_tokens_unprocessed.__module__}.{cls.get_tokens_unprocessed.__qualname__}" not in KEEPS_TEXT
        ):
            sys.exit(f"{name}: {cls.__name__} has its own get_tokens_unprocessed (and no filter)")
        if "start" in extra:
            # Pygments' default stack of the lexer's own get_tokens_unprocessed.
            default = inspect.signature(cls.get_tokens_unprocessed).parameters["stack"].default
            if list(default) != extra["start"]:
                sys.exit(f"{name}: starts with {list(default)}, not {extra['start']}")
        g = grammar(cls, extra)
        for option in extra.get("start_option", []):
            if option["state"] not in cls.tokens:
                sys.exit(f"{name}: no state {option['state']} for the option {option['option']}")
        for variant in extra.get("variant", []):
            helper = helpers().get(variant["grammar"], {})
            options = {variant["option"]: variant["value"]}
            if helper.get("class") != f"{cls.__module__}.{cls.__qualname__}" or helper.get("options") != options:
                sys.exit(f"{name}: {variant['grammar']} is not a helper of {cls.__name__} with {options}")
            if processed_rules(cls(stripnl=False, **options)) == processed_rules(cls(stripnl=False)):
                sys.exit(f"{name}: {options} does not change the rules")
        out = GRAMMARS / f"{stem}.toml"
        out.write_text(toml(g), encoding="utf-8")


if __name__ == "__main__":
    main()
