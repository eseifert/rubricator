#!/bin/sh
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Usage: bench/skylighting/run.sh LANGUAGE DIR EXTENSIONS [ROUNDS]
#
# Builds Main.hs in the official Haskell image with Podman (the packages
# Cabal builds stay in the volume skylighting-bench, so only the first run
# builds Skylighting) and runs it on DIR, mounted read-only. The versions are
# those of cabal.project.freeze.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
dir=$(cd "$2" && pwd)
image=docker.io/library/haskell:9.10
# Cabal's index is fetched once: tested by its cache, which an update that
# was cut off has not written yet.
podman run --rm \
	-v "$here":/src:ro \
	-v skylighting-bench:/root/.cabal \
	-v "$dir":/corpus:ro \
	-w /src "$image" \
	sh -c '[ -f /root/.cabal/packages/hackage.haskell.org/01-index.cache ] || cabal update -v0
cabal build -v0 --builddir=/root/.cabal/build exe:skylighting-bench >&2
"$(cabal list-bin -v0 --builddir=/root/.cabal/build skylighting-bench)" "$@"' \
	sh "$1" /corpus "$3" "${4:-3}"
