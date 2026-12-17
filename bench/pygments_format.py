#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Measure how fast a formatter of Pygments writes the tokens of files.

Usage: python3 -I bench/pygments_format.py FORMATTER LANGUAGE [ROUNDS]
[OPTION=VALUE...] < LIST

As crates/rubricator/examples/format.rs: all files are read and lexed first
(``get_tokens``, into lists); each round formats the tokens of all of them
(``pygments.format``), and the fastest counts. Prints the files, the MiB of
code and of output, MiB of code per second, tokens per second, and the most
memory formatting one file took beyond what was in use before (the output
included; ``tracemalloc``, on only while measuring it).
"""

import sys
import time
import tracemalloc

import pygments
from pygments.formatters import get_formatter_by_name
from pygments.lexers import get_lexer_by_name


def main() -> None:
    name, language = sys.argv[1], sys.argv[2]
    rounds = int(sys.argv[3]) if len(sys.argv) > 3 else 5
    options = dict(o.split("=", 1) if "=" in o else (o, True) for o in sys.argv[4:])
    formatter = get_formatter_by_name(name, **options)
    lexer = get_lexer_by_name(language)
    codes = []
    for path in sys.stdin.read().splitlines():
        try:
            codes.append(open(path.strip(), encoding="utf-8").read())
        except (OSError, UnicodeDecodeError):
            continue
    lexed = [list(lexer.get_tokens(code)) for code in codes]
    size = sum(len(code.encode()) for code in codes)
    tokens = sum(len(t) for t in lexed)
    written = 0
    peak = 0
    tracemalloc.start()
    for t in lexed:
        before = tracemalloc.get_traced_memory()[0]
        tracemalloc.reset_peak()
        written += len(pygments.format(t, formatter))
        peak = max(peak, tracemalloc.get_traced_memory()[1] - before)
    tracemalloc.stop()
    memory = -(-peak // 1024)
    best = float("inf")
    for _ in range(rounds):
        start = time.perf_counter()
        for t in lexed:
            pygments.format(t, formatter)
        best = min(best, time.perf_counter() - start)
    mib = size / 2**20
    print(f"{len(codes)} files, {mib:.1f} MiB, output {written / 2**20:.1f} MiB, {mib / best:.1f} MiB/s, "
          f"{tokens / best / 1e6:.1f} M tokens/s, memory {memory} KiB")


if __name__ == "__main__":
    main()
