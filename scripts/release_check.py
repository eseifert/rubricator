#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check that a release version is consistent, or print its notes.

Usage: python3 -I scripts/release_check.py VERSION [--notes]

VERSION is the tag without its ``v`` (``X.Y.Z`` or ``X.Y.Z-rc.N``). Checks
that the workspace version in Cargo.toml is VERSION, that the library
requires exactly that version of the data crates and the command-line tool
exactly that of the library, and that CHANGELOG.md has
a section ``## [VERSION]``. With ``--notes``, prints that section's text
instead (the release notes).
"""

import pathlib
import re
import sys
import tomllib


def changelog_section(version: str) -> str | None:
    text = pathlib.Path("CHANGELOG.md").read_text(encoding="utf-8")
    # The section ends at the next one or at the link definitions.
    match = re.search(rf"^## \[{re.escape(version)}\][^\n]*\n(.*?)(?=^## |^\[[^\]]+\]: |\Z)", text, re.M | re.S)
    return match.group(1).strip() if match else None


def main(argv: list[str]) -> int:
    if not argv or len(argv) > 2 or (len(argv) == 2 and argv[1] != "--notes"):
        print(__doc__, file=sys.stderr)
        return 2
    version = argv[0]
    if not re.fullmatch(r"\d+\.\d+\.\d+(-rc\.\d+)?", version):
        print(f"not a release version: {version}", file=sys.stderr)
        return 1
    section = changelog_section(version)
    if len(argv) == 2:
        if section is None:
            print(f"CHANGELOG.md has no section for {version}", file=sys.stderr)
            return 1
        print(section)
        return 0
    problems = []
    cargo = tomllib.loads(pathlib.Path("Cargo.toml").read_text(encoding="utf-8"))
    workspace = cargo["workspace"]["package"]["version"]
    if workspace != version:
        problems.append(f"Cargo.toml has version {workspace}")
    # The data crates, the library and the command-line tool are released
    # in lockstep, each requiring exactly the version of the others.
    for name, dep in cargo["workspace"].get("dependencies", {}).items():
        if (name == "rubricator" or name.startswith("rubricator-")) and dep.get("version") != f"={version}":
            problems.append(f"Cargo.toml requires {name} {dep.get('version')}, not ={version}")
    if section is None:
        problems.append(f"CHANGELOG.md has no section [{version}]")
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
