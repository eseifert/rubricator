#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Usage: bench/compare.sh CORPORA [ROUNDS]   (from the repository)
#
# Compares rubricator's speed and memory with other highlighters' and prints
# two Markdown tables, of MiB/s and of the peak memory beyond the files read
# (MiB): a row per highlighter, a column per language. CORPORA is
# the corpora.tsv that bench/corpora.sh writes (see bench/by_language.sh);
# the languages compared are python, latex, c, go and javascript, others are
# left out. Each highlighter reads the same files (all under the corpus'
# directory with one of its extensions, valid UTF-8) and gets each whole; the
# fastest of ROUNDS (default 3) rounds counts:
#
# - rubricator, syntect and tree-sitter: bench/src/main.rs (cargo);
# - Chroma: bench/chroma (Go);
# - Skylighting: bench/skylighting (Haskell, built and run with Podman);
# - Pygments: bench/pygments_bench.py (Python).
#
# The memory: each highlighter alone in a process (BENCH_ONLY), one round:
# its peak memory (Linux's VmHWM) less the memory after reading the files
# (VmRSS, after a garbage collection where there is one).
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
	python3 -I bench/pygments_bench.py "$language" "$dir" "$extensions" "$rounds" < /dev/null >> "$out.tsv" 2>> "$out.corpus"
	# Every highlighter must have read the same files.
	if [ "$(sed -E 's/ \(.*//' "$out.corpus" | sort -u | wc -l)" -ne 1 ]; then
		echo "the highlighters read different files for $language:" >&2
		cat "$out.corpus" >&2
		exit 1
	fi
	# The memory of each highlighter alone.
	cut -f1 "$out.tsv" | while IFS= read -r name; do
		case $name in
		chroma*) line=$(BENCH_ONLY="$name" "$tmp/chroma-bench" "$language" "$dir" "$extensions" 1 2> /dev/null < /dev/null) ;;
		skylighting*) line=$(bench/skylighting/run.sh "$language" "$dir" "$extensions" 1 2> /dev/null < /dev/null) ;;
		pygments*) line=$(python3 -I bench/pygments_bench.py "$language" "$dir" "$extensions" 1 2> /dev/null < /dev/null) ;;
		*) line=$(BENCH_ONLY="$name" bench/target/release/rubricator-bench "$language" "$dir" "$extensions" 1 2> /dev/null < /dev/null) ;;
		esac
		printf '%s\t%s\n' "$name" "$(printf '%s' "$line" | cut -f4)"
	done > "$out.memory"
	echo "- $language: $corpus, $(sed -E 's/^[a-z]+: //; s/, best.*//' "$out.corpus" | head -n 1)" >> "$tmp/corpora.md"
done < "$1"

# The tables: the highlighters in the order of the first language's lines.
first=${languages# }
first=${first%% *}
# table SUFFIX AWK: a table of the files $tmp/LANGUAGE.SUFFIX, each value
# the second field as AWK prints it.
table() {
	printf '|'
	for language in $languages; do printf ' | %s' "$language"; done
	printf ' |\n|---'
	for language in $languages; do printf '|---:'; done
	printf '|\n'
	cut -f1 "$tmp/$first.tsv" | while IFS= read -r name; do
		printf '| %s' "$name"
		for language in $languages; do
			value=$(awk -F "$tab" -v n="$name" "\$1 == n { $2 }" "$tmp/$language.$1")
			printf ' | %s' "${value:-}"
		done
		printf ' |\n'
	done
}
printf 'MiB/s:\n\n'
table tsv 'print $2'
printf '\nPeak memory beyond the files read, MiB:\n\n'
table memory 'printf "%.1f", $2 / 1024'
printf '\nCorpora:\n\n'
cat "$tmp/corpora.md"
