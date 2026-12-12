#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Measure Pygments' speed and memory on a corpus, as bench/src/main.rs does
for rubricator, syntect and tree-sitter.

Usage: python3 -I bench/pygments_bench.py LANGUAGE DIR EXTENSIONS [ROUNDS]

EXTENSIONS are separated by commas. All files under DIR with one of the
extensions (and valid UTF-8) are read into memory first, in the order of
their paths; each round lexes all of them with pygments.lex (as docutils
does), going through all tokens, and the fastest round counts. Prints the
corpus on standard error, and a line on standard output: its name, MiB/s,
the tokens and the peak memory of the process beyond the files read (KiB:
Linux's VmHWM less VmRSS after reading them and a garbage collection),
separated by tabs.
"""

import gc
import os
import sys
import time


def files(directory, extensions, out):
    for name in sorted(os.listdir(directory)):
        path = os.path.join(directory, name)
        if os.path.isdir(path):
            files(path, extensions, out)
        elif os.path.splitext(name)[1][1:] in extensions:
            try:
                with open(path, encoding="utf-8", newline="") as f:
                    out.append(f.read())
            except (OSError, UnicodeDecodeError):
                pass


def status_kib(key):
    """A figure of Linux's /proc/self/status (VmRSS: the memory of the
    process now, VmHWM: its peak so far), in KiB."""
    with open("/proc/self/status", encoding="ascii") as status:
        for line in status:
            if line.startswith(key):
                return int(line.split()[1])
    return 0


def main() -> None:
    language, directory, extensions = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
    rounds = int(sys.argv[4]) if len(sys.argv) > 4 else 3
    codes = []
    files(directory, extensions, codes)
    size = sum(len(code.encode()) for code in codes)
    mib = size / 2**20
    print(f"{language}: {len(codes)} files, {size} bytes ({mib:.1f} MiB), best of {rounds} rounds", file=sys.stderr)
    gc.collect()
    base = status_kib("VmRSS:")
    import pygments
    from pygments.lexers import get_lexer_by_name

    lexer = get_lexer_by_name(language)
    best, tokens = float("inf"), 0
    for _ in range(rounds):
        start = time.perf_counter()
        tokens = 0
        for code in codes:
            for _ in pygments.lex(code, lexer):
                tokens += 1
        best = min(best, time.perf_counter() - start)
    print(f"pygments tokens\t{mib / best:.2f}\t{tokens}\t{status_kib('VmHWM:') - base}")


if __name__ == "__main__":
    main()
