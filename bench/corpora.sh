#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Usage: bench/corpora.sh DIR
#
# Downloads the corpora of the benchmarks into DIR, each from a public source
# at a pinned version (shallow, sparse git clones; npm from its registry),
# writes DIR/corpora.tsv for bench/by_language.sh and bench/compare.sh, and
# prints the corpora as a Markdown table (docs/performance.md has it).
# Corpora already in DIR are kept.
#
# corpora.tsv has a line per language: its name (as rubricator and Pygments
# know it), a description of the corpus, its directory and the patterns of
# its files' names (separated by commas), separated by tabs.
set -eu
[ $# -eq 1 ] || { echo "usage: bench/corpora.sh DIR" >&2; exit 2; }
mkdir -p "$1"
root=$(cd "$1" && pwd)
tab=$(printf '\t')
tsv="$root/corpora.tsv"
sources=$(mktemp)
trap 'rm -f "$sources"' EXIT

# Language, description, source (a GitHub repository or npm), version (a tag,
# or a branch for R), the directories to check out (as git's sparse patterns),
# the patterns of the files' names.
corpora() {
	cat <<'EOF'
python	CPython standard library	python/cpython	v3.14.11	/Lib/	*.py
go	Go standard library (net, crypto, go)	golang/go	go1.27.5	/src/net/ /src/crypto/ /src/go/	*.go
rust	Rust standard library (core, alloc, std)	rust-lang/rust	1.100.1	/library/core/ /library/alloc/ /library/std/	*.rs
c	Linux (kernel, mm, lib, fs/ext4)	torvalds/linux	v7.3	/kernel/ /mm/ /lib/ /fs/ext4/	*.c,*.h
cpp	Boost.JSON	boostorg/json	boost-1.93.0	/include/ /src/	*.hpp,*.ipp,*.cpp
cpp	Boost.Filesystem	boostorg/filesystem	boost-1.93.0	/include/ /src/	*.hpp,*.ipp,*.cpp
cpp	Boost.Regex	boostorg/regex	boost-1.93.0	/include/ /src/	*.hpp,*.ipp,*.cpp
javascript	npm and its dependencies	npm	11.21.3	-	*.js
java	JDK (java.base, java.sql, java.awt)	openjdk/jdk25u	jdk-25.0.5-ga	/src/java.base/share/classes/ /src/java.sql/share/classes/ /src/java.desktop/share/classes/java/awt/	*.java
typescript	Vue (core packages)	vuejs/core	v3.5.47	/packages/	*.ts
csharp	ASP.NET Core (Mvc, Http, Servers)	dotnet/aspnetcore	v10.0.16	/src/Mvc/ /src/Http/ /src/Servers/	*.cs
kotlin	kotlinx.coroutines	Kotlin/kotlinx.coroutines	1.11.0	*.kt	*.kt
swift	SwiftNIO	apple/swift-nio	2.106.0	/Sources/ /Tests/	*.swift
php	Laravel framework	laravel/framework	v12.77.0	/src/	*.php
zig	Zig standard library	ziglang/zig	0.15.2	/lib/std/	*.zig
groovy	Spock	spockframework/spock	spock-2.5	*.groovy	*.groovy
ruby	Ruby standard library	ruby/ruby	v3_4_13	/lib/	*.rb
lua	Neovim's Lua runtime	neovim/neovim	v0.13.0	/runtime/lua/	*.lua
latex	PGF/TikZ	pgf-tikz/pgf	3.1.12	/tex/	*.tex
restructuredtext	CMake documentation	Kitware/CMake	v4.5.1	/Help/	*.rst
yaml	MLT's module descriptions	mltframework/mlt	v7.42.0	/src/modules/	*.yml,*.yaml
make	Linux's Makefiles	torvalds/linux	v7.3	Makefile	Makefile
perl	Perl 5 modules (cpan, dist, lib)	Perl/perl5	v5.44.0	/cpan/ /dist/ /lib/	*.pm
fortran	GCC's Fortran tests	gcc-mirror/gcc	releases/gcc-16.2.0	/gcc/testsuite/gfortran.dg/	*.f90
splus	R's base packages	wch/r-source	tags/R-4-6-2	/src/library/	*.R
EOF
}

# Files and bytes of the files under $1 whose names match the patterns $2.
count() {
	set -f
	expr=""
	for p in $(printf '%s' "$2" | tr ',' ' '); do
		expr="$expr${expr:+ -o} -name $p"
	done
	# shellcheck disable=SC2086
	find "$1" -type f \( $expr \) -print0 | xargs -0 cat | wc -c | tr -d ' '
	# shellcheck disable=SC2086
	find "$1" -type f \( $expr \) | wc -l | tr -d ' '
	set +f
}

printf '| Language | Corpus | Source | Version | Directories | Files | Size |\n|---|---|---|---|---|---:|---:|\n'
corpora | while IFS="$tab" read -r language description source version sparse patterns; do
	dir="$root/$language"
	name=$(basename "$source")
	target="$dir/$name"
	if [ ! -d "$target" ]; then
		mkdir -p "$dir"
		if [ "$source" = npm ]; then
			mkdir -p "$target"
			curl -sSfL "https://registry.npmjs.org/npm/-/npm-$version.tgz" | tar -xzf - -C "$target"
		else
			git -c advice.detachedHead=false clone -q --depth 1 --filter=blob:none --sparse --branch "$version" "https://github.com/$source.git" "$target"
			set -f
			# shellcheck disable=SC2086
			git -C "$target" sparse-checkout set --no-cone $sparse
			set +f
		fi
	fi
	set -- $(count "$target" "$patterns")
	where=$(printf '%s' "$sparse" | sed 's#/\([^ ]*\)/#`\1`#g; s/ /, /g')
	case $sparse in
	/*) ;;
	*) where="all files" ;;
	esac
	[ "$source" = npm ] && where="the package"
	printf '| %s | %s | %s | %s | %s (`%s`) | %s | %s |\n' "$language" "$description" "$source" "$version" "$where" "$patterns" "$2" \
		"$(awk -v b="$1" 'BEGIN { printf "%.1f MiB", b / 1048576 }')"
	printf '%s\t%s\t%s\t%s\n' "$language" "$description" "$dir" "$patterns" >> "$sources"
done
# A language with several sources has one line, for its directory.
awk -F "$tab" -v OFS="$tab" '
	!($1 in d) { order[++n] = $1; d[$1] = $2; dir[$1] = $3; pat[$1] = $4; next }
	{ d[$1] = d[$1] ", " $2 }
	END { for (i = 1; i <= n; i++) { l = order[i]; print l, d[l], dir[l], pat[l] } }
' "$sources" > "$tsv"
