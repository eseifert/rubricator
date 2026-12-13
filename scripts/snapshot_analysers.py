#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Write the regular expressions of Pygments' analysers (grammars/analysers.toml).

Usage: python3 -I scripts/snapshot_analysers.py

An analyser is a lexer's ``analyse_text``, which scores how much a text
looks like the lexer's language; Pygments uses the scores to choose among
lexers with the same file name patterns. rubricator has the analysers by
hand (``crates/rubricator/src/analyse.rs``), and their regular expressions
as data, which the generator compiles: this script takes them from the
source of each analyser (``make_analysator`` keeps the original function in
its closure), in the order they appear in it, as

- ``use``: how the analyser uses it: ``search``, ``match`` (at the start),
  ``findall`` (counts matches), ``shebang`` (``shebang_matches(text,
  regex)``: the name of the interpreter of the first line) or ``doctype``
  (``doctype_matches(text, regex)``: the name after ``<!DOCTYPE``);
- ``pattern``, in Python's syntax, and its ``flags``.

Patterns that the analyser makes in its own code (local variables, loops
over constant tuples, helper functions) are evaluated as Python would. The
patterns of ``pygments.util``'s helpers come first, under ``util``; the
lists of words that analysers look words up in follow, under ``words``
(sorted, without repeats).
"""

import ast
import inspect
import json
import pathlib
import re
import textwrap

import pygments
import pygments.util
from pygments.lexers import LEXERS

FLAGS = {re.M: "m", re.I: "i", re.S: "s", re.X: "x"}
CALLS = {
    "re.search": "search",
    "re.match": "match",
    "re.findall": "findall",
    "re.compile": "search",
    "shebang_matches": "shebang",
    "doctype_matches": "doctype",
}


def flag_names(flags):
    return [name for flag, name in FLAGS.items() if flags & flag]


def string(value):
    """A TOML string: literal if it can be, else basic with escapes."""
    if not re.search(r"[\x00-\x1f\x7f]", value):
        if "'" not in value:
            return f"'{value}'"
        if "'''" not in value and not value.startswith("'") and not value.endswith("'"):
            return f"'''{value}'''"
    return json.dumps(value, ensure_ascii=False).replace("\x7f", "\\u007f")


def original(lexer):
    """The analyser a lexer class defines itself, or inherits from a class
    that is not one of Pygments' lexers (as Objective-C's from the class
    that ``objective()`` makes); None if it inherits one from a lexer or
    has Pygments' default."""
    owner = next(c for c in lexer.__mro__ if "analyse_text" in c.__dict__)
    if owner is not lexer and (owner.__name__ in LEXERS or owner.__module__ == "pygments.lexer"):
        return None
    function = owner.__dict__["analyse_text"]
    function = getattr(function, "__func__", function)
    if function.__closure__:
        function = function.__closure__[0].cell_contents
    return function


