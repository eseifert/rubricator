#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Regenerate the expected tokens of tests/corpus with Pygments.

Usage: python3 -I scripts/gen_cases.py

Each directory of tests/corpus is named after a language (a name Pygments
knows it by). For each source file NAME in it, NAME.tokens gets Pygments'
tokens for it, adjacent tokens of the same type joined and without the line
end Pygments adds at the end (as rubricator gives them, and as docutils'
``utils.code_analyzer`` does): a JSON list of ``[classes, text]``, where the
classes are the parts of the token type's name in lowercase, without
``token`` and ``text``, joined by spaces. ``random.json`` gets snippets made of
each language's FRAGMENTS (with a fixed seed), with their tokens, which try
the lexers' corner cases. rubricator's lexers must give exactly these tokens.
"""

import json
import pathlib
import random
import sys

import pygments
from pygments.lexers import get_lexer_by_name

PYGMENTS_VERSION = "2.21.0"
CORPUS = pathlib.Path("tests/corpus")
SNIPPETS = 200

FRAGMENTS = {
    "python": [
        "def", "class", " ", "  ", "\t", "\n", "\n    ", "match", "case", "_", "x", "self", "print",
        "__init__", "__name__", 'f"', "f'", 'rb"', "u'", 'b"', 'r"', 'rf"', 'Rt"', 'fr"', '"""', "'''",
        '"', "'", "{", "}", "{{", "}}", "!r", ":>10", ":", "=", "\\", "\\n", "\\N{DASH}", "\\x4", "\\u12",
        "\\777", "%s", "%(a)5.2f", "%", "{0.x[1]}", "{a!s:<{w}}", "1", "1_0", "0x_F", "0o7", "1.", ".5",
        "1e5", "1j", "1e+_", ".", "(", ")", "[", "]", ",", ";", "@", "@deco", "->", "**", "!=", ":=", "!",
        "$", "?", "`", "#", "# c\n", "#!/py\n", "import", "from", "as", "None", "True", "yield", " from",
        "async", " for", "await", "lambda", "in", "not", "é", "ñame", "\U0001d431", "Ⅰ",
        "٣", "lazy", "type", "ifx", "_x", "x_",
    ],
    "latex": [
        "\\begin{equation}", "\\end{equation}", "\\begin{align*}", "\\end{align*}", "\\begin{itemize}",
        "\\[", "\\]", "\\(", "\\)", "$", "$$", "\\alpha", "\\", "\\\\", "\\@", "\\:", "\\x_y", "[opt]",
        "[", "]", "*", "{", "}", "&", "_", "^", "%", "% comment\n", "\n", " ", "x", "12", "+", "-", "=",
        "!", "(", ")", "/", "é", "text",
    ],
}


def lines(items):
    """A JSON list with one item per line."""
    return "[\n" + ",\n".join(json.dumps(item, ensure_ascii=False) for item in items) + "\n]\n"


def tokens(code, language):
    merged = []
    for ttype, value in pygments.lex(code, get_lexer_by_name(language)):
        if merged and merged[-1][0] is ttype:
            merged[-1][1] += value
        else:
            merged.append([ttype, value])
    if merged:
        merged[-1][1] = merged[-1][1].removesuffix("\n")
        if not merged[-1][1]:
            merged.pop()
    out = []
    for ttype, value in merged:
        classes = [c for c in str(ttype).lower().split(".") if c not in ("token", "text", "")]
        out.append([" ".join(classes), value])
    return out


def main() -> None:
    if pygments.__version__ != PYGMENTS_VERSION:
        sys.exit(f"needs Pygments {PYGMENTS_VERSION}, not {pygments.__version__}")
    for directory in sorted(p for p in CORPUS.iterdir() if p.is_dir()):
        language = directory.name
        for source in sorted(directory.iterdir()):
            if source.suffix == ".tokens" or source.name == "random.json":
                continue
            code = source.read_text(encoding="utf-8")
            out = source.with_name(source.name + ".tokens")
            out.write_text(lines(tokens(code, language)), encoding="utf-8")
        fragments = FRAGMENTS.get(language)
        if fragments:
            rng = random.Random(language)
            cases = []
            for _ in range(SNIPPETS):
                code = "".join(rng.choice(fragments) for _ in range(rng.randint(1, 30)))
                cases.append({"code": code, "tokens": tokens(code, language)})
            (directory / "random.json").write_text(lines(cases), encoding="utf-8")


if __name__ == "__main__":
    main()
