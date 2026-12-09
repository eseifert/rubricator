#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Measure how fast Pygments lexes files.

Usage: python3 -I bench/pygments_speed.py LANGUAGE [MAX_MIB] < LIST

LIST has the paths of the files, one per line; at most MAX_MIB (default 4)
of them are read into memory. Lexes them all once with pygments.lex (as
docutils does), going through all tokens, and prints the files, MiB and
MiB/s, as examples/speed.rs does.
"""

import sys
import time

import pygments
from pygments.lexers import get_lexer_by_name


def main() -> None:
    language = sys.argv[1]
    limit = float(sys.argv[2]) if len(sys.argv) > 2 else 4.0
    codes, size = [], 0
    for path in sys.stdin.read().splitlines():
        try:
            code = open(path.strip(), encoding="utf-8").read()
        except (OSError, UnicodeDecodeError):
            continue
        if size + len(code.encode()) > limit * 2**20:
            break
        codes.append(code)
        size += len(code.encode())
    lexer = get_lexer_by_name(language)
    start = time.perf_counter()
    for code in codes:
        for _ in pygments.lex(code, lexer):
            pass
    elapsed = time.perf_counter() - start
    mib = size / 2**20
    print(f"{len(codes)} files, {mib:.1f} MiB, {mib / elapsed:.2f} MiB/s")


if __name__ == "__main__":
    main()
