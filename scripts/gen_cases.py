#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Regenerate the expected tokens of tests/corpus with Pygments.

Usage: python3 -I scripts/gen_cases.py

Each directory of tests/corpus is named after a language (a name Pygments
knows it by). For each source file NAME in it, NAME.tokens gets Pygments'
tokens for it, adjacent tokens of the same type joined and without the line
end Pygments adds at the end (as rubricator gives them, and as docutils'
``utils.code_analyzer`` does): a JSON list of ``[classes, text]``, where the
classes are the parts of the token type's name in lowercase, without
``token`` and ``text``, joined by spaces. ``random.json`` gets snippets made of
each language's FRAGMENTS (with a fixed seed), with their tokens, which try
the lexers' corner cases. rubricator's lexers must give exactly these tokens. tests/lookups.json gets the
lexers Pygments picks for file names and MIME types.
"""

import json
import pathlib
import random
import sys

import pygments
from pygments.lexers import LEXERS, find_lexer_class_for_filename, get_lexer_by_name, get_lexer_for_mimetype

PYGMENTS_VERSION = "2.21.0"
CORPUS = pathlib.Path("tests/corpus")
LOOKUPS = pathlib.Path("tests/lookups.json")
SNIPPETS = 200

FRAGMENTS = {
    "python": [
        "def", "class", " ", "  ", "\t", "\n", "\n    ", "match", "case", "_", "x", "self", "print",
        "__init__", "__name__", 'f"', "f'", 'rb"', "u'", 'b"', 'r"', 'rf"', 'Rt"', 'fr"', '"""', "'''",
        '"', "'", "{", "}", "{{", "}}", "!r", ":>10", ":", "=", "\\", "\\n", "\\N{DASH}", "\\x4", "\\u12",
        "\\777", "%s", "%(a)5.2f", "%", "{0.x[1]}", "{a!s:<{w}}", "1", "1_0", "0x_F", "0o7", "1.", ".5",
        "1e5", "1j", "1e+_", ".", "(", ")", "[", "]", ",", ";", "@", "@deco", "->", "**", "!=", ":=", "!",
        "$", "?", "`", "#", "# c\n", "#!/py\n", "import", "from", "as", "None", "True", "yield", " from",
        "async", " for", "await", "lambda", "in", "not", "é", "ñame", "\U0001d431", "Ⅰ",
        "٣", "lazy", "type", "ifx", "_x", "x_",
    ],
    "go": [
        "package", "import", "func", "type", "struct", "interface", "map", "chan", "<-", "go", "defer",
        "range", "select", "case", "default", ":=", "=", " ", "\t", "\n", "x", "_", "fmt", ".", "Println",
        "(", ")", "{", "}", "[", "]", ",", ";", "int", "string", "error", "nil", "true", "iota", "1", "0x1F",
        "0o7", "0b1", "1_000", "1.5e3", ".5", "2i", "'a'", "'\\n'", "'\\u00e9'", "'", '"', '"\\t"', "\\",
        "`raw`", "`", "//", "// c\n", "/*", "*/", "+", "-", "*", "/", "%", "&^", "...", "~", "é", "[T any]",
        "if", "else", "for", "return", "goto", "label:", "@", "#",
    ],
    "java": [
        "class", "interface", "enum", "record", "public", "private", "static", "final", "void", "int",
        "String", "var", "new", "return", "if", "else", "for", "switch", "case", "->", "default", "yield",
        "sealed", "non-sealed", "permits", "@Override", "@", "import", "package", "java.util.*", "x", "_",
        "$x", " ", "\t", "\n", "(", ")", "{", "}", "[", "]", "<", ">", "<?>", ",", ";", ".", ":", "::",
        "=", "+", "-", "*", "/", "%", "1", "1L", "0x1F", "0b1", "017", "1_000", "1.5e3", ".5f", "1d",
        "'a'", "'\\n'", "'\\u00e9'", "'", '"', '"\\t"', '"""\n', "\\", "//", "// c\n", "/*", "/**", "*/",
        "true", "null", "this", "super", "instanceof", "throws", "é", "label:", "#",
    ],
    "javascript": [
        "function", "class", "const", "let", "var", "return", "if", "else", "for", "of", "in", "new",
        "this", "async", "await", "yield", "import", "export", "from", "default", "typeof", "=>", " ",
        "\t", "\n", "x", "_", "$", "#priv", "(", ")", "{", "}", "[", "]", ",", ";", ".", "?.", "??", ":",
        "?", "=", "==", "===", "+", "-", "*", "/", "/a/g", "/[/]/", "%", "**", "!", "~", "1", "1n",
        "0x1F", "0b1", "0o7", "1_000", "1.5e3", ".5", "'", '"', "`", "${", "'a\\'b'", '"\\u00e9"',
        "\\", "//", "// c\n", "/*", "*/", "true", "null", "undefined", "NaN", "é", "label:", "@", "#!",
    ],
    "typescript": [
        "function", "class", "interface", "type", "enum", "namespace", "declare", "module", "abstract",
        "readonly", "private", "public", "implements", "extends", "keyof", "typeof", "infer", "is",
        "as", "satisfies", "const", "let", "return", "import", "export", "from", ":", "<", ">", "<T>",
        "number", "string", "any", "never", "unknown", " ", "\t", "\n", "x", "_", "$", "(", ")", "{",
        "}", "[", "]", ",", ";", ".", "?", "!", "=", "=>", "|", "&", "+", "/", "/a/g", "1", "1n",
        "0x1F", "1.5", "'", '"', "`", "${", "\\", "//", "// c\n", "/*", "*/", "@dec", "@", "é", "#x",
    ],
    "zig": [
        "const", "var", "fn", "pub", "struct", "enum", "union", "error", "!", "?", "try", "catch",
        "orelse", "defer", "errdefer", "comptime", "test", "@import", "@as", "@", "std", ".", ".{", "x",
        "_", "u8", "i32", "f64", "usize", "anyerror", "void", "null", "undefined", "true", " ", "\t", "\n",
        "(", ")", "{", "}", "[", "]", ",", ";", ":", "=", "==", "+", "-", "*", "/", "%", "|", "|x|", "&",
        "1", "0x1F", "0o7", "0b1", "1_000", "1.5e3", "0x1.8p3", "'a'", "'\\n'", "'\\u{e9}'", "'", '"',
        '"\\t"', "\\\\ ml\n", "\\", "//", "// c\n", "/// d\n", "//! t\n", "é", "#",
    ],
    "ini": [
        "[", "]", "[section]", "key", " ", "=", " = ", ":", "value", '"', "'", ";", "; c\n", "#",
        "# c\n", "\n", "\t", "  ", "\\", "é", "1", "true", "a.b", "-",
    ],
    "toml": [
        "[", "]", "[[", "]]", "[table]", "key", "a.b", '"key"', " ", "=", " = ", "\n", "\t", '"', "'",
        '"""', "'''", '"\\u00e9"', '"\\n"', "\\", "#", "# c\n", "1", "+1", "-1", "1_000", "0x1F", "0o7",
        "0b1", "1.5", "1e5", "inf", "nan", "true", "false", "1979-05-27", "07:32:00",
        "1979-05-27T07:32:00Z", "{", "}", ",", ".", "é",
    ],
    "xml": [
        "<", ">", "</", "/>", "<root", "</root>", "<a:b", " ", "\n", "\t", "attr", "=", '"', "'", '"v"',
        "'v'", "text", "&amp;", "&#233;", "&", ";", "<!--", "-->", "<![CDATA[", "]]>", "<?xml", "?>",
        "<!DOCTYPE", "é", ":", "-", "_",
    ],
    "diff": [
        "+", "-", " ", "@@ -1 +1 @@", "@@", "diff --git a/x b/x", "index 1..2", "--- a/x", "+++ b/x",
        "\n", "x", "!", "*", "***", "Only in", "\\ No newline at end of file", "\t", "=", "é",
    ],
    "rust": [
        "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "for", "in", "match", "if", "else",
        "loop", "return", "use", "mod", "crate", "self", "Self", "super", "where", "as", "dyn", "async",
        "await", "move", "unsafe", "'a", "'static", "'outer:", "&", "&mut", "*", "->", "=>", "::", " ",
        "\t", "\n", "x", "_", "r#type", "String", "Vec<T>", "i32", "u8", "(", ")", "{", "}", "[", "]", "<",
        ">", ",", ";", ".", "..", "..=", ":", "=", "==", "+", "-", "/", "%", "!", "?", "#", "#[derive(Debug)]",
        "#![allow(x)]", "1", "1u8", "1_000", "0xFF", "0o7", "0b1", "1.5e3", "1f64", "'a'", "'\\n'",
        "'\\u{e9}'", "b'x'", "'", '"', '"\\""', 'r"', 'r#"', '"#', 'r##"', '"##', 'br"', 'b"', "\\",
        "//", "// c\n", "/// d\n", "/*", "*/", "println!", "macro_rules!", "$x", "é",
    ],
    "bash": [
        "echo", "if", "then", "else", "fi", "for", "do", "done", "case", "esac", "in", ";;", "function",
        "local", "export", "x=1", "$x", "${x}", "${x:-y}", "${#x}", "$(", "$((", "))", "`", "$@", "$1",
        "$?", "'", '"', "$'", "\\", " ", "\t", "\n", "x", "-f", "--opt", "|", "||", "&&", "&", ";", ">",
        ">>", "2>&1", "<", "<<EOF\n", "<<-'E'\n", "EOF", "E", "(", ")", "{", "}", "[[", "]]", "[", "]",
        "=", "==", "!", "~", "*", "?", "#", "# c\n", "#!/bin/sh\n", "1", "0x1F", "é",
    ],
    "cmake": [
        "set(", "if(", "endif()", "foreach(", "function(", "message(", "project(", "add_library(", ")",
        "(", " ", "\t", "\n", "x", "VAR", "${x}", "$ENV{x}", "$<x>", '"', '"s"', "\\", "\\n", "#",
        "# c\n", "#[[", "]]", "#[=[", "]=]", "[[", "[=[", "ON", "AND", "NOT", "1", "1.2", ";", "é",
    ],
    "c": [
        "#include <x.h>\n", "#define X 1\n", "#if 0\n", "#endif\n", "#", "int", "char", "void", "size_t",
        "uint8_t", "FILE", "struct", "typedef", "static", "const", "return", "if", "else", "for", "switch",
        "case", "default:", "label:", "x", "_x", "main", " ", "\t", "\n", "(", ")", "{", "}", "[", "]", ",",
        ";", ".", "->", "*", "&", "=", "==", "+", "-", "/", "%", "?", ":", "1", "1u", "1UL", "0x1F", "017",
        "1.5e3", ".5f", "'a'", "'\\n'", "L'x'", "'", '"', '"\\t"', "\\", "\\\n", "//", "// c\n", "/*", "*/",
        "é",
    ],
    "cpp": [
        "class", "struct", "template", "<typename T>", "namespace", "using", "auto", "constexpr",
        "public:", "virtual", "override", "noexcept", "nullptr", "new", "delete", "co_await", "::", "std",
        "int", "bool", "x", "_x", " ", "\t", "\n", "(", ")", "{", "}", "[", "]", "[[nodiscard]]", "<", ">",
        ",", ";", ".", "->", "*", "&", "&&", "=", "+", "-", "/", "1", "1'000", "0x1F", "1.5e3", "1.f",
        "'a'", "u8'a'", "'", '"', 'R"(raw)"', 'R"x(', ')x"', '"s"s', "\\", "//", "// c\n", "/*", "*/",
        "#include <x>\n", "#", "é",
    ],
    "csharp": [
        "class", "struct", "record", "interface", "namespace", "using", "public", "static", "async",
        "await", "var", "new", "return", "if", "else", "foreach", "in", "switch", "case", "=>", "get;",
        "set;", "x", "_x", "@x", " ", "\t", "\n", "(", ")", "{", "}", "[", "]", "[Attr]", "<", ">", ",", ";",
        ".", "?.", "??", "?", ":", "=", "+", "-", "/", "1", "1m", "1L", "0x1F", "1.5e3", "'a'", "'\\n'",
        "'", '"', '@"', '$"', '$"{x}"', '"\\""', "\\", "//", "// c\n", "///", "/*", "*/", "#region", "é",
    ],
    "lua": [
        "local", "function", "end", "if", "then", "else", "for", "in", "do", "while", "repeat", "until",
        "return", "nil", "true", "and", "not", "print", "string.format", "table.insert", "io.write",
        "a.b", "x", "_x", " ", "\t", "\n", "(", ")", "{", "}", "[", "]", ",", ";", ".", "..", "...", ":",
        "::", "=", "==", "~=", "+", "-", "/", "//", "#", "1", "0x1F", "1.5e3", "'", '"', '"\\""', "[[",
        "]]", "[==[", "]==]", "\\", "--", "-- c\n", "--[[", "é",
    ],
    "php": [
        "<?php ", "?>", "<?=", "<p>", "echo", "function", "class", "public", "return", "if", "foreach",
        "as", "fn", "=>", "match", "new", "$x", "$this", "->", "::", "strlen", "array_map", "x", "_x",
        " ", "\t", "\n", "(", ")", "{", "}", "[", "]", ",", ";", ".", "=", "===", "+", "-", "/", "1",
        "0x1F", "1.5e3", "'", '"', '"$x"', '"{$x}"', "<<<EOT\n", "EOT;\n", "<<<'N'\n", "\\", "//", "#",
        "// c\n", "/*", "*/", "#[A]", "é",
    ],
    "swift": [
        "func", "let", "var", "struct", "class", "enum", "protocol", "extension", "import", "return",
        "if", "guard", "else", "for", "in", "switch", "case", "throws", "try", "await", "self", "Self",
        "nil", "String", "Int", "NSObject", "UIView", "x", "_x", "`x`", " ", "\t", "\n", "(", ")", "{",
        "}", "[", "]", "<", ">", ",", ";", ".", "?", "!", ":", "->", "=", "+", "-", "/", "1", "0x1F",
        "1_000", "1.5e3", '"', '"\\(x)"', '"""\n', '#"', '"#', "\\", "//", "// c\n", "/*", "*/", "@main",
        "#if", "é",
    ],
    "pot": [
        "msgid ", "msgstr ", "msgctxt ", "msgid_plural ", "msgstr[0] ", '""', '"text"', '"%s"', '"\\n"',
        '"', "#", "# c\n", "#, fuzzy\n", "#: src/x.c:1\n", "#. note\n", "#~ ", "#| ", " ", "\t", "\n", "x",
        "[", "]", "1", "é",
    ],
    "restructuredtext": [
        "Title\n", "=====\n", "-----\n", "\n", " ", "   ", "\t", "*em*", "**strong**", "``lit``", "`x`",
        ":ref:`t`", "link_", "[#]_", "- ", "1. ", "#. ", ":Field: v\n", ".. note:: x\n",
        ".. code-block:: python\n\n   x = 1\n", ".. code:: nolang\n\n  y\n", "::\n\n    raw\n", ".. _t: u\n",
        ".. |s| replace:: x\n", "|s|", "+---+\n", "| a |\n", "x", "é",
    ],
    "markdown": [
        "# ", "## ", "\n", " ", "  ", "\t", "*", "**", "_", "`", "``", "~~", "x", "text", "[a](b)", "![i](p)",
        "<https://x>", "- ", "* ", "1. ", "- [ ] ", "> ", "```python\nx = 1\n```\n", "```\nplain\n```\n",
        "```nolang\ny\n```\n", "    code\n", "---\n", "| a |", "<b>", "\\", "é",
    ],
    "json": [
        "{", "}", "[", "]", ",", ":", " ", "\n", "\t", '"', '"k"', '"v"', '"\\""', '"\\u00e9"', '"\\u12"', "\\",
        "true", "false", "null", "nul", "1", "-1", "1.5", "1e3", "+", ".", "//", "// c\n", "/*", "*/", "/",
        "'", "x", "é",
    ],
    "docker": [
        "FROM ", "RUN ", "CMD ", "ENTRYPOINT ", "ENV ", "ARG ", "COPY ", "ADD ", "LABEL ", "USER ", "SHELL ",
        "VOLUME ", "ONBUILD ", "HEALTHCHECK ", "AS ", "debian:12", "echo $X", "${X}", "&&", "\\\n", '["a", "b"]',
        "[", "]", '"', "'", "=", " ", "\n", "\t", "#", "# c\n", "x", "--flag", "é",
    ],
    "console": [
        "$ ", "# ", "% ", "> ", "(venv) ", "user@host:~$ ", "ls", " -la", "echo $X", "\\\n", "\n", " ", "output",
        "x", "|", "'", '"', "é",
    ],
    "pycon": [
        ">>> ", "... ", ">>>", "...", "\n", "x = 1", "print(x)", "def f():", "    return 1", "1", "'s'",
        "Traceback (most recent call last):\n", '  File "x.py", line 1, in <module>\n', "ValueError: x\n",
        "KeyboardInterrupt\n", "output", " ", "é",
    ],
    "make": [
        "all:", "x.o: x.c", "\t", "$(CC)", "${X}", "$@", "$<", "%.o", "X = 1", "X := y", "X ?= z", "+=",
        "ifeq (a,b)", "else", "endif", "define X", "endef", "include x.mk", ".PHONY:", ".if", "# c", "\\",
        "\n", " ", "@echo x", ";", "é",
    ],
    "yaml": [
        "key: ", "- ", "  ", "    ", "\n", "\t", "x", "value", '"s"', "'s'", '"', "'", "|\n", ">\n", "|2-\n",
        "&a ", "*a", "!!str ", "!e!t ", "? ", ": ", "---\n", "...\n", "%YAML 1.2\n", "{", "}", "[", "]", ",",
        "# c\n", "#", "~", "null", "true", "1", "1.5", "0x1F", "2026-12-09", "<<: ", "é",
    ],
    "ruby": [
        "def", "end", "class", "module", "if", "else", "unless", "do", "yield", "return", "self", "nil", "true",
        "puts", "require", "x", "@x", "@@x", "$x", ":sym", "x:", "Const", " ", "\t", "\n", "(", ")", "{", "}",
        "[", "]", "|x|", ",", ".", "::", "=", "==", "<=>", "=~", "+", "-", "*", "/", "%", "1", "0x1F", "1.5",
        "'", '"', '"#{x}"', "#{", "`", "/re/", "%w[a]", "%r{a}", "%Q(x)", "%q<x>", "<<A\n", "<<~B\n", "A\n",
        "  B\n", "<<-'C'\n", "C\n", "\\", "#", "# c\n", "=begin\n", "=end\n", "?a", "->", "é",
    ],
    "django": [
        "{%", "%}", "{%-", "-%}", "{{", "}}", "{#", "#}", "for", "in", "endfor", "if", "elif", "else", "endif",
        "block", "set", "raw", "endraw", "x", "x.y", "|upper", "|default:'a'", "(", ")", "[", "]", ",", ":",
        "~", "==", "and", "not", "'s'", '"s"', "1", "1.5", "true", "none", " ", "\n", "<p>", "text", "é",
    ],
    "handlebars": [
        "{{", "}}", "{{{", "}}}", "{{#if", "{{/if}}", "{{#each", "{{else}}", "{{>", "{{!", "{{!--", "--}}",
        "~", "x", "x.y", "this", "@index", "as |a b|", "=", '"s"', "'s'", "1", "true", " ", "\n", "<p>", "text",
        "\\{{", "é",
    ],
    "css": [
        "a", "div", ".class", "#id", ":hover", "::before", "[href]", "[a='b' i]", "*", ">", "+", "~", ",",
        " ", "\n", "\t", "{", "}", "(", ")", ":", ";", "color", "margin", "-webkit-x", "--var", "var(--x)",
        "red", "#fff", "#12345678", "1", "1.5", ".5", "10px", "2em", "50%", "-1", "1e3", "!important",
        "url(x.png)", 'url("x")', "calc(1px + 2%)", "rgba(0,0,0,.5)", '"', "'", '"s\\"q"', "\\", "/*",
        "*/", "/* c */", "@media", "@import", "@font-face", "@keyframes", "screen", "and", "é", "/",
    ],
    "groovy": [
        "def", "class", "interface", "trait", "import", "package", "static", "return", "if", "else", "for",
        "in", "as", "new", "assert", "switch", "case", "default", "@Ann", " ", "\t", "\n", "x", "_", "$x",
        "(", ")", "{", "}", "[", "]", ",", ";", ".", "?.", "*.", ".&", "?:", "<=>", "->", "..", "..<", ":",
        "=", "==~", "=~", "+", "-", "*", "/", "/re/", "$/x/$", "1", "1L", "1G", "0x1F", "0b1", "1.5e3",
        "'", '"', "'''", '"""', '"${x}"', '"$x"', "\\", "//", "// c\n", "/*", "*/", "#!", "null", "true",
        "é",
    ],
    "html": [
        "<", ">", "</", "/>", "<p", "</p>", "<div class=\"x\">", "<br/>", "<!DOCTYPE html>", "<!--", "-->",
        "<script>", "</script>", "<style>", "</style>", "<script type=\"x\">", " ", "\n", "\t", "attr", "=",
        '"v"', "'v'", "v", "text", "&amp;", "&#233;", "&", ";", "var x = 1;", "a { color: red }", "{", "}",
        "<![CDATA[", "]]>", "<?", "?>", "é", ":", "-",
    ],
    "jsx": [
        "<", ">", "</", "/>", "<div", "</div>", "<Foo.Bar", "<>", "</>", " ", "\n", "className", "=",
        '"x"', "'x'", "{", "}", "{x}", "{...p}", "text", "&amp;", "=>", "return", "const", "x", "(",
        ")", ".", ",", ";", "1", "`", "${", "//", "/*", "*/", "a < b", "é", "@", "#",
    ],
    "kotlin": [
        "fun", "val", "var", "class", "data", "object", "interface", "sealed", "enum", "when", "is", "in",
        "!in", "as", "as?", "?:", "?.", "!!", "::", "->", "..", "suspend", "inline", "reified", "override",
        "return", "if", "else", "for", "@Ann", "@file:", "label@", "@label", " ", "\t", "\n", "x", "_", "`x y`",
        "(", ")", "{", "}", "[", "]", "<", ">", ",", ";", ".", ":", "=", "+", "-", "*", "/", "1", "1L",
        "0x1F", "0b1", "1_000", "1.5e3", "1f", "'a'", "'\\n'", "'\\u00e9'", "'", '"', '"$x"', '"${x}"',
        '"""', "$", "\\", "//", "// c\n", "/*", "*/", "/**", "null", "true", "this", "é", "#",
    ],
    "sql": [
        "SELECT", "select", "FROM", "WHERE", "AND", "OR", "NOT", "NULL", "INSERT", "INTO", "VALUES",
        "CREATE", "TABLE", "JOIN", "ON", "AS", "GROUP BY", "ORDER", "COUNT(*)", "max(", " ", "\t", "\n",
        "x", "_x", "t.x", "(", ")", ",", ";", ".", "*", "=", "<>", "!=", ">=", "||", "+", "-", "/", "%",
        "1", "1.5", ".5", "1e3", "'", "'s'", "'it''s'", '"', '"id"', "`", "`id`", "E'", "--", "-- c\n",
        "/*", "*/", "@v", ":v", "$1", "?", "é", "#",
    ],
    "latex": [
        "\\begin{equation}", "\\end{equation}", "\\begin{align*}", "\\end{align*}", "\\begin{itemize}",
        "\\[", "\\]", "\\(", "\\)", "$", "$$", "\\alpha", "\\", "\\\\", "\\@", "\\:", "\\x_y", "[opt]",
        "[", "]", "*", "{", "}", "&", "_", "^", "%", "% comment\n", "\n", " ", "x", "12", "+", "-", "=",
        "!", "(", ")", "/", "é", "text",
    ],
}


