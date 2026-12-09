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
"""

import json
import pathlib
import re
import sys

import pygments
from pygments.lexer import RegexLexer
from pygments.lexers import find_lexer_class_by_name
from pygments.token import _TokenType

PYGMENTS_VERSION = "2.21.0"
GRAMMARS = pathlib.Path("grammars")

FLAGS = [(re.IGNORECASE, "i"), (re.MULTILINE, "m"), (re.DOTALL, "s"), (re.VERBOSE, "x"), (re.ASCII, "a")]


def token_name(token):
    """``Literal.String.Doc`` for ``Token.Literal.String.Doc``."""
    return ".".join(token) or "Token"


def closure(fn):
    return {name: cell.cell_contents for name, cell in zip(fn.__code__.co_freevars, fn.__closure__ or ())}


def using(fn):
    """The inline table of a ``using()`` callback, or None if fn is not one."""
    if fn.__qualname__ != "using.<locals>.callback":
        return None
    cells = closure(fn)
    if cells.get("kwargs"):
        raise ValueError(f"using() with options {cells['kwargs']}")
    other = cells.get("_other")
    out = {"using": "this" if other is None else other.aliases[0]}
    stack = cells["gt_kwargs"].get("stack")
    if stack is not None:
        out["state"] = list(stack)
    return out


def callback(fn):
    out = using(fn)
    if out is None:
        out = {"callback": f"{fn.__module__}.{fn.__qualname__}"}
    return out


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


def grammar(cls):
    cls(stripnl=False)  # processes the token definitions into _tokens
    states = {}
    for name, rules in cls._tokens.items():
        out = []
        for rex, act, new in rules:
            rule = {"pattern": rex.__self__.pattern}
            if rex.__self__.flags & ~re.UNICODE & ~cls.flags & ~re.compile(rule["pattern"]).flags:
                raise ValueError(f"flags of {rule['pattern']!r}")
            action(rule, act)
            new_state(rule, new)
            out.append(rule)
        states[name] = out
    return {
        "name": cls.name,
        "class": f"{cls.__module__}.{cls.__name__}",
        "aliases": list(cls.aliases),
        "filenames": list(cls.filenames),
        "mimetypes": list(cls.mimetypes),
        "flags": flags(cls.flags),
        "states": states,
    }


def string(value):
    """A TOML string: literal if it can be, else basic with escapes."""
    if not re.search(r"[\x00-\x1f\x7f]", value):
        if "'" not in value:
            return f"'{value}'"
        if "'''" not in value and not value.startswith("'") and not value.endswith("'"):
            return f"'''{value}'''"
    return json.dumps(value, ensure_ascii=False).replace("\\/", "/").replace("\x7f", "\\u007f")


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
    lines = [
        "# SPDX-FileCopyrightText: 2006-2025 the Pygments team",
        "# SPDX-License-Identifier: BSD-2-Clause",
        "",
        f"# Generated by scripts/snapshot.py from Pygments {pygments.__version__}; do not edit.",
        "",
    ]
    for k in ("name", "class", "aliases", "filenames", "mimetypes", "flags"):
        lines.append(f"{k} = {value(g[k])}")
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
    names = sys.argv[1:] or sorted(p.stem for p in GRAMMARS.glob("*.toml") if "." not in p.stem)
    GRAMMARS.mkdir(exist_ok=True)
    for name in names:
        cls = find_lexer_class_by_name(name)
        if not issubclass(cls, RegexLexer):
            sys.exit(f"{name}: {cls.__name__} is not a RegexLexer")
        if cls.get_tokens_unprocessed is not RegexLexer.get_tokens_unprocessed:
            sys.exit(f"{name}: {cls.__name__} has its own get_tokens_unprocessed")
        out = GRAMMARS / f"{cls.aliases[0]}.toml"
        out.write_text(toml(grammar(cls)), encoding="utf-8")


if __name__ == "__main__":
    main()
