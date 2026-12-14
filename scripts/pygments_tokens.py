#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Write Pygments' tokens of files, as rubricator gives them, as JSON lines.

Usage: python3 -I scripts/pygments_tokens.py LANGUAGE < LIST > TOKENS.jsonl

LIST has the paths of the files, one per line. Each line of the output is
``[path, [[classes, text], ...]]``: the tokens of ``pygments.lex`` joined as
docutils joins them, without the final line end (as in tests/corpus), or
``[path, null]`` if Pygments took longer than 20 seconds. Files that are not
UTF-8 are left out. Uses all cores. examples/compare.rs compares them with
rubricator's.
"""

import json
import signal
import sys
from multiprocessing import Pool

import pygments
from pygments.lexers import get_lexer_by_name
from pygments.lexers.csound import CsoundOrchestraLexer
from pygments.lexers.haxe import HaxeLexer
from pygments.lexers.webmisc import XQueryLexer

LANGUAGE = sys.argv[1] if len(sys.argv) > 1 else ""


def tokens(code):
    merged = []
    # Haxe, Csound and XQuery keep what a file leaves (open #if, defined
    # opcodes, states to go back to) in
    # attributes of their class, shared by all their lexers: as in a new
    # process.
    HaxeLexer.preproc_stack.clear()
    CsoundOrchestraLexer.user_defined_opcodes.clear()
    XQueryLexer.xquery_parse_state.clear()
    for ttype, value in pygments.lex(code, get_lexer_by_name(LANGUAGE)):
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


def timeout(*_):
    raise TimeoutError


def work(path):
    try:
        with open(path, encoding="utf-8") as f:
            code = f.read()
    except (OSError, UnicodeDecodeError):
        return None
    signal.signal(signal.SIGALRM, timeout)
    signal.alarm(20)
    try:
        return json.dumps([path, tokens(code)], ensure_ascii=False)
    except TimeoutError:
        return json.dumps([path, None])
    finally:
        signal.alarm(0)


def main() -> None:
    if not LANGUAGE:
        sys.exit(__doc__)
    paths = [line.strip() for line in sys.stdin if line.strip()]
    with Pool() as pool:
        for line in pool.imap(work, paths, chunksize=4):
            if line:
                print(line)


if __name__ == "__main__":
    main()
