# Copyright and licenses

rubricator is Copyright 2026 Erich Seifert and licensed under either the Apache License, Version 2.0 (`LICENSE-APACHE`) or the MIT license (`LICENSE-MIT`), at your option.

Its lexers are ported or generated from the grammars of Pygments, and its character tables generated from Pygments and the Unicode Character Database; they keep their licenses besides. Each source file names its licenses in its SPDX header (or in `REUSE.toml`), and the license texts are in `LICENSES/`.

| Files | Derived from | Copyright | License |
|---|---|---|---|
| `crates/rubricator/src/lib.rs`, `crates/rubricator/src/lexers/*.rs` | Pygments' lexers (`pygments/lexers/python.py`, `pygments/lexers/markup.py`) and token types | 2006-2025 the Pygments team | BSD-2-Clause |
| `grammars/*.toml` | Pygments' lexers (snapshots of their rules) | 2006-2025 the Pygments team | BSD-2-Clause |
| `crates/rubricator/src/tables.rs` | Pygments' `unistring` and lexer names; the Unicode Character Database (through Python's `unicodedata`) | 2006-2025 the Pygments team; 1991-2026 Unicode, Inc. | BSD-2-Clause, Unicode-3.0 |
