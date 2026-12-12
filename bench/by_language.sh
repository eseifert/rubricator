#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Usage: bench/by_language.sh CORPORA   (from the repository)
#
# CORPORA is the corpora.tsv that bench/corpora.sh writes: a line per
# language, with its name (as rubricator and Pygments know it), a
# description of the corpus, its directory and the patterns of its files'
# names (separated by commas), separated by tabs. Prints a Markdown table of
# rubricator's and Pygments' speed per language (rubricator on all files,
# fastest of five rounds; Pygments on the first 4 MiB of them, once), the
# files in the order of their paths.
set -eu
tab=$(printf '\t')
list=$(mktemp)
trap 'rm -f "$list"' EXIT
cargo build --release --quiet --all-features --example speed
printf '| Language | Corpus | rubricator | Pygments | Ratio |\n|---|---|---:|---:|---:|\n'
while IFS="$tab" read -r language corpus dir patterns; do
	set -f
	expr=""
	for p in $(printf '%s' "$patterns" | tr ',' ' '); do
		expr="$expr${expr:+ -o} -name $p"
	done
	# shellcheck disable=SC2086
	find "$dir" -type f \( $expr \) | LC_ALL=C sort > "$list"
	set +f
	ours=$(target/release/examples/speed "$language" 5 < "$list" | sed -E 's/.*, ([0-9.]+) MiB\/s.*/\1/')
	theirs=$(python3 -I bench/pygments_speed.py "$language" 4 < "$list" | sed -E 's/.*, ([0-9.]+) MiB\/s.*/\1/')
	ratio=$(awk -v a="$ours" -v b="$theirs" 'BEGIN { printf "%.0f×", a / b }')
	printf '| %s | %s | %s MiB/s | %s MiB/s | %s |\n' "$language" "$corpus" "$ours" "$theirs" "$ratio"
done < "$1"
