# rubricator

Fast syntax highlighting with the lexers of [Pygments](https://pygments.org), compiled to Rust.

rubricator splits source code into tokens of Pygments' token types, exactly as Pygments' lexers do, so that tools can highlight code as Pygments would and use its style sheets. Its lexers are generated from Pygments' grammars as Rust code: they take time linear in the length of the code, never backtrack, need no regular expression engine at run time and contain no `unsafe` code. A rubricator, in medieval manuscripts, was the scribe who added the red headings and highlights.

> **Status:** early development; there are no lexers yet. [docs/design.md](docs/design.md) describes the design.

## License

rubricator is licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option. Its lexers are generated from Pygments' grammars, which are under the 2-Clause BSD license ([COPYRIGHT.md](COPYRIGHT.md)).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in rubricator by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
