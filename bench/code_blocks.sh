#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Usage: bench/code_blocks.sh DIR   (from the repository; needs gh)
#
# Counts the languages of code blocks in documentation, which the choice of
# the lexers on by default rests on (docs/design.md): fetches the
# documentation of 16 projects into DIR/docs at pinned commits (shallow,
# sparse clones of their documentation folders) and the READMEs of the
# repositories in bench/readmes.txt into DIR/readmes (as they are now, through
# gh), and prints a table: per lexer (as Pygments names it), whether it is on
# by default, its mean share of the code blocks of the projects, the projects
# with at least 5 blocks in it, the READMEs with one, and all its blocks.
set -eu
[ $# -eq 1 ] || { echo "usage: bench/code_blocks.sh DIR" >&2; exit 2; }
mkdir -p "$1/docs" "$1/readmes"
root=$(cd "$1" && pwd)

# Repository, commit, documentation folder.
while read -r repo sha dir; do
	d="$root/docs/$(echo "$repo" | tr / _)"
	[ -d "$d/.git" ] && continue
	git init -q "$d"
	git -C "$d" remote add origin "https://github.com/$repo.git"
	git -C "$d" sparse-checkout set --no-cone "/$dir/"
	git -C "$d" fetch -q --depth 1 --filter=blob:none origin "$sha"
	git -C "$d" checkout -q FETCH_HEAD
done <<'LIST'
python/cpython a9b5de416677952acc3539808c727c40569fd02c Doc
django/django 56b3b1bf02099ec86c6a4ef7ed17dd674689cedd docs
numpy/numpy 9e5bfaca7bdb6f74a20dcd445406b59391c3a7e2 doc
scikit-learn/scikit-learn d42ef1273969e650154eeb0239fe51b740c35e87 doc
sphinx-doc/sphinx 456bf308c6fdf530a7f3e03098462470381bca93 doc
torvalds/linux 368c8aaaef5e76664339c54d364cd65e0a1970b0 Documentation
ansible/ansible-documentation f345cdf4469ffe7ed6691121a46b6cae0add6eac docs/docsite/rst
Kitware/CMake 265c91620a136461a57ace5b4dc0f265cf34d262 Help
kubernetes/website cc19388ff745f6e1c5e887d228308c10290fcb22 content/en
mdn/content 11449f5f9b7c64af49c2a1c54e3332e473ace92b files/en-us
rust-lang/book c976903459e37407cfa6964530ea3469957b3549 src
docker/docs 79433868d4795f4a5a72c5d036f22ef3f191e856 content
microsoft/vscode-docs 4a7b499a600f8cce47dc8703749005c84cf3d8f6 docs
fastapi/fastapi a11076c7e22a1d756f3641e7e4a8d8b4b886b229 docs/en
squidfunk/mkdocs-material 72dc8e97f18e85171f42704becd43cd9454d58de docs
hashicorp/web-unified-docs 45641ae02939c750eeca1c9d3b36f420dc1d5582 content
LIST

grep -v '^#' bench/readmes.txt | while read -r repo; do
	f="$root/readmes/$(echo "$repo" | tr / _).md"
	[ -s "$f" ] && continue
	gh api "repos/$repo/readme" -H "Accept: application/vnd.github.raw" > "$f" 2> /dev/null || rm -f "$f"
done

python3 -I bench/code_blocks.py "$root/docs" "$root/readmes" docs/lexers.md
