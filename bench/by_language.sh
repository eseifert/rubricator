#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Usage: bench/by_language.sh CORPORA
#
# CORPORA has a line per language: its name (as rubricator and Pygments know
# it), a description of the corpus, and the file that lists the corpus'
# files, separated by tabs. Prints a Markdown table of rubricator's and
# Pygments' speed per language (rubricator on all files, fastest of five
# rounds; Pygments on the first 4 MiB of them, once).
set -eu
cargo build --release --quiet --all-features --example speed
printf '| Language | Corpus | rubricator | Pygments | Ratio |\n|---|---|---:|---:|---:|\n'
while IFS="$(printf '\t')" read -r language corpus list; do
	ours=$(target/release/examples/speed "$language" 5 < "$list" | sed -E 's/.*, ([0-9.]+) MiB\/s.*/\1/')
	theirs=$(python3 -I bench/pygments_speed.py "$language" 4 < "$list" | sed -E 's/.*, ([0-9.]+) MiB\/s.*/\1/')
	ratio=$(awk -v a="$ours" -v b="$theirs" 'BEGIN { printf "%.0f×", a / b }')
	printf '| %s | %s | %s MiB/s | %s MiB/s | %s |\n' "$language" "$corpus" "$ours" "$theirs" "$ratio"
done < "$1"
