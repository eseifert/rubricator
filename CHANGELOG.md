# Changelog

All notable changes to rubricator are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crates follow [Semantic Versioning](https://semver.org/) (before 1.0, a minor version may break compatibility).

## [Unreleased]

### Added

- Token types of Pygments with their short and long class names, lookup of lexers by Pygments' names and aliases (`Lexer::by_name`, `is_pygments_name`), and lexers for Python and TeX/LaTeX, ported from Pygments 2.21 by hand, which give Pygments' tokens (checked on sample files, snippets of corner cases and, outside CI, CPython's standard library and 400 TeX files) and take time linear in the length of the code.
