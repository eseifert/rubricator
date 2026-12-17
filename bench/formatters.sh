#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Compares rubricator's formatters with Pygments' on the same tokens.
#
# Usage: bench/formatters.sh LANGUAGE [ROUNDS] < LIST
#
# LIST has the paths of the files (one per line). For each formatter, both
# lex all files first and then format their tokens ROUNDS times (default 5;
# the fastest counts): bench/src/bin/format.rs and bench/pygments_format.py
# (Pygments 2.21.0, as pinned). Prints a Markdown table: MiB of code per
# second, how many times as fast, and the most heap formatting one file took
# (dhat and tracemalloc, counted alike).
set -eu
language=$1
rounds=${2:-5}
list=$(mktemp)
trap 'rm -f "$list"' EXIT
cat > "$list"
# FORMAT names a build of the program to measure instead (an earlier one).
format=${FORMAT:-bench/target/release/format}
if [ -z "${FORMAT:-}" ]; then
  cargo build -q --release --manifest-path bench/Cargo.toml --bin format
fi
echo "| Formatter | rubricator MiB/s | Pygments MiB/s | × | rubricator memory | Pygments memory |"
echo "|---|---:|---:|---:|---:|---:|"
for formatter in html "html noclasses linenos=inline" terminal terminal256 terminal16m latex rtf svg raw text; do
  # The formatter and its options.
  set -- $formatter
  name=$1
  shift
  ours=$("$format" "$name" "$language" "$rounds" "$@" < "$list")
  theirs=$(python3 -I bench/pygments_format.py "$name" "$language" "$rounds" "$@" < "$list")
  speed() { echo "$1" | sed -E 's/.* ([0-9.]+) MiB\/s.*/\1/'; }
  memory() { echo "$1" | sed -E 's/.*memory ([0-9?]+) KiB.*/\1 KiB/'; }
  a=$(speed "$ours")
  b=$(speed "$theirs")
  times=$(awk -v a="$a" -v b="$b" 'BEGIN { printf "%.0f", a / b }')
  echo "| $formatter | $a | $b | $times | $(memory "$ours") | $(memory "$theirs") |"
done
