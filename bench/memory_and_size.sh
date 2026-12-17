#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Usage: bench/memory_and_size.sh [PER_LEXER.tsv]   (from the repository)
#
# Prints, as Markdown, the sizes of what rubricator ships and builds (the
# data of the lexers, the packaged crates, a stripped binary with the lexers
# on by default and with all of them), then the memory the lexers take
# (bench/src/bin/memory.rs; PER_LEXER.tsv gets its figures per lexer).
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

size() { wc -c < "$1" | tr -d ' '; }
mib() { awk -v b="$1" 'BEGIN { printf "%.1f MiB", b / 1048576 }'; }
kib() { awk -v b="$1" 'BEGIN { printf "%.0f KiB", b / 1024 }'; }

# The data of the lexers: one compressed file per grammar, in the library
# (the lexers on by default) and in the data crates (the others).
sizes=$(for f in crates/rubricator/src/generated/*.bin crates/rubricator-data-*/src/*.bin; do size "$f"; done | sort -n)
count=$(printf '%s\n' "$sizes" | wc -l | tr -d ' ')
total=$(printf '%s\n' "$sizes" | awk '{ s += $1 } END { print s }')
median=$(printf '%s\n' "$sizes" | awk -v n="$count" 'NR == int(n / 2) + 1')
largest=$(printf '%s\n' "$sizes" | tail -n 1)

# The crates as crates.io gets them: the library (what a build with the
# lexers on by default downloads) and each data crate, packaged together, as
# the library's package needs the others'.
packages=$(cargo package --workspace --exclude rubricator-gen --no-verify --allow-dirty 2>&1 | sed -nE \
    -e 's/.*Packaging ([a-z0-9-]+) v.*/\1/p' \
    -e 's/.*Packaged ([0-9]+) files, ([0-9.]+)([KMG]iB) \(([0-9.]+)([KMG]iB) compressed\).*/\2 \3 (\4 \5 compressed)/p' |
    paste - - | sort)

# A program that uses a lexer: the speed example, stripped.
cargo build --release --quiet -p rubricator --example speed
strip -o "$tmp/default" target/release/examples/speed
cargo build --release --quiet -p rubricator --all-features --example speed
strip -o "$tmp/all" target/release/examples/speed

printf '| Size | |\n|---|---:|\n'
printf '| Data of the lexers (%s files) | %s (median %s, largest %s) |\n' "$count" "$(mib "$total")" "$(kib "$median")" "$(kib "$largest")"
printf '%s\n' "$packages" | while IFS='	' read -r crate package; do
    printf '| Crate `%s`, packaged | %s |\n' "$crate" "$package"
done
printf '| Stripped binary, lexers on by default | %s |\n' "$(mib "$(size "$tmp/default")")"
printf '| Stripped binary, all lexers | %s |\n' "$(mib "$(size "$tmp/all")")"
printf '\n'
cd bench
cargo build --release --quiet --bin memory
./target/release/memory .. "$@"
