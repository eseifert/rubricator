#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Count the languages of code blocks in documentation (bench/code_blocks.sh).

Usage: python3 -I bench/code_blocks.py DOCS_DIR READMES_DIR LEXERS_MD > counts.tsv

DOCS_DIR has a directory per project; READMES_DIR a README per repository.
Languages are normalized through Pygments (the lexer a name finds); names
Pygments does not know are kept as "?name". reST: the languages of
code-block, code, sourcecode and highlight directives (literal blocks after
highlight count for its language); Markdown: the first word of the info string
of fenced blocks.
"""
import collections
import pathlib
import re
import sys

from pygments.lexers import find_lexer_class_by_name
from pygments.util import ClassNotFound

RST = re.compile(r"^\s*\.\. (?:code-block|code|sourcecode)::\s*([^\s]+)", re.M)
HIGHLIGHT = re.compile(r"^\s*\.\. highlight::\s*([^\s]+)", re.M)
FENCE = re.compile(r"^[ \t]{0,3}(?:```+|~~~+)[ \t]*\{?[ \t]*\.?([A-Za-z0-9_+#.-]+)", re.M)
cache = {}

def lexer(name):
    name = name.strip().lower().rstrip(",")
    if name not in cache:
        try:
            cache[name] = find_lexer_class_by_name(name).name
        except ClassNotFound:
            cache[name] = "?" + name
    return cache[name]

def count(path, counter):
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return
    if path.suffix in (".rst", ".txt", ".rest"):
        for m in RST.finditer(text):
            counter[lexer(m.group(1))] += 1
        # Literal blocks (a line ending in "::") under a highlight directive.
        language = None
        for line in text.splitlines():
            m = HIGHLIGHT.match(line)
            if m:
                language = m.group(1)
            elif language and line.rstrip().endswith("::") and not line.lstrip().startswith(".."):
                counter[lexer(language)] += 1
    else:
        for m in FENCE.finditer(text):
            counter[lexer(m.group(1))] += 1

def main():
    docs, readmes, lexers_md = map(pathlib.Path, sys.argv[1:4])
    defaults = set()
    section = lexers_md.read_text().split("## On by default")[1].split("\n## ")[0]
    for line in section.splitlines():
        if line.startswith("| ") and "`" in line:
            defaults.add(line.strip("|").split("|")[0].strip())
    projects = {}
    for d in sorted(p for p in docs.iterdir() if p.is_dir()):
        c = collections.Counter()
        for path in d.rglob("*"):
            if path.is_file() and path.suffix in (".rst", ".txt", ".rest", ".md", ".markdown", ".mdx") and ".git" not in path.parts:
                count(path, c)
        projects[d.name] = c
    readme = collections.Counter()
    for path in readmes.iterdir():
        c = collections.Counter()
        count(path.with_suffix(".md") if path.suffix != ".md" else path, c)
        for name in c:
            readme[name] += 1
    names = set(readme)
    for c in projects.values():
        names |= set(c)
    rows = []
    for name in names:
        shares = [c[name] / max(1, sum(c.values())) for c in projects.values()]
        rows.append((
            sum(shares) / len(shares),
            name,
            sum(1 for c in projects.values() if c[name] >= 5),
            readme[name],
            sum(c[name] for c in projects.values()),
        ))
    print("lexer\tdefault\tshare_of_docs\tprojects_with_5\treadme_repos\tblocks")
    for share, name, nproj, nread, blocks in sorted(rows, reverse=True):
        if nproj or nread >= 3:
            print(f"{name}\t{'yes' if name in defaults else ''}\t{share * 100:.2f}%\t{nproj}/{len(projects)}\t{nread}/{sum(1 for _ in readmes.iterdir())}\t{blocks}")
    print("projects:", {k: sum(v.values()) for k, v in projects.items()}, file=sys.stderr)

if __name__ == "__main__":
    main()
