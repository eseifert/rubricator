#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Usage: bench/compare.sh CORPORA [ROUNDS]   (from the repository)
#
# Compares rubricator's speed with other highlighters' and prints a Markdown
# table of MiB/s: a row per highlighter, a column per language. CORPORA is
# the corpora.tsv that bench/corpora.sh writes (see bench/by_language.sh);
# the languages compared are python, latex, c, go and javascript, others are
# left out. Each highlighter reads the same files (all under the corpus'
# directory with one of its extensions, valid UTF-8) and gets each whole; the
# fastest of ROUNDS (default 3) rounds counts:
#
# - rubricator, syntect and tree-sitter: bench/src/main.rs (cargo);
# - Chroma: bench/chroma (Go);
# - Skylighting: bench/skylighting (Haskell, built and run with Podman);
# - Pygments: bench/pygments_speed.py, on the first 4 MiB, once.
set -eu
rounds=${2:-3}
tab=$(printf '\t')
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

(cd bench && cargo build --release --quiet)
(cd bench/chroma && go build -o "$tmp/chroma-bench" .)

languages=""
while IFS="$tab" read -r language corpus dir patterns; do
	case $language in
	python | latex | c | go | javascript) ;;
	*) continue ;;
	esac
	# The tools take extensions: *.c,*.h is c,h.
	extensions=$(printf '%s' "$patterns" | sed 's/\*\.//g')
	languages="$languages $language"
	out="$tmp/$language"
	bench/target/release/rubricator-bench "$language" "$dir" "$extensions" "$rounds" < /dev/null > "$out.tsv" 2> "$out.corpus"
	"$tmp/chroma-bench" "$language" "$dir" "$extensions" "$rounds" < /dev/null >> "$out.tsv" 2>> "$out.corpus"
	bench/skylighting/run.sh "$language" "$dir" "$extensions" "$rounds" < /dev/null >> "$out.tsv" 2> "$tmp/skylighting.log"
	grep 'files,' "$tmp/skylighting.log" >> "$out.corpus" || true
	# Every highlighter must have read the same files.
	if [ "$(sed -E 's/ \(.*//' "$out.corpus" | sort -u | wc -l)" -ne 1 ]; then
		echo "the highlighters read different files for $language:" >&2
		cat "$out.corpus" >&2
		exit 1
	fi
	set -f
	expr=""
	for p in $(printf '%s' "$patterns" | tr ',' ' '); do
		expr="$expr${expr:+ -o} -name $p"
	done
	# shellcheck disable=SC2086
	find "$dir" -type f \( $expr \) | LC_ALL=C sort > "$tmp/$language.list"
	set +f
	pygments=$(python3 -I bench/pygments_speed.py "$language" 4 < "$tmp/$language.list" | sed -E 's/.*, ([0-9.]+) MiB\/s.*/\1/')
	printf 'Pygments 2.21\t%s\t-\n' "$pygments" >> "$out.tsv"
	echo "- $language: $corpus, $(sed -E 's/^[a-z]+: //; s/, best.*//' "$out.corpus" | head -n 1)" >> "$tmp/corpora.md"
done < "$1"

# The table: the highlighters in the order of the first language's lines.
first=${languages# }
first=${first%% *}
printf '|'
for language in $languages; do printf ' | %s' "$language"; done
printf ' |\n|---'
for language in $languages; do printf '|---:'; done
printf '|\n'
cut -f1 "$tmp/$first.tsv" | while IFS= read -r name; do
	printf '| %s' "$name"
	for language in $languages; do
		value=$(awk -F "$tab" -v n="$name" '$1 == n { print $2 }' "$tmp/$language.tsv")
		printf ' | %s' "${value:-}"
	done
	printf ' |\n'
done
printf '\nCorpora:\n\n'
cat "$tmp/corpora.md"