def lines(items):
    """A JSON list with one item per line."""
    return "[\n" + ",\n".join(json.dumps(item, ensure_ascii=False) for item in items) + "\n]\n"


def tokens(code, language):
    merged = []
    for ttype, value in pygments.lex(code, get_lexer_by_name(language)):
        if merged and merged[-1][0] is ttype:
            merged[-1][1] += value
        else:
            merged.append([ttype, value])
    if merged:
        merged[-1][1] = merged[-1][1].removesuffix("\n")
        if not merged[-1][1]:
            merged.pop()
    out = []
    for ttype, value in merged:
        classes = [c for c in str(ttype).lower().split(".") if c not in ("token", "text", "")]
        out.append([" ".join(classes), value])
    return out


def filename_for(pattern):
    """A file name that the pattern matches."""
    out, i = [], 0
    while i < len(pattern):
        c = pattern[i]
        if c == "*":
            out.append("x")
        elif c == "?":
            out.append("y")
        elif c == "[" and "]" in pattern[i + 2:]:
            end = pattern.index("]", i + 2)
            out.append(pattern[i + 1])
            i = end
        else:
            out.append(c)
        i += 1
    return "".join(out)


def lookups():
    """The first alias of the lexer Pygments picks for file names (one per
    pattern of its lexers, and others) and for its MIME types ("" if
    none, or if the lexer has no alias)."""
    names = {filename_for(p) for _, _, _, filenames, _ in LEXERS.values() for p in filenames}
    names |= {"README", "x", "", ".hidden", "dir/sub/main.py", "dir\\win.rs", "x.PY", "Makefile.am", "x.tar.gz"}
    out = {"filenames": [], "mimetypes": []}
    for name in sorted(names):
        cls = find_lexer_class_for_filename(name)
        out["filenames"].append([name, cls.aliases[0] if cls and cls.aliases else ""])
    for mime in sorted({m for _, _, _, _, mimetypes in LEXERS.values() for m in mimetypes} | {"text/nothing"}):
        try:
            lexer = get_lexer_for_mimetype(mime)
            alias = lexer.aliases[0] if lexer.aliases else ""
        except pygments.util.ClassNotFound:
            alias = ""
        out["mimetypes"].append([mime, alias])
    return out


def main() -> None:
    if pygments.__version__ != PYGMENTS_VERSION:
        sys.exit(f"needs Pygments {PYGMENTS_VERSION}, not {pygments.__version__}")
    found = lookups()
    LOOKUPS.write_text(
        '{\n"filenames": ' + lines(found["filenames"]) + ',\n"mimetypes": ' + lines(found["mimetypes"]) + "}\n",
        encoding="utf-8",
    )
    for directory in sorted(p for p in CORPUS.iterdir() if p.is_dir()):
        language = directory.name
        for source in sorted(directory.iterdir()):
            if source.suffix == ".tokens" or source.name == "random.json":
                continue
            code = source.read_text(encoding="utf-8")
            out = source.with_name(source.name + ".tokens")
            out.write_text(lines(tokens(code, language)), encoding="utf-8")
        fragments = FRAGMENTS.get(language)
        if fragments:
            rng = random.Random(language)
            cases = []
            for _ in range(SNIPPETS):
                code = "".join(rng.choice(fragments) for _ in range(rng.randint(1, 30)))
                cases.append({"code": code, "tokens": tokens(code, language)})
            (directory / "random.json").write_text(lines(cases), encoding="utf-8")


if __name__ == "__main__":
    main()
