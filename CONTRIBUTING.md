# Contributing to rubricator

Thank you for helping! Please read this short guide before opening a pull request.

## Developer Certificate of Origin

Every commit must be signed off to certify the [Developer Certificate of Origin](https://developercertificate.org/):

```sh
git commit -s
```

This adds a `Signed-off-by: Your Name <you@example.org>` line. No CLA is needed. Contributions are licensed under `MIT OR Apache-2.0` (see [README.md](README.md)).

## Before you push

```sh
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

CI also runs on macOS and Windows, checks the MSRV (1.94), regenerates the tables and the expected tokens with the pinned Pygments, fuzzes briefly, and runs `cargo-deny` and `reuse lint`.

User-visible changes get an entry in the "Unreleased" section of [CHANGELOG.md](CHANGELOG.md).

## Repository layout

| Path | Contents |
|---|---|
| `crates/rubricator` | The library: token types and the generated lexers |
| `crates/rubricator-gen` | The generator of the lexers (not published) |
| `tests/corpus` | A directory per language, named as Pygments names it: source files with Pygments' tokens for them (`NAME.tokens`) and snippets of the language's corner cases (`random.json`) |
| `scripts` | `gen_tables.py` generates the character and name tables from Pygments and Python's `unicodedata`; `gen_cases.py` the expected tokens of `tests/corpus` |
| `fuzz` | cargo-fuzz targets |
| `docs/design.md` | The design |

## Fixtures and tables

Never edit `tests/corpus/**/*.tokens`, `random.json` or `crates/rubricator/src/tables.rs` by hand; regenerate them with the Pygments version CI pins:

```sh
python3 -m pip install pygments==2.21.0
python3 -I scripts/gen_tables.py
python3 -I scripts/gen_cases.py
```

## Rules

- **No `unsafe`** (forbidden workspace-wide).
- **No panics on any input.** Library code must not `unwrap`, `expect`, index out of bounds or recurse without a bound.
- **Linear time.** Lexing takes time linear in the length of the code, whatever the input.
<!-- REUSE-IgnoreStart -->
- **Every file carries SPDX headers** (`SPDX-FileCopyrightText` and `SPDX-License-Identifier: MIT OR Apache-2.0`), or is covered by `REUSE.toml`. Code generated from Pygments adds its holder and license (`BSD-2-Clause`) and goes into `COPYRIGHT.md`.
<!-- REUSE-IgnoreEnd -->