class Patterns(ast.NodeVisitor):
    """The patterns of an analyser, evaluating its assignments and loops."""

    def __init__(self, function):
        self.globals = function.__globals__
        # The variables of the functions it is in (closures).
        cells = (c.cell_contents for c in function.__closure__ or ())
        self.locals = dict(zip(function.__code__.co_freevars, cells))
        self.found = []

    def evaluate(self, node):
        return eval(compile(ast.Expression(node), "<analyser>", "eval"), self.globals, self.locals)

    def visit_Assign(self, node):
        self.generic_visit(node)
        try:
            value = self.evaluate(node.value)
        except Exception:
            return
        for target in node.targets:
            if isinstance(target, ast.Name):
                self.locals[target.id] = value

    def bind(self, target, value):
        """Assigns as `for target in ...` does (names and tuples of them)."""
        if isinstance(target, ast.Name):
            self.locals[target.id] = value
            return True
        if isinstance(target, ast.Tuple) and isinstance(value, tuple) and len(value) == len(target.elts):
            return all(self.bind(t, v) for t, v in zip(target.elts, value))
        return False

    def loop(self, target, iterable, body):
        """Visits the body of a loop over constants once per item."""
        try:
            values = self.evaluate(iterable)
        except Exception:
            values = None
        if not isinstance(values, (tuple, list)):
            return False
        for v in values:
            if not self.bind(target, v):
                return False
            for node in body:
                self.visit(node)
        return True

    def visit_For(self, node):
        if not self.loop(node.target, node.iter, node.body):
            self.generic_visit(node)

    def visit_GeneratorExp(self, node):
        # `any(re.search(p, text) for p in (...))`
        generator = node.generators[0]
        body = [node.elt, *generator.ifs]
        if not self.loop(generator.target, generator.iter, body):
            self.generic_visit(node)

    def visit_Call(self, node):
        self.generic_visit(node)
        name = ast.unparse(node.func)
        if name in CALLS:
            use = CALLS[name]
            pattern = self.evaluate(node.args[1] if use in ("shebang", "doctype") else node.args[0])
            flags = 0
            if name in ("re.search", "re.match", "re.findall") and len(node.args) > 2:
                flags = self.evaluate(node.args[2])
            if name == "re.compile" and len(node.args) > 1:
                flags = self.evaluate(node.args[1])
            for keyword in node.keywords:
                if keyword.arg == "flags":
                    flags = self.evaluate(keyword.value)
            if isinstance(pattern, re.Pattern):
                pattern, flags = pattern.pattern, pattern.flags
            self.found.append((use, pattern, flag_names(flags)))
        elif isinstance(node.func, ast.Attribute) and node.func.attr in ("search", "match", "findall"):
            compiled = self.evaluate(node.func.value)
            if isinstance(compiled, re.Pattern):
                self.found.append((node.func.attr, compiled.pattern, flag_names(compiled.flags)))


def analysers():
    """Per lexer class with an analyser of its own, its patterns."""
    result = {}
    for name, (module, *_rest) in sorted(LEXERS.items()):
        lexer = getattr(__import__(module, fromlist=[name]), name)
        function = original(lexer)
        if function is None:
            continue
        visitor = Patterns(function)
        try:
            visitor.visit(ast.parse(textwrap.dedent(inspect.getsource(function))))
        except Exception as e:
            raise SystemExit(f"{name}: {e!r}") from e
        result[name] = visitor.found
    return result


def util():
    """The patterns of pygments.util's helpers that analysers use."""
    u = pygments.util
    return [
        ("split_path", u.split_path_re),
        ("doctype_lookup", u.doctype_lookup_re),
        ("tag", u.tag_re),
        ("xml_decl", u.xml_decl_re),
    ]


def main():
    # REUSE-IgnoreStart
    lines = [
        "# SPDX-FileCopyrightText: 2006-2025 the Pygments team",
        "# SPDX-License-Identifier: BSD-2-Clause",
        "",
        f"# Generated by scripts/snapshot_analysers.py from Pygments {pygments.__version__}; do not edit.",
        "",
        "[util]",
    ]
    # REUSE-IgnoreEnd
    for name, compiled in util():
        flags = ", ".join(string(f) for f in flag_names(compiled.flags))
        lines.append(f"{name} = {{ pattern = {string(compiled.pattern)}, flags = [{flags}] }}")
    from pygments.lexers.c_like import SwigLexer
    from pygments.lexers.sql import googlesql_identifiers

    lines += ["", "[words]"]
    for name, words in (("GoogleSqlLexer", googlesql_identifiers), ("SwigLexer", SwigLexer.swig_directives)):
        lines.append(f"{name} = [")
        lines += [f"    {string(w)}," for w in sorted(set(words))]
        lines.append("]")
    for lexer, found in analysers().items():
        lines += ["", f"[analysers.{lexer}]", "patterns = ["]
        for use, pattern, flags in found:
            flags = ", ".join(string(f) for f in flags)
            lines.append(f"    {{ use = {string(use)}, pattern = {string(pattern)}, flags = [{flags}] }},")
        lines.append("]")
    path = pathlib.Path(__file__).resolve().parent.parent / "grammars" / "analysers.toml"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
