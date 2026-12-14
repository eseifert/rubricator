# Copyright and licenses

rubricator is Copyright 2026 Erich Seifert and licensed under either the Apache License, Version 2.0 (`LICENSE-APACHE`) or the MIT license (`LICENSE-MIT`), at your option.

Its lexers are ported or generated from the grammars of Pygments, and its character tables generated from Pygments and the Unicode Character Database; they keep their licenses besides. Each source file names its licenses in its SPDX header (or in `REUSE.toml`), and the license texts are in `LICENSES/`.

| Files | Derived from | Copyright | License |
|---|---|---|---|
| `crates/rubricator/src/lib.rs`, `crates/rubricator/src/engine.rs`, `crates/rubricator-gen/src/tokens.rs` | Pygments' token types and `RegexLexer` | 2006-2025 the Pygments team | BSD-2-Clause |
| `crates/rubricator/src/generated/*`, `crates/rubricator-data-*/src/*.bin` | Pygments' lexers (generated from `grammars`) | 2006-2025 the Pygments team | BSD-2-Clause |
| `crates/rubricator/src/custom/*.rs` | The Python code of Pygments' lexers (ported) | 2006-2025 the Pygments team | BSD-2-Clause |
| `crates/rubricator/src/custom/robotframework.rs` | Pygments' Robot Framework lexer, which is Robot Framework's own code | 2006-2025 the Pygments team; 2012 Nokia Siemens Networks Oyj | BSD-2-Clause, Apache-2.0 |
| `crates/rubricator/src/analyse/lexers.rs` | Pygments' analysers (`analyse_text`, ported) | 2006-2025 the Pygments team | BSD-2-Clause |
| `grammars/*.toml` | Pygments' lexers (snapshots of their rules) | 2006-2025 the Pygments team | BSD-2-Clause |
| `crates/rubricator/src/tables.rs` | Pygments' lexer names, file name patterns and MIME types; the Unicode Character Database (through Python's `unicodedata`) | 2006-2025 the Pygments team; 1991-2026 Unicode, Inc. | BSD-2-Clause, Unicode-3.0 |
| `tests/lookups.json`, `tests/analysers.json` | Pygments' file name patterns and MIME types, and the scores of its analysers | 2006-2025 the Pygments team | BSD-2-Clause |
| `crates/rubricator-gen/src/tables.rs` | The Unicode Character Database (through Python's `unicodedata` and `re`) | 1991-2026 Unicode, Inc. | Unicode-3.0 |
