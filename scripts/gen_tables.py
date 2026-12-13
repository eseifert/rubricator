#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Generate the Unicode and name tables from Pygments and Python.

Usage: python3 -I scripts/gen_tables.py

Pygments' regular expressions use Python's notion of word characters
(``\\w`` and ``\\b``: ``str.isalnum`` plus the underscore) and digits (``\\d``:
Unicode category Nd), and ignore case as Python's ``re`` does. The names of
all of Pygments' lexers tell which languages Pygments knows, and their
file name patterns and MIME types which lexer Pygments picks for a file. Generating the
tables from the same sources makes rubricator agree with Pygments (the
version the project pins) and with the Python that runs this script.

crates/rubricator/src/tables.rs gets the tables the library needs (word
characters for ``\\b``, the names, the file name patterns and the MIME
types), and crates/rubricator/src/token_types.rs the token types (Pygments'
standard ones, those that hand-written parts use, and those that the
snapshots in grammars/ use, which lexers may make up), each with the variant
of ``Token``, its long and its short class name; crates/rubricator-gen/src/tables.rs
those of the generator (which also reads the library's): the digits, and the
classes of characters that Python's ``re`` matches with each other when it
ignores case (from ``_sre.unicode_tolower`` and ``re._casefix``, as
``re._compiler`` uses them).
"""

import _sre
import importlib
import json
import pathlib
import re
import sys
import tomllib
import unicodedata

import pygments
from pygments.lexers import LEXERS
from pygments.token import STANDARD_TYPES, string_to_tokentype
from re import _casefix

PYGMENTS_VERSION = "2.21.0"
OUT = pathlib.Path("crates/rubricator/src/tables.rs")
TOKEN_OUT = pathlib.Path("crates/rubricator/src/token_types.rs")
GRAMMARS = pathlib.Path("grammars")
# Token types that hand-written parts of the library use (beyond Pygments'
# standard ones).
EXTRA_TOKENS = ["Other.Code", "Other.Traceback", "Generic.Prompt.VirtualEnv", "Text.Whitespace.Error"]
GEN_OUT = pathlib.Path("crates/rubricator-gen/src/tables.rs")


def ranges(pred):
    out, start = [], None
    for cp in range(0x110001):
        ok = cp < 0x110000 and not 0xD800 <= cp <= 0xDFFF and pred(chr(cp))
        if ok and start is None:
            start = cp
        elif not ok and start is not None:
            out.append((start, cp - 1))
            start = None
    return out


def table(name, doc, pred):
    rows = "\n".join(f"    (0x{a:04x}, 0x{b:04x})," for a, b in ranges(pred))
    return f"/// {doc}\npub(crate) const {name}: &[(u32, u32)] = &[\n{rows}\n];\n"


def case_classes():
    """The classes of two or more characters that match each other ignoring
    case: those whose ``_sre.unicode_tolower`` is the same, or one of the
    extra cases of ``re._casefix`` (as ``re._compiler`` matches literals)."""
    by_lower = {}
    codepoints = [c for c in range(0x110000) if not 0xD800 <= c <= 0xDFFF]
    for c in codepoints:
        by_lower.setdefault(_sre.unicode_tolower(c), set()).add(c)
    classes, seen = [], set()
    for c in codepoints:
        if c in seen or not _sre.unicode_iscased(c):
            continue
        lower = _sre.unicode_tolower(c)
        members = set().union(*(by_lower.get(k, set()) for k in (lower, *_casefix._EXTRA_CASES.get(lower, ()))))
        if len(members) > 1:
            assert not members & seen, f"U+{c:04X} is in two classes"
            seen |= members
            classes.append(sorted(members))
    return sorted(classes)


def token_names():
    """The names of the token types (without ``Token.``): Pygments' standard
    ones, those of the hand-written parts, and those of the snapshots."""
    names = {".".join(t) for t in STANDARD_TYPES if t} | set(EXTRA_TOKENS)

    def add(value):
        if isinstance(value, str):
            names.add(value.removeprefix("Token."))

    for path in GRAMMARS.glob("*.toml"):
        if path.stem.endswith(".override"):
            # The types of the changes of token types by lists of words.
            for remap in tomllib.loads(path.read_text(encoding="utf-8")).get("remap", []):
                for token in [*remap.get("tokens", []), remap["to"]]:
                    add(token)
            continue
        grammar = tomllib.loads(path.read_text(encoding="utf-8"))
        if "delegate" in grammar:
            add(grammar["delegate"]["needle"])
        for rules in grammar.get("states", {}).values():
            for rule in rules:
                add(rule.get("token"))
                for group in rule.get("groups", []):
                    add(group)
                for value in (rule.get("args") or {}).values():
                    if isinstance(value, str) and value[:1].isupper():
                        add(value)
    names.discard("Token")
    return sorted(names, key=lambda n: n.split("."))


def variant(name):
    """The variant of ``Token``: the parts of the name without a leading
    ``Literal`` or ``Text``, joined."""
    parts = name.split(".")
    if len(parts) > 1 and parts[0] in ("Literal", "Text"):
        parts = parts[1:]
    return "".join(parts)


def short(name):
    """The short class name of Pygments' HTML formatter: that of the nearest
    standard type, then a hyphen and each further part."""
    ttype, extra = string_to_tokentype(name), ""
    found = STANDARD_TYPES.get(ttype)
    while found is None:
        extra = "-" + ttype[-1] + extra
        ttype = ttype.parent
        found = STANDARD_TYPES.get(ttype)
    return found + extra


def main() -> None:
    if pygments.__version__ != PYGMENTS_VERSION:
        sys.exit(f"needs Pygments {PYGMENTS_VERSION}, not {pygments.__version__}")
    # REUSE-IgnoreStart
    header = (
        "// SPDX-FileCopyrightText: 2006-2025 the Pygments team\n"
        "// SPDX-FileCopyrightText: 1991-2026 Unicode, Inc.\n"
        "// SPDX-License-Identifier: BSD-2-Clause AND Unicode-3.0\n\n"
        f"//! Generated by `scripts/gen_tables.py` from Pygments {pygments.__version__} and the\n"
        f"//! Unicode {unicodedata.unidata_version} data of Python's `unicodedata`; do not edit.\n\n"
    )
    # REUSE-IgnoreEnd
    body = table("ALNUM", "Python's `str.isalnum()`.", str.isalnum)
    aliases = sorted({alias.lower() for _, _, names, _, _ in LEXERS.values() for alias in names})
    rows = "\n".join(f"    {json.dumps(alias, ensure_ascii=False)}," for alias in aliases)
    body += (
        "\n/// The names of Pygments' lexers (`get_lexer_by_name`), sorted.\n"
        f"pub(crate) const PYGMENTS_NAMES: &[&str] = &[\n{rows}\n];\n"
    )
    # get_lexer_for_filename without code rates each match by the lexer's
    # priority, plus a half for a pattern without "*", then by class name,
    # and takes the best: the first match in this order.
    patterns = []
    for cls_name, (module, _, names, filenames, _) in LEXERS.items():
        priority = getattr(importlib.import_module(module), cls_name).priority
        for pattern in filenames:
            bonus = 0.5 if "*" not in pattern else 0
            patterns.append(((priority + bonus, cls_name), pattern, names[0] if names else ""))
    patterns.sort(key=lambda p: p[0], reverse=True)
    rows = "\n".join(f"    ({json.dumps(p, ensure_ascii=False)}, {json.dumps(a)})," for _, p, a in patterns)
    body += (
        "\n/// The file name patterns of Pygments' lexers (`fnmatch`), each with the\n"
        "/// first alias of its lexer (empty if it has none), in the order of\n"
        "/// preference of `get_lexer_for_filename` without code.\n"
        f"pub(crate) const FILENAMES: &[(&str, &str)] = &[\n{rows}\n];\n"
    )
    # get_lexer_for_filename with code and guess_lexer_for_filename rate
    # lexers by their analysers, file name patterns and priorities. One
    # string, which needs no relocations as a table of pointers does.
    rows = []
    for cls_name, (module, _, names, filenames, _) in sorted(LEXERS.items()):
        cls = getattr(importlib.import_module(module), cls_name)
        fields = [cls_name, names[0] if names else "", repr(float(cls.priority))]
        fields += ["\x1f".join(filenames), "\x1f".join(cls.alias_filenames)]
        assert not any(c in f for f in fields[3:] for c in "\t\n"), cls_name
        rows.append("\t".join(fields))
    text = "\n".join(rows)
    literal = text.replace("\\", "\\\\").replace('"', '\\"').replace("\t", "\\t").replace("\n", "\\n")
    literal = literal.replace("\x1f", "\\x1f")
    body += (
        "\n/// Pygments' lexer classes, by name, a line each: the name, the first\n"
        "/// alias (empty if none), the priority, the file name patterns\n"
        "/// (`filenames`) and the others that `guess_lexer_for_filename` takes\n"
        "/// (`alias_filenames`), separated by tabs, the patterns by `\\x1f`.\n"
        f'pub(crate) const CLASSES: &str = "{literal}";\n'
    )
    mimes = {}
    for _, _, names, _, mimetypes in LEXERS.values():
        for mime in mimetypes:
            mimes.setdefault(mime, names[0] if names else "")
    rows = "\n".join(f"    ({json.dumps(m, ensure_ascii=False)}, {json.dumps(a)})," for m, a in sorted(mimes.items()))
    body += (
        "\n/// The MIME types of Pygments' lexers, each with the first alias of the\n"
        "/// lexer `get_lexer_for_mimetype` gives for it, sorted.\n"
        f"pub(crate) const MIMETYPES: &[(&str, &str)] = &[\n{rows}\n];\n"
    )
    OUT.write_text(header + body)
    names = token_names()
    variants = [variant(n) for n in names]
    # A type whose name without `Literal.` or `Text.` would be another's
    # (`Literal.Other` and `Other`) keeps the prefix in its variant.
    plain = {"".join(n.split(".")) for n in names}
    variants = [v if v == "".join(n.split(".")) or v not in plain else "".join(n.split(".")) for n, v in zip(names, variants)]
    assert len(set(variants)) == len(variants), "two token types with one variant"
    rows = "\n".join(f'    {v}, "{n}", "{n.lower()}", "{short(n)}";' for n, v in zip(names, variants))
    # REUSE-IgnoreStart
    TOKEN_OUT.write_text(
        "// SPDX-FileCopyrightText: 2006-2025 the Pygments team\n"
        "// SPDX-License-Identifier: BSD-2-Clause\n\n"
        f"// Generated by `scripts/gen_tables.py` from Pygments {pygments.__version__} and the\n"
        "// snapshots in grammars/; do not edit. The token types: Pygments' name\n"
        "// (without `Token.`), the long and the short class name.\n\n"
        f"tokens! {{\n{rows}\n}}\n"
    )
    # REUSE-IgnoreEnd
    token_rows = "\n".join(f'    ("{n}", "{v}"),' for n, v in zip(names, variants))
    rows = "\n".join("    &[" + ", ".join(f"0x{c:04x}" for c in members) + "]," for members in case_classes())
    # REUSE-IgnoreStart
    GEN_OUT.write_text(
        "// SPDX-FileCopyrightText: 2006-2025 the Pygments team\n"
        "// SPDX-FileCopyrightText: 1991-2026 Unicode, Inc.\n"
        "// SPDX-License-Identifier: BSD-2-Clause AND Unicode-3.0\n\n"
        f"//! Generated by `scripts/gen_tables.py` from the Unicode {unicodedata.unidata_version} data of\n"
        f"//! Python's `re` and from Pygments {pygments.__version__}; do not edit.\n\n"
        "/// The classes of characters that Python's `re` matches with each other\n"
        "/// when it ignores case, each sorted; characters in none match only\n"
        "/// themselves.\n"
        f"pub(crate) const CASE_CLASSES: &[&[u32]] = &[\n{rows}\n];\n\n"
        + table("DECIMAL", "Unicode category Nd (Python's `\\d`).", lambda c: unicodedata.category(c) == "Nd")
        + "\n/// Pygments' name of each token type (without `Token.`) and the variant\n"
        "/// of `rubricator::Token`.\n"
        f"pub(crate) const TOKENS: &[(&str, &str)] = &[\n{token_rows}\n];\n"
    )
    # REUSE-IgnoreEnd


if __name__ == "__main__":
    main()
