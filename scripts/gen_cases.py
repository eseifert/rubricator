#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Regenerate the expected tokens of tests/corpus with Pygments.

Usage: python3 -I scripts/gen_cases.py [--analysers | --options | --styles]

Each directory of tests/corpus is named after a language (a name Pygments
knows it by). For each source file NAME in it, NAME.tokens gets Pygments'
tokens for it as ``get_tokens`` gives them (not joined, with the line end
Pygments adds at the end): a JSON list of ``[type, text]``, where the type is
Pygments' name for it without ``Token.`` (``Literal.String.Double``); the
test also joins them as docutils' ``utils.code_analyzer`` does, and compares
both with rubricator's tokens. ``random.json`` gets snippets made of
each language's FRAGMENTS (with a fixed seed), with their tokens, which try
the lexers' corner cases. A lexer without FRAGMENTS gets fragments made from
its grammar (grammars/NAME.toml): strings that its patterns match (made by
walking Python's own parse of each pattern), the literal strings in them, and
common punctuation and space; and a directory of its own for them. A lexer
with patterns that repeat something up to a large number of times also gets
strings with that many repeats and with one more (``bound_texts``).
rubricator's lexers must give exactly these tokens. tests/lookups.json gets the
lexers Pygments picks for file names and MIME types. tests/analysers.json gets
the scores of Pygments' analysers (``analyse_text``) for texts of the corpus
and texts made for them, and the lexers Pygments picks for file names with
such texts (``get_lexer_for_filename(name, code)``,
``guess_lexer_for_filename``), and the lexers it guesses for the texts
alone (``guess_lexer``); with ``--analysers``, only that is written.
tests/options.json gets the tokens of a snippet of each lexer with the
options all lexers take (``stripnl``, ``stripall``, ``ensurenl``,
``tabsize``) set otherwise, and of snippets and sample files of lexers with
their own options set otherwise; with ``--options``, only that is written.
tests/html.json gets code as Pygments' HTML formatter writes it, with
various options, tests/formatters.json as its other formatters that
rubricator has write it, and tests/cli.json what pygmentize writes for
some command lines; it and tests/styles.json, which gets each of Pygments' styles as it resolves them (the
style of each token type it has, ``style_for_token``, where it sets
anything) and the style sheets
``HtmlFormatter.get_style_defs`` writes for them, with some selectors and
options; with ``--styles``, only that is written.
"""

import ast
import importlib
import inspect
import json
import os
import subprocess
import pathlib
import random
import re
import signal
import sys
import textwrap
import tomllib
from re import _constants as sre
from re import _parser

import pygments
from pygments.formatters import HtmlFormatter, get_formatter_by_name
from pygments.lexers.csound import CsoundOrchestraLexer
from pygments.lexers.haxe import HaxeLexer
from pygments.lexers.webmisc import XQueryLexer
from pygments.styles import STYLE_MAP, get_style_by_name
from pygments.util import docstring_headline
from pygments.lexers import (
    LEXERS,
    _fn_matches,
    find_lexer_class_for_filename,
    get_lexer_by_name,
    get_lexer_for_mimetype,
    guess_lexer,
    guess_lexer_for_filename,
)

PYGMENTS_VERSION = "2.21.1"
CORPUS = pathlib.Path("tests/corpus")
LOOKUPS = pathlib.Path("tests/lookups.json")
ANALYSERS = pathlib.Path("tests/analysers.json")
OPTIONS = pathlib.Path("tests/options.json")
STYLES = pathlib.Path("tests/styles.json")
HTML = pathlib.Path("tests/html.json")
FORMATTERS = pathlib.Path("tests/formatters.json")
CLI = pathlib.Path("tests/cli.json")
# Command lines of pygmentize (args, standard input), run from the root of
# the repository; the tool must write what it writes.
PY = "tests/corpus/python/sample.py"
C = "tests/corpus/c/sample.c"
CLI_CASES = [
    (["-l", "python", "-f", "html", PY], ""),
    (["-f", "html", "-O", "linenos=inline,style=monokai,noclasses", C], ""),
    (["-f", "terminal256", "-O", "style=monokai", PY], ""),
    (["tests/corpus/html/sample.html"], ""),
    (["-f", "raw", C], ""),
    (["-f", "text", C], ""),
    (["-f", "16m", "-P", "style=sas", C], ""),
    (["-P", "title=a, b", "-O", "full", "-f", "html", PY], ""),
    (["-S", "monokai", "-f", "html", "-a", ".highlight"], ""),
    (["-S", "default", "-f", "html"], ""),
    (["-S", "monokai", "-f", "terminal256"], ""),
    (["-N", "foo.rs"], ""),
    (["-N", "x.unknownext"], ""),
    (["-N", "Makefile"], ""),
    (["-C"], "#!/usr/bin/env python\nprint(1)\n"),
    (["-C"], "hello\n"),
    (["-l", "python", "-f", "terminal"], "def f(x):\n    return 'x' # c\n"),
    (["-l", "python", "-f", "terminal", "-O", "bg=dark,linenos"], "def f(x):\n    return 1\n"),
    (["-f", "raw"], "#!/usr/bin/env python\nprint(1)\n"),
    (["-s", "-l", "python", "-f", "raw"], "x = 1\nif x:\n  pass\n"),
    (["-O", "stripall=1,tabsize=4", "-l", "python", "-f", "raw"], "\n\tx\t= 1\n\n"),
    (["-l", "php", "-O", "startinline", "-f", "raw"], "echo 1;"),
    (["-g", "-f", "raw", "tests/corpus/python/sample.py.tokens"], ""),
    (["-l", "nosuchlexer", "-f", "raw"], "x"),
    (["-l", "python", "-f", "nosuchformatter"], "x"),
    (["-f", "raw", "tests/corpus/python/nosuchfile.py"], ""),
    (["-f", "raw", "tests/corpus/python/random.json"], ""),
    (["-f", "latex", C], ""),
    (["-S", "default", "-f", "latex"], ""),
    (["-S", "monokai", "-f", "tex", "-O", "commandprefix=C"], ""),
    (["-l", "python", "-f", "latex", "-O", "escapeinside=||"],
     "x = |\\alpha| + 'a|b|c' # |c| more\ny = |open\nz = 1 | 2\n"),
    (["-l", "python", "-f", "latex", "-O", "escapeinside=||,texcomments"], "x = |y| # $a$ |b|\n"),
    (["-s", "-l", "python", "-f", "latex", "-O", "escapeinside=[]"], "a = [x]\nb = [1]\n"),
    (["-l", "c", "-f", "latex", "-O", "escapeinside=@@,linenos,full"], "int @\\x@ = 1; /* @c@ */\n"),
    (["-f", "svg", C], ""),
    (["-f", "rtf", "-O", "linenos,style=monokai", PY], ""),
]
# The other formatters, with their options (as pygmentize -O gives them).
FORMATTER_OPTIONS = [
    ("terminal", {}),
    ("terminal", {"bg": "dark"}),
    ("terminal", {"linenos": "1"}),
    ("console", {"bg": "dark", "linenos": "True"}),
    ("terminal256", {}),
    ("terminal256", {"style": "monokai"}),
    ("terminal256", {"linenos": "1"}),
    ("256", {"nobold": "1", "noitalic": "1", "nounderline": "1"}),
    ("terminal256", {"style": "lilypond"}),
    ("terminal256", {"style": "sas", "linenos": "1"}),
    ("terminal16m", {}),
    ("terminal16m", {"style": "monokai"}),
    ("16m", {"style": "bw", "linenos": "1"}),
    ("raw", {}),
    ("tokens", {"error_color": "yellow"}),
    ("raw", {"error_color": "brightred"}),
    ("text", {}),
    ("null", {}),
    ("latex", {}),
    ("tex", {"linenos": "1", "linenostart": "5", "linenostep": "2"}),
    ("latex", {"texcomments": "1"}),
    ("latex", {"mathescape": "1"}),
    ("latex", {"escapeinside": "||"}),
    ("latex", {"nowrap": "1", "commandprefix": "C"}),
    ("latex", {"commandprefix": "P_Y"}),
    ("latex", {"envname": "BVerbatim", "verboptions": "frame=single"}),
    ("latex", {"full": "1", "title": "T", "style": "monokai", "preamble": "\\usepackage{x}"}),
    ("latex", {"full": "1", "docclass": "report", "encoding": "latin-1"}),
    ("svg", {}),
    ("svg", {"nowrap": "1"}),
    ("svg", {"linenos": "1", "linenostart": "3", "linenostep": "2", "style": "monokai"}),
    ("svg", {"fontsize": "10px", "xoffset": "4", "spacehack": "0", "fontfamily": "Fira Code"}),
    ("svg", {"fontsize": "large", "encoding": "utf-8", "linenos": "1", "linenowidth": "7"}),
    ("rtf", {}),
    ("rtf", {"linenos": "1", "fontsize": "20", "lineno_fontsize": "16", "style": "monokai"}),
    ("rtf", {"hl_lines": "1 3 x", "fontface": "Courier {New}"}),
    ("rtf", {"linenos": "1", "linenostart": "9", "linenostep": "3", "hl_lines": "10", "hl_linenostart": "1",
             "hl_color": "#ff0000", "lineno_color": "00ff00", "lineno_padding": "4"}),
]
# Texts with line ends of all kinds, control characters and errors.
FORMATTER_TEXTS = [
    ("python", "x = 'é\\t' $ ?\n\x0cy = 1\ry\u2028z\x1b[31m\n\n"),
    ("text", "a\r\nb\x0bc\x1cd\x85e"),
    ("text", ""),
    ("c", "/* a\n   b */ int x; // 😀\n#include <x.h>"),
    ("python", "x = '$|a|' # see $x_1$ and |\\emph{y}| or |open\n## {a} ~b^c\n"),
    ("python", "\tif a <\tb:\n\t\tpass  # 'q' \"d\" & \\\n"),
]
# Code for the HTML formatter: the first lines of sample files, and text
# with what it escapes, blank lines and lines without a line end.
HTML_SAMPLES = [("python", 12), ("c", 12), ("html", 12)]
HTML_TEXTS = [
    ("python", 'if a < b and c > d & e:\n\n    s = "<\'&\'>"  # <!-- -->\n\tpass\n'),
    ("html", '<a href="x?a=1&amp;b=2">&lt;é</a>\n<script>alert("</pre>")</script>'),
    ("text", "a\n\n\nb"),
    ("text", ""),
    ("c", "/* multi\n   line\n   comment */ int x;\n"),
]
# Options of the HTML formatter, as pygmentize -O gives them (text).
HTML_OPTIONS = [
    {},
    {"nowrap": "1"},
    {"noclasses": "1"},
    {"noclasses": "1", "style": "monokai", "nobackground": "1"},
    {"linenos": "table"},
    {"linenos": "inline"},
    {"linenos": "table", "anchorlinenos": "1", "lineanchors": "L"},
    {"linenos": "inline", "anchorlinenos": "1", "linespans": "S"},
    {"linenos": "table", "linenostart": "8", "linenostep": "2", "linenospecial": "3"},
    {"linenos": "inline", "linenostart": "99", "linenospecial": "2", "noclasses": "1"},
    {"hl_lines": "1 3 x 40", "linenos": "inline"},
    {"hl_lines": "2", "noclasses": "1"},
    {"hl_lines": "1", "nowrap": "1"},
    {"lineanchors": "a\"<", "linespans": "s"},
    {"wrapcode": "1", "filename": "a<b>.py"},
    {"filename": "x.py", "linenos": "table"},
    {"cssclass": "code", "cssstyles": "margin: 0", "prestyles": "padding: 1px"},
    {"classprefix": "p-"},
    {"debug_token_types": "1"},
    {"lineseparator": "<br>"},
    {"full": "1", "title": "T"},
    {"full": "1", "style": "monokai", "encoding": "utf-8"},
    # A file that exists, which Pygments then does not write.
    {"full": "1", "cssfile": "/dev/null", "noclobber_cssfile": "1"},
]
# The selectors of style sheets (get_style_defs' arg) of every style, and
# options of the formatter with more selectors on some styles.
CSS_SELECTORS = [".highlight"]
CSS_MORE_SELECTORS = [None, "", ".highlight", [".a", "div .b"]]
CSS_OPTIONS = [{"cssclass": "code"}, {"classprefix": "x-"}, {"nobackground": True},
               {"cssclass": "code", "classprefix": "p"}]
CSS_STYLES = ["default", "monokai"]
# The options all lexers take, each set otherwise than by default, and some
# together.
OPTION_SETS = [
    {"stripnl": False},
    {"stripall": True},
    {"ensurenl": False},
    {"tabsize": 4},
    {"stripnl": False, "ensurenl": False, "tabsize": 8},
]
# The lexers' own options rubricator takes, each set otherwise than by
# default on lexers that take them (also through a lexer that delegates to
# one), with the corpus' sample files and snippets of the lexer.
OWN_OPTION_SETS = [
    ("php", {"startinline": True}),
    ("html+php", {"startinline": True}),
    ("lasso", {"requiredelimiters": True}),
    ("typst", {"start": "code"}),
    ("typst", {"start": "Math"}),
    ("php", {"funcnamehighlighting": False}),
    ("html+php", {"funcnamehighlighting": False}),
    ("c", {"stdlibhighlighting": False}),
    ("c", {"c99highlighting": False, "platformhighlighting": False}),
    ("cpp", {"c11highlighting": False, "stdlibhighlighting": False}),
    ("cuda", {"stdlibhighlighting": False}),
    ("objective-c", {"c99highlighting": False}),
    ("sp", {"sourcemod": False}),
    ("lasso", {"builtinshighlighting": False}),
    ("html+lasso", {"builtinshighlighting": False}),
    ("restructuredtext", {"handlecodeblocks": False}),
    ("markdown", {"handlecodeblocks": False}),
    ("tid", {"handlecodeblocks": False}),
    ("arturo", {"handle_annotateds": False}),
    ("email", {"highlight-X-header": True}),
    ("pycon", {"python3": False}),
    ("literate-haskell", {"litstyle": "bird"}),
    ("literate-haskell", {"litstyle": "latex"}),
    ("literate-cryptol", {"litstyle": "bird"}),
    ("literate-idris", {"litstyle": "any"}),
    ("mime", {"Content_Type": "multipart/mixed", "Multipart-Boundary": "XX"}),
    ("mime", {"Content_Type": "text/x-python"}),
    ("mime", {"Content_Transfer_Encoding": "base64"}),
    ("mime", {"MIME-max-level": 0}),
    ("mime", {"MIME-max-level": 1}),
    ("mime", {"MIME-max-level": 2}),
    ("email", {"MIME-max-level": 1}),
    ("notmuch", {"body_lexer": "Python"}),
    ("notmuch", {"body_lexer": "nolexer"}),
    ("csharp", {"unicodelevel": "none"}),
    ("csharp", {"unicodelevel": "full"}),
    ("nemerle", {"unicodelevel": "none"}),
    ("nemerle", {"unicodelevel": "full"}),
    ("aspx-cs", {"unicodelevel": "none"}),
    ("php", {"disabledmodules": "Array Math"}),
    ("html+php", {"disabledmodules": "Array"}),
    ("php", {"disabledmodules": "Strings", "funcnamehighlighting": False}),
    ("lua", {"func_name_highlighting": False}),
    ("lua", {"disabled_modules": "string table"}),
    ("luau", {"include_luau_builtins": False}),
    ("luau", {"include_roblox_builtins": True}),
    ("luau", {"additional_builtins": "foo bar.baz math", "disabled_builtins": "string table.x"}),
    ("delphi", {"turbopascal": False}),
    ("delphi", {"delphi": False, "freepascal": False}),
    ("delphi", {"units": "System Math"}),
    ("delphi", {"units": ""}),
    ("delphi", {"portugol": True}),
    ("modula2", {"dialect": "m2pim"}),
    ("modula2", {"dialect": "nonsense m2r10 m2iso"}),
    ("modula2", {"dialect": "m2iso+xds"}),
    ("modula2", {"treat_stdlib_adts_as_builtins": False}),
    ("modula2", {"dialect": "m2r10", "treat_stdlib_adts_as_builtins": False}),
]
# Snippets of each lexer for its own options.
OWN_OPTION_SNIPPETS = 40
# Texts with what the lexers' own options change, besides the corpus'.
MIME_NESTED = (
    'Content-Type: multipart/mixed; boundary="A"\n\n--A\n'
    'Content-Type: multipart/alternative; boundary="B"\n\n--B\n'
    "Content-Type: text/x-python\n\nx = 1\n--B--\n--A--\n"
)
C_TYPES = "FILE *f; size_t n; int8_t a; uint64_t b; atomic_bool c; dev_t d; cpu_set_t e;\n"
OWN_OPTION_TEXTS = {
    "c": [C_TYPES],
    "cpp": [C_TYPES],
    "cuda": [C_TYPES],
    "objective-c": [C_TYPES],
    "php": ["<?php echo strlen($s) . array_map('f', $a) . abs(-1) . bcadd('1', '2'); ?>\n"],
    "html+php": ["<p><?php echo strlen($s) . array_keys($a); ?></p>\n"],
    "delphi": [
        "program p;\nuses SysUtils, Math;\nbegin\n  try\n    x := IntToStr(Abs(1)) + Max(1, 2);\n"
        "  except\n    on E: Exception do raise;\n  end;\n  if x is TObject then exit(true);\n  Dispose(p);\nend.\n",
        "algoritmo \"a\"\nvar x: inteiro\ninicio\n  escreva(\"oi\")\nfimalgoritmo\n",
    ],
    "modula2": [
        "MODULE M;\nIMPORT Terminal;\nVAR x : BCD; y : LONGBCD; c : CHAR;\nBEGIN\n  x := 0x1F + 0FFH + 1.5E3 + 017B; // c\n"
        "  (*$ pragma *) <* pragma *>\n  WriteString(\"x\")\nEND M.\n",
        "(*!m2iso*)\nMODULE M; VAR x : BCD; BEGIN x := 0FFH END M.\n",
    ],
    "lua": ["print(string.byte(s), table.insert(t, 1), math.abs(x), io.write('x'))\n"],
    "luau": ["local v = Vector3.new(1, 2, 3)\nprint(math.abs(x), string.len(s), foo, bar.baz.qux)\nlocal c = CFrame.new()\n"],
    "sp": ["Handle h; Action a = Plugin_Continue; PrintToServer(\"x\");\n"],
    "lasso": ["[local(x = string_findregexp('a', -find='b')) #x->size]\n"],
    "html+lasso": ["<p>[output(string_uppercase('a'))]</p>\n"],
    "restructuredtext": ["Code:\n\n.. code:: python\n\n   def f(x):\n       return x\n\nEnd.\n"],
    "markdown": ["Code:\n\n```python\ndef f(x):\n    return x\n```\n"],
    "tid": ["```python\ndef f(x): return x\n```\n\n<style>\np { color: red }\n</style>\n"],
    "arturo": ["x: {!python def f(x): return x}\nprint x\n"],
    "mime": [
        "\n--XX\nContent-Type: text/x-python\n\nx = 1\n--XX--\n",
        "\nx = 1\n",
        MIME_NESTED,
    ],
    "email": [
        "From: a@b.c\nX-Mailer: Mail <a@b.c> (Mon, 1 Jan 2024)\n  folded\nSubject: x\n\nBody\n",
        "From: a@b.c\n" + MIME_NESTED,
    ],
    "csharp": [
        "class Ünï { void 方法(int été) { var 名前 = été; } }\nusing Ns.Тест;\n",
        "  string 名前 方法()\n  {\n  }\n",
    ],
    "nemerle": ["def été = 1;\ndef 名前(x) { x }\nusing Ns.Тест;\n"],
    "aspx-cs": ["<%@ Page Language=\"C#\" %>\n<% var été = 1; var 名前 = été; %>\n"],
    "notmuch": [
        "\fmessage{ id:1 depth:0 match:1 excluded:0 filename:/x\n\fheader{\nA <a@b> (1 day ago) (inbox)\n"
        "Subject: x\n\fheader}\n\fbody{\n\fpart{ ID: 1, Content-type: text/plain\n"
        "def f(x): return 1\n\fpart}\n\fbody}\n\fmessage}\n",
    ],
    "pycon": [
        ">>> print 'a', 1L\na 1\n>>> raise E, 'x'\nTraceback (most recent call last):\n"
        "  File \"<stdin>\", line 1, in <module>\nE: x\n",
    ],
    "literate-haskell": ["\\section{A}\n> f x = x\n\\begin{code}\ng = 1\n\\end{code}\n"],
    "literate-cryptol": ["\\section{A}\n> f x = x\n\\begin{code}\ng = 1\n\\end{code}\n"],
    "literate-idris": ["> f : Nat\n\\begin{code}\ng = 1\n\\end{code}\n"],
}
SNIPPETS = 200
# Snippets per lexer whose fragments are made from its grammar.
GRAMMAR_SNIPPETS = 40
GRAMMARS = pathlib.Path("grammars")
# Fragments that every lexer gets with those of its grammar.
COMMON = [
    " ", "  ", "\t", "\n", "\n  ", "(", ")", "{", "}", "[", "]", "<", ">", ",", ";", ":", ".", "=",
    "+", "-", "*", "/", "%", "!", "?", "&", "|", "^", "~", "@", "$", "#", "\\", '"', "'", "`", "//",
    "/*", "*/", "--", "x", "abc", "_a1", "1", "42", "3.14", "0x1F", "é",
]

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
    "aspectj": [
        "aspect", "pointcut", "before", "after", "around", "declare", "parents:", "warning:", "error:",
        "soft:", "precedence:", "@type", "@method", "@field", "@constructor", "@Override", "execution",
        "call", "within", "proceed", "thisJoinPoint", "class", "public", "void", "x", "A", "_x", " ",
        "\n", "(", ")", "{", "}", ":", ";", ".", "*", "..", "+", "&&", "||", "!", "\"s\"", "1", "//c\n",
        "/*", "*/", "é",
    ],
    "vim": [
        "a", "ab", "abb", "abbreviate", "abbreviatex", "se", "set", "setl", "setlocal", "fu", "func",
        "function", "endf", "endfunction", "let", "if", "en", "endif", "au", "autocmd", "BufRead",
        "BufReadPost", "BufNewFile", "ts", "tabstop", "sw", "shiftwidth", "nocompatible", "hi",
        "highlight", "x", "foo", "zz", "NONE", "bold", " ", "\n", ":", "=", "\"", "\" c\n", "'s'",
        "g:", "s:", "&", "<CR>", "(", ")", "1", ".", ",", "é",
    ],
    "xslt": [
        "<xsl:template", "</xsl:template>", "<xsl:if", "</xsl:if>", "<xsl:foo", "</xsl:foo>", "<xsl:value-of",
        "<xsl:stylesheet", "</xsl:stylesheet>", "<xsl:apply-templates/>", "<a", "</a>", "<xsl:", "</xsl:>",
        " match=", "'/'", '"x"', ">", "/>", " ", "\n", "text", "<!-- c -->", "<?xml ", "?>", "&amp;",
        "é",
    ],
    "inform6": [
        "[ f a b; ", "objectloop(a in b)", "objectloop(a", "];", "objectloop", "(", ")", "a", "b", " in ",
        "in", " ", "\n", "&&", "||", "~~", "x", "obj", "has",
        "for", "if", "else", "while", ";", ",", "!c\n", "[", "]", "Object", "->", "with", "name", "'w'",
        '"s"', "1", "$FF", "#Ifdef", "Endif", "print", "return", "true", "é",
    ],
    "matlab": [
        "zeros", "zerosx", "ones", "plot", "H5.open", "H5.openx", "H5", "H5.", "x.zeros", "i", "j", "ij",
        "Combine", "CombinedDatastore", "CombinedDatastorex", "function", "end", "if", "else", "elseif",
        "for", "while", "break", "x", "_x", "é", " ", "\n", "(", ")", "[", "]", "{", "}", ";", ",", ".",
        "=", "==", "~=", "+", "-", "'", "''", '"s"', "1", "1.5", "1e3", "% c\n", "%{\n", "%}\n", "...",
        "!ls\n", "disp hello\n", "properties (", "@",
    ],
    "lilypond": [
        "\\relative", "\\new", "Staff", "Voice", "\\clef", "treble", "bass", "\\time", "\\key",
        "\\major", "\\minor", "\\markup", "\\bold", "\\override", "NoteHead", "color", "Staff.NoteHead",
        "\\set", "fontSize", "\\f", "\\p", "\\fermata", "\\foo", "c'4", "d,8", "es", "fis", "a-flat",
        "r2", "s", "~", "(", ")", "[", "]", "{", "}", "<<", ">>", "<", ">", "-", "_", "^", ".", "|", "=",
        "#", "#'", "$", "#(define x 1)", "(lambda (x) x)", "display", "car", "x", "title", "composer",
        "\\header", "\\paper", "indent", "1", "1.5", "3/4", "\\breve", "\\cm", '"s"', "% c\n",
        "%{ c %}", " ", "\n", "é",
    ],
    "evoque": [
        "$begin{x}", "$end{x}", "$begin{%x%}", "$end{%x%}", "$evoque{x}", "$evoque{%x, y%}",
        "$overlay{name=x}", "$if{x}", "$else", "$fi", "$for{x in y}", "$rof", "${x}", "${%x%}", "${x!y}",
        "${%x!y%}", "$prefer{x}", "$test{x}", "#[ c ]#", "$$", "$", "{", "}", "%", "%}", "!", "x", "y",
        " ", "\n", "<p>", "</p>", "text", "é",
    ],
    "perl6": [
        "q{", "}", "q[a]", "qq<x>", "Q«x»", "q:to/END/", "\nEND\n", "  END  \n", "q:to{E}", "E\n", "#`(",
        ")", "#`{{ c }}", "#`[[", "]]", "#= c\n", "#| c\n", "# c\n", "m/a/", "rx{a}", "ms:i<a>", "q|a|",
        "q/a/", "token t {", "rule r {", "regex x {", " a ", " { say 1 } ", "{", "{{", "}}", "<", ">", "(", "[",
        "]", "my", "$x", "@a", "%h", "&f", "sub", "say", "=", ";", ",", " ", "\n", "1", "'s'", '"s"', "é",
        "«", "»", "‘", "’", "(<", ">)",
    ],
    "modula2": [
        "(*!m2pim*)", "(*!m2iso*)", "(*!m2r10*)", "(*!objm2*)", "(*!m2iso+xds*)", "(*!m2pim+gm2*)",
        "(*!unknown*)", "(*!x*)", "MODULE", "BEGIN", "END", "PROCEDURE", "VAR", "CONST", "TYPE", "INTEGER",
        "CARDINAL", "BOOLEAN", "NIL", "TRUE", "ABS", "INC", "NEW", "WriteString", "InOut", "Storage",
        "ARGLIST", "Foo", "x", " ", "\n", ";", ":=", "#", "<>", "<=", ">=", "&", "~", "|", "*.", "::",
        "1", "0FFH", "077B", "1.5E3", "0x1F", "0b101", "0u41", "'c'", '"s"', "(*", "*)", "(* c *)",
        "! c\n", "<* p *>", "(*$S+*)", "@", "é",
    ],
    "shen": [
        "(", ")", "define", "datatype", "package", "defmacro", "defprolog", "declare", "set", "value",
        "f", "X", "Abc", "aB", "hd", "tl", "cons", "where", "skip", "_", "!", "<e>", " ", "\n", "{", "}",
        "-->", "->", "<-", ":", ";", "=", "==", "[", "]", "|", "1", "1.5", "\"s\"", "true", "\\* c *\\",
        "\\\\ c\n", "é", "Ǆ", "ǅx",
    ],
    "tads3": [
        "#if 0\n", "#if nil\n", "#if 1\n", "#ifdef X\n", "#else\n", "#elif X\n", "#endif\n",
        "# if 0 // c\n", "#if /* c */ 0\n", "#define X 1\n", "x", "y = 1;", "class", "object", "local",
        "if", "return", " ", "\n", "(", ")", "{", "}", ";", "'s'", '"s"', "<<x>>", "// c\n", "/* c */",
        "\\\n", "é",
    ],
    "lua": [
        "local", "function", "end", "if", "then", "else", "for", "in", "do", "while", "repeat", "until",
        "return", "nil", "true", "and", "not", "print", "string.format", "table.insert", "io.write",
        "a.b", "x", "_x", " ", "\t", "\n", "(", ")", "{", "}", "[", "]", ",", ";", ".", "..", "...", ":",
        "::", "=", "==", "~=", "+", "-", "/", "//", "#", "1", "0x1F", "1.5e3", "'", '"', '"\\""', "[[",
        "]]", "[==[", "]==]", "\\", "--", "-- c\n", "--[[", "é",
    ],
    "luau": [
        "local", "function", "end", "type", "export", "typeof(", "x", "x.y", "x.y.z", "math", "math.abs",
        "math.abs.x", "string.format", "table", "table.insert.y", "game", "workspace", "a.b(", "a.b.c(",
        "a.b.c'", "a.b.c{", "math.abs(", "vector.create", "buffer", "bit32.band", " ", "\n", "(", ")",
        "{", "}", ":", ".", ",", "=", "->", "?", "|", "1", "'s'", '"s"', "--[[c]]", "--[==[c]==]",
        "-- c\n", "<", ">", "é",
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
# ERB's tags and Ruby in them, alone and with the languages around them.
ERB = [
    "<%", "<%=", "<%-", "<%#", "%>", "-%>", "<%%", "%%>", "%", "% x = 1\n", "\n% if a\n", "%%", " @x ",
    " x.each do |y| ", " end ", " # c ", " 'é' ", "<%= x %>", "<%# c %>",
]
FRAGMENTS["erb"] = ERB + ["text", " ", "\n", "<p>", "a: 1", "é"]
FRAGMENTS["rhtml"] = ERB + FRAGMENTS["html"]
FRAGMENTS["xml+ruby"] = ERB + FRAGMENTS["xml"]
FRAGMENTS["css+ruby"] = ERB + FRAGMENTS["css"]
FRAGMENTS["javascript+ruby"] = ERB + FRAGMENTS["javascript"]
FRAGMENTS["jsonld"] = FRAGMENTS["json"] + ['"@id"', '"@context"', '"@type"', '"@ID"', '"@idx"', "@id", '"@'] * 2
# Lexers with callbacks: what each callback handles.
CALLBACKS = ["\n", " ", "x", "é", "(", ")", "{", "}", "1", '"s"']
FRAGMENTS["bibtex"] = CALLBACKS + ["@article{", "@book(", "key,", "title = {x}", "a = b # c", "@comment{c}", "@string{a = b}", "@preamble{x}"]
FRAGMENTS["haxe"] = CALLBACKS + ["#if", " js", " (a || b)", "#elseif", "#else", "#end", "#error", ' "m"', "class A {", "var x = 1;", "!"]
FRAGMENTS["urbiscript"] = CALLBACKS + ['"', "'", "\\B(3)(abc)", "\\B(2)(abc)", "\\B(9)(", "\\B(0)()", "var x = 1;", "ab"]
FRAGMENTS["maple"] = CALLBACKS + ["'", "''", "'''", "x + 1", "f := proc() end;", "#c\n", "(* c *)", "`n`", "sin"]

FRAGMENTS["rebol"] = CALLBACKS + ["print", "add", "REBOL", "to-string", "+", "<=", "x?", "x!", "'x", "#x", "%x", "a:", "help", "halt", "foo", "first+", "[", "]"]
FRAGMENTS["red"] = CALLBACKS + ["if", "make", "yes", "Red", "to-string", "<<<", "x!", "'x", "#x", "%x", ":x", "a:", "block?", "cdecl", "foo", "[", "]"]
FRAGMENTS["sml"] = CALLBACKS + ["val", "fun", "=>", "|", "Struct.x", "S.T.x", "end", "structure S = struct", "val.x", "op", ":", "'a", "(* c *)"]
FRAGMENTS["dasm16"] = CALLBACKS + ["SET A, 1", "set a, [x]", "label", ":start", "PC", "sp", "JSR f", "; c", "0x10", "\t"]
FRAGMENTS["fortranfixed"] = ["\n", "C comment\n", "      ", "     1", "      PROGRAM P\n", "      X = 1\n", "*", "!", "      PRINT *, 'S'\n", "A" * 66, "B" * 10, "é", "x"]
FRAGMENTS["arturo"] = CALLBACKS + ["{!python\nx = 1\n", "{!nolang\nx\n", "{!html <b>", "\n}", "}", "print 1", "x: 2", "'sym", "; c"]

FRAGMENTS["tid"] = CALLBACKS + ["```python\nx = 1\n```", "```nolang\nx\n```", "```", "<style>\na { color: red }\n</style>", "''b''", "//i//", "! H\n", "[[link]]", "\n"]
FRAGMENTS["wikitext"] = CALLBACKS + ['<syntaxhighlight lang="python">x = 1</syntaxhighlight>', "<source lang=c>int x;</source>", "<score>\\relative c' { c }</score>", '<score lang="ABC">X:1</score>', "<syntaxhighlight lang='nolang' x=1>y</syntaxhighlight>", "<math>x^2</math>", "== H ==\n", "[[a|b]]", "{{t}}", "''i''"]

CSOUND = ["opcode myop, a, k\n", "endop\n", "myop", "instr 1\n", "endin\n", "aSig oscili 0.5, 440\n", "gkVar", "ivar:i", "x:a", "out", "; c\n", "a", "S"]
FRAGMENTS["csound"] = CALLBACKS + CSOUND
FRAGMENTS["csound-document"] = CALLBACKS + CSOUND + ["<CsoundSynthesizer>\n", "<CsInstruments>\n", "</CsInstruments>\n", "<CsScore>\n", "i 1 0 1\n", "</CsScore>\n", "<html><b>x</b></html>\n"]

MIME = ["Content-Type: multipart/mixed; boundary=\"B\"\n", "Content-Type: text/x-python\n", "Content-Type: text/plain; charset=utf-8\n", "Content-Transfer-Encoding: base64\n", "Content-Transfer-Encoding: 7bit\n",
        "Subject: hi\n", "X-Mailer: m\n", "From: a@b.c\n", "\n", "\n", "--B\n", "--B--\n", "--C\n", "x = 1\n", "text\n", " folded\n", "\tfolded\n", "; name=v", "é"]
FRAGMENTS["mime"] = MIME
FRAGMENTS["email"] = MIME + ["Received: from x.example.com by 10.0.0.1\n", "Date: Mon, 1 Jan 2024 10:00:00 +0000\n"]

FRAGMENTS["snowball"] = CALLBACKS + ["stringescapes {}\n", "stringescapes []\n", "'abc'", "'a{'}b'", "'x{", "}y'", "'[q]'", "define x as ( 'a' )", "routines ( r )", "//c\n", "'"]
FRAGMENTS["http"] = ["GET / HTTP/1.1\n", "HTTP/1.1 200 OK\n", "Content-Type: application/json\n", "Content-Type: application/calendar+xml; charset=utf-8\n", "Content-Type: text/x-nolang\n", "Host: x\n",
                      " folded\n", "\n", "\n", '{"a": 1}', "<a>b</a>", "text", " ", "é"]

POSTGRES = ["\n", " ", "x", "é", "$$", "$f$", "$$ SELECT 1; $$", "$f$ BEGIN RETURN 1; END $f$", " LANGUAGE plpgsql", " LANGUAGE sql", " language 'python'", " LANGUAGE plpythonu",
            "DO ", "CREATE FUNCTION f() RETURNS int AS ", ";", "SELECT 1", "U&\"x\"", "'s'", "-- c\n", "$1"]
FRAGMENTS["postgresql"] = FRAGMENTS["plpgsql"] = POSTGRES

FRAGMENTS["psql"] = ["\n", "\n", " ", "db=> ", "db=# ", "db-> ", "db(> ", "=> ", "$ psql -d db\n", "select 1", ";", ";\n", "select 1;\n", "\\d t\n", "\\x \n",
                      "ERROR:  x\n", "FATAL:  y\n", "NOTICE:  z\n", "LINE 1: x\n", " ?column? \n", "----------\n", "(1 row)\n", "-- c\n", " -- c\n", "$$ x $$", "é"]

LITERATE = ["\n", "\n", "> ", ">", ">\t", "main = print 1\n", "x :: Int\n", "text\n", "\\begin{code}\n", "\\end{code}\n", "  \\begin{code}\n", "%c\n", "\\section{x}\n", "$x$", " ", "é"]
FRAGMENTS["literate-haskell"] = FRAGMENTS["literate-agda"] = FRAGMENTS["literate-cryptol"] = FRAGMENTS["literate-idris"] = LITERATE

FRAGMENTS["gst"] = ["\n", " ", "text", "<% x = 1 %>", "<%= y %>", "${z}", "<%@ params(a: String) %>", "<%-- c --%>", "<p>", "%", "$", "é"]
CF = ["\n", " ", "<cfset x = 1>", "<cfoutput>#x#</cfoutput>", "<!--- c --->", "<cfif a EQ 1>", "</cfif>", "<cfscript>y = 2;</cfscript>", "#", "text", "é"]
FRAGMENTS["cfm"] = CF + FRAGMENTS["html"]
FRAGMENTS["cfc"] = CF + ["component {", "function f() {", "}", "<cfcomponent>", "</cfcomponent>", "var z = 3;", "// c\n"]

FRAGMENTS["notmuch"] = ["\fmessage{ id:x@y depth:0 match:1 excluded:0 filename:/m/1\n", "\fheader{\n", "Subject: s\n", "A (2024) (inbox)\n", "\fheader}\n", "\fbody{\n",
                         "\fpart{ ID: 1, Content-type: text/plain\n", "def f():\n    return 1\n", "#!/usr/bin/env python\nprint(1)\n", "hello\n", "<p>x</p>\n", "\fpart}\n", "\fbody}\n", "\fmessage}\n", "é"]

FRAGMENTS["tnt"] = ["\n", "\n", " ", "\t", "0=0", "a=b", "S0=S0", "(a+b)=0", "(a.S0)=c''", "Aa:", "Eb:", "\u2200c:", "~", "!", "<a=0&b=0>", "<a=0\u2283b=0>",
                     "premise", "joining", "carry over line 3", "axiom 1", "add S", "De Morgan", " (1, 2)", "(lines 1 and 2)", "[", "]", "[ comment ]", "push", "pop",
                     "1 ", "12 ", "x", "(", ")", "\u00e9"]

FRAGMENTS["robotframework"] = ['\n', '\n', '*** Settings ***\n', 'Library    OperatingSystem\n', 'Test Template    T\n', 'Suite Setup    Do It\n', '*** Test Cases ***\n', '*** Tasks ***\n', 'My Test\n', '    Log    ${var}\n', '    ${x}=    Set Variable    1\n', '    [Setup]    Do\n', '    [Template]    T\n', '    [Tags]    a\n', '    :FOR    ${i}    IN    @{list}\n', '    ...    arg\n', '| A | b |\n', '| ${x} |\n', '# comment\n', 'Given I go\n', '\t', '  ', '    ', '@{list}[0]', '&{d}[k]', '${a${b}}', '\\${x}', '${', '}', '*** Variables ***\n', '${V}    1\n', '*** Keywords ***\n', '    [Arguments]    ${a}\n', '    [Return]    ${a}\n', '*** Unknown ***\n', 'x', 'Log', 'é']

FRAGMENTS["delphi"] = ['\n', ' ', 'procedure TForm.Foo;', 'function Bar(a: Integer): Integer;', 'constructor Create;', 'begin', 'end;', 'end.', 'property X: Integer read FX write FX;', 'label L1;', 'goto L1;', 'L1:', 'asm', ' mov eax, 1', ' @@a:', '{$IFDEF X}', '{ c }', '(* c *)', '// c\n', "'s''t'", "'", '#13', '#$0A', '$FF', '1.5e3', '12', '1..2', 'Result', 'Self.Foo', 'WriteLn(x);', 'virtual;', 'override;', 'stdcall;', 'var x: string;', '(', ')', '[', ']', ':=', 'x', 'é']
FRAGMENTS["portugol"] = ['\n', ' ', 'algoritmo "x"', 'funcao f(): inteiro', 'procedimento p()', 'inicio', 'fimfuncao', 'fimalgoritmo', 'escreva("a")', '"s"', '<-', '>=', '<>', 'inteiro', 'real', 'x', '1', '1.5', '// c\n', 'é']

FRAGMENTS["xquery"] = ['\n', ' ', 'xquery version "3.0";', 'declare namespace x = "u";', 'for $x in //a', 'let $y := 1', 'where $x > 1', 'order by $x', 'return', '<a b="1">', '</a>', '<a/>', '{', '}', '{$x}', 'element e {', 'attribute a {', 'text {', '<!-- c -->', '<?pi x?>', '<![CDATA[x]]>', '(: c :)', 'element(a)', 'document-node(', ')', '?', '*', '+', 'as xs:string*', 'instance of', 'validate {', 'validate lax {', 'ordered {', 'map {', '$x', '"s"', "'s'", '1', '1.5', 'x', 'é']

# Here-documents, with and without their end.
HEREDOC = ["\n", "\n", " ", "x", "é", "EOS\n", "  EOS\n", "EOS", "text\n"]
FRAGMENTS["cr"] = HEREDOC + ["<<-EOS\n", "<<-'EOS'\n", "<<-EOS, <<-X\n", "X\n", "puts 1", "def f", "end", '"s#{x}"', ":sym", "@x", "# c"]
FRAGMENTS["terraform"] = HEREDOC + ["<<EOS\n", "<<-EOS\n", 'resource "a" "b" {', "}", "x = 1", '"s"', "${var.x}", "# c", "[1, 2]"]

# Languages by indentation: lines that start blocks (comments, filters),
# and lines indented after them.
INDENT = ["\n", "\n", "\n  ", "\n    ", "\n\t", "  ", " ", "x", "text", "é"]
FRAGMENTS["sass"] = INDENT + ["//c", "/* c", "$x: 1", "a", "color: red", ".c", "@mixin m", "+m", "&:hover", "#{$x}"]
FRAGMENTS["haml"] = INDENT + ["%p", "%div.c#i", "-# c", "/ c", ":javascript", ":ruby", "= x", "- if x", "#{y}", "{a: 1}", "<b>"]
FRAGMENTS["scaml"] = INDENT + ["%p", "%div.c#i", "-# c", "/ c", ":javascript", "= x", "- val a = 1", "#{y}", "<b>"]
FRAGMENTS["pug"] = INDENT + ["p", "div.c#i", "//- c", "// c", ":markdown", "= x", "- var a = 1", "#{y}", "| t", "(a='b')"]
FRAGMENTS["slim"] = INDENT + ["p", "div.c#i", "/ c", "/! c", "| t", "' t", "= x", "- if x", "#{y}", "javascript:", "<b>"]

# Sessions: prompts, code, output and errors of each console.
SESSION = ["\n", "\n", " ", "x", "output", "é", "'", '"', "(", ")"]
FRAGMENTS["doscon"] = SESSION + ["C:\\> ", "C:\\Users> ", "More? ", "dir", " /w", "echo %X%", "^\n", "\\\n", "(venv) "]
FRAGMENTS["tcshcon"] = SESSION + ["$ ", "host> ", "? ", "ls", " -l", "echo $x", "\\\n", "(venv) "]
FRAGMENTS["pwsh-session"] = SESSION + ["PS> ", "PS C:\\> ", "[host]: PS> ", "> ", ">> ", "Get-Item", " -Path x", "$x = 1", "`\n", "\\\n", "(venv) "]
FRAGMENTS["rconsole"] = SESSION + ["> ", "+ ", ">", "+", "x <- 1", "print(x)", "[1] 1", "function(a) a"]
FRAGMENTS["rbcon"] = SESSION + ["irb(main):001:0> ", "irb(main):002:1* ", ">> ", "?> ", "=> 1", "puts 'a'", "def f", "end"]
FRAGMENTS["iex"] = SESSION + ["iex> ", "iex(1)> ", "...> ", "...(2)> ", "** (ArithmeticError) bad", "1 + 1", "IO.puts :a", "2"]
FRAGMENTS["erl"] = SESSION + ["1> ", "(node@host)2> ", "1>", "* 1: syntax error", "X = 1.", "lists:map(F, L).", "ok"]
FRAGMENTS["nodejsrepl"] = SESSION + ["> ", "... ", "..... ", "...", "let x = 1;", "x + 1", "undefined", "{ a: 1 }", "function f() {"]
FRAGMENTS["psysh"] = SESSION + [">>> ", "... ", "...", "=> 1", "$x = 1;", "echo strlen($s);", "function f() {", "}"]
FRAGMENTS["jlcon"] = SESSION + ["julia> ", "julia>", "help?> ", "shell> ", "      ", "ERROR: x", "x = 1", "sin(1)", "end"]
FRAGMENTS["matlabsession"] = SESSION + [">> ", ">>", "??? Error", "...", "   ", "x = 1;", "disp(x)", "% c", "ans ="]
FRAGMENTS["dylan-console"] = SESSION + ["? ", "?", " ", "format-out(\"x\");", "define method f () end;", "=> 1"]
FRAGMENTS["gap-console"] = SESSION + ["gap> ", "brk> ", "> ", "Error, x", "x := 1;", "Print(x);", "end;"]
FRAGMENTS["sqlite3"] = SESSION + ["sqlite> ", "   ...> ", "sqlite>", "SQL error: x", "select 1;", "from t", "1|a"]

# Smarty's tags, with PHP code in {php}.
SMARTY = [
    "{$x}", "{$a.b|upper}", "{if $x > 1}", "{/if}", "{foreach from=$a item=i}", "{/foreach}", "{* c *}",
    "{php}echo strlen($s); ?>{/php}", "{php}", "{/php}", "{literal}", "{/literal}", "{ldelim}", "{", "}",
    '"s"', "'s'", "x", " ", "\n", "é",
]
FRAGMENTS["smarty"] = SMARTY + ["<p>", "text"]
FRAGMENTS["html+smarty"] = SMARTY + FRAGMENTS["html"]
FRAGMENTS["xml+smarty"] = SMARTY + FRAGMENTS["xml"]
FRAGMENTS["css+smarty"] = SMARTY + FRAGMENTS["css"]
FRAGMENTS["javascript+smarty"] = SMARTY + FRAGMENTS["javascript"]
# Cheetah's directives and substitutions, with `$` in their Python code.
CHEETAH = [
    "#set $x = $y + 1\n", "#if $a", "#end if", "#for $i in $items#", "#slurp\n", "## c\n", "#* c *#", "$name",
    "$a.b.c", "${x}", "${!x}", "${$y}", "$", "#", "$x$y", "#silent $f($g)", "${'s' + $t}", "x", " ", "\n", "é",
]
FRAGMENTS["cheetah"] = CHEETAH + ["<p>", "text"]
FRAGMENTS["html+cheetah"] = CHEETAH + FRAGMENTS["html"]
FRAGMENTS["xml+cheetah"] = CHEETAH + FRAGMENTS["xml"]
FRAGMENTS["javascript+cheetah"] = CHEETAH + FRAGMENTS["javascript"]
FRAGMENTS["text"] = FRAGMENTS["output"] = ["x", " ", "\n", "\t", "\r\n", "é", "$ ls\n", "<b>", "\\"]


# The least upper bound of a repeat that counts as large (the generator's
# LARGE_BOUND).
LARGE_BOUND = 32
# Lexers whose rules need more steps than rubricator's budget allows on short
# texts that reach all large bounds at once (docs/compatibility.md): they get
# texts for each bound alone only.
OVER_BUDGET = {"adl"}


def sample(pattern, flags, rng, bound=None):
    """A string that the pattern matches, more or less: a walk of Python's
    parse of it, with random choices (lookarounds and backreferences are
    approximated). With ``bound = (n, more)``, the ``n``-th repeat with a
    large bound (all of them if ``n`` is None) repeats ``more`` times more
    than its bound."""
    try:
        tree = _parser.parse(pattern, flags)
    except re.error:
        return ""
    groups = {}
    large = []

    def member(c, items):
        negate, hit = False, False
        for op, av in items:
            if op is sre.NEGATE:
                negate = True
            elif op is sre.LITERAL:
                hit |= ord(c) == av
            elif op is sre.RANGE:
                hit |= av[0] <= ord(c) <= av[1]
            elif op is sre.CATEGORY:
                name = str(av)
                if "DIGIT" in name:
                    ok = c.isdecimal()
                elif "WORD" in name:
                    ok = c.isalnum() or c == "_"
                elif "SPACE" in name:
                    ok = c.isspace()
                else:
                    ok = False
                hit |= ok != ("NOT" in name)
        return hit != negate

    pool = [chr(c) for c in range(32, 127)] + ["\n", "\t", "é", "ß", "€", "λ"]

    def walk(items, depth):
        out = []
        for op, av in items:
            if depth > 8:
                break
            if op is sre.LITERAL:
                out.append(chr(av))
            elif op is sre.NOT_LITERAL:
                out.append(rng.choice([c for c in pool if ord(c) != av]))
            elif op is sre.ANY:
                out.append(rng.choice(pool[:-6]))
            elif op is sre.IN:
                choices = [c for c in pool if member(c, av)]
                if choices:
                    out.append(rng.choice(choices))
            elif op is sre.BRANCH:
                out.append(walk(rng.choice(av[1]), depth + 1))
            elif op is sre.SUBPATTERN:
                text = walk(av[3], depth + 1)
                if av[0]:
                    groups[av[0]] = text
                out.append(text)
            elif op in (sre.MAX_REPEAT, sre.MIN_REPEAT, sre.POSSESSIVE_REPEAT):
                low, high, inner = av
                times = rng.randint(low, max(low, min(high, low + 3)))
                if bound and LARGE_BOUND <= high < sre.MAXREPEAT:
                    if id(inner) not in large:
                        large.append(id(inner))
                    if bound[0] in (None, large.index(id(inner))):
                        times = high + bound[1]
                for _ in range(times):
                    out.append(walk(inner, depth + 1))
            elif op is sre.ATOMIC_GROUP:
                out.append(walk(av, depth + 1))
            elif op is sre.GROUPREF:
                out.append(groups.get(av, ""))
            elif op is sre.GROUPREF_EXISTS:
                out.append(walk(av[1] if av[0] in groups else (av[2] or []), depth + 1))
        return "".join(out)

    return walk(tree, 0)


def literals(pattern, flags):
    """The runs of literal characters in a pattern."""
    try:
        tree = _parser.parse(pattern, flags)
    except re.error:
        return []
    found = []

    def walk(items):
        run = []
        for op, av in items:
            if op is sre.LITERAL:
                run.append(chr(av))
                continue
            if run:
                found.append("".join(run))
                run = []
            if op is sre.BRANCH:
                for alt in av[1]:
                    walk(alt)
            elif op is sre.SUBPATTERN:
                walk(av[3])
            elif op in (sre.MAX_REPEAT, sre.MIN_REPEAT, sre.POSSESSIVE_REPEAT):
                walk(av[2])
            elif op is sre.ATOMIC_GROUP:
                walk(av)
        if run:
            found.append("".join(run))

    walk(tree)
    return found


def grammar_flags(grammar):
    """The flags of a grammar's patterns."""
    flags = 0
    for flag in grammar.get("flags", []):
        flags |= {"i": re.I, "m": re.M, "s": re.S, "x": re.X, "a": re.A, "u": re.U}.get(flag, 0)
    return flags


def bound_texts(name):
    """Texts at the large bounds of the repeats in a lexer's patterns
    (``[\\w.]{1,100}``) and one beyond, made from its grammar."""
    path = GRAMMARS / f"{name}.toml"
    if not path.exists():
        return []
    grammar = tomllib.loads(path.read_text(encoding="utf-8"))
    flags = grammar_flags(grammar)
    patterns = {rule["pattern"] for rules in grammar.get("states", {}).values() for rule in rules}
    out = []
    for pattern in sorted(patterns):
        bounds = [int(bound) for bound in re.findall(r"\{\d*,(\d+)\}", pattern)]
        rng = random.Random(pattern)
        large = sum(bound >= LARGE_BOUND for bound in bounds)
        # Each bound alone, and all at once.
        for n in [*range(large), *([None] if large > 1 and name not in OVER_BUDGET else [])]:
            out += [sample(pattern, flags, rng, (n, more)) for more in (0, 1)]
    return out


def grammar_fragments(name):
    """Fragments for a lexer's snippets, made from its grammar."""
    path = GRAMMARS / f"{name}.toml"
    if not path.exists():
        return None
    grammar = tomllib.loads(path.read_text(encoding="utf-8"))
    if "delegate" in grammar:
        # Those of both lexers it delegates to.
        parts = [grammar_fragments(grammar["delegate"][k]) for k in ("root", "language")]
        return sorted(set().union(*(set(p) for p in parts if p))) or None
    flags = grammar_flags(grammar)
    rng = random.Random(name)
    out = set(COMMON)
    for rules in grammar.get("states", {}).values():
        for rule in rules:
            pattern = rule["pattern"]
            out.update(lit for lit in literals(pattern, flags) if len(lit) <= 20)
            for _ in range(2):
                text = sample(pattern, flags, rng)
                if 0 < len(text) <= 40:
                    out.add(text)
    return sorted(out)


def lines(items):
    """A JSON list with one item per line."""
    return "[\n" + ",\n".join(json.dumps(item, ensure_ascii=False) for item in items) + "\n]\n"


def new_lexer(language, **options):
    """A new lexer of the language, as in a new process: three of Pygments'
    lexers keep what a text leaves in attributes of their class, which all
    their lexers share (HaxeLexer the stacks of its open ``#if``,
    CsoundOrchestraLexer, also within Csound documents, the opcodes the
    code defines, XQueryLexer the states to go back to); they are emptied."""
    HaxeLexer.preproc_stack.clear()
    CsoundOrchestraLexer.user_defined_opcodes.clear()
    XQueryLexer.xquery_parse_state.clear()
    return get_lexer_by_name(language, **options)


def time_out(*_):
    raise TimeoutError


def keeps_text(code, language):
    """Whether Pygments' tokens of the code are the text it lexes (line
    ends as \\n, none at the start and one at the end), and Pygments does
    not raise and ends within 10 seconds."""
    text = code.replace("\r\n", "\n").replace("\r", "\n").strip("\n") + "\n"
    # Pygments may not end (wikitext on a tag that ends in a comment's end).
    signal.signal(signal.SIGALRM, time_out)
    signal.alarm(10)
    try:
        return "".join(value for _, value in pygments.lex(code, new_lexer(language))) == text
    except Exception:
        # Pygments raises (as UrbiScript's lexer on a blob longer than the
        # text) or takes too long: it gives no tokens to compare with.
        return False
    finally:
        signal.alarm(0)


def tokens(code, language, **options):
    """Pygments' tokens of the code as ``get_tokens`` gives them (not
    joined, with the line end it adds at the end): the name of each type
    without ``Token.``, and its text. The test joins them as docutils'
    ``code_analyzer`` does."""
    lexer = new_lexer(language, **options)
    return [[str(ttype).removeprefix("Token."), value] for ttype, value in pygments.lex(code, lexer)]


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


def classes():
    """Pygments' lexer classes, by name."""
    return {
        name: getattr(importlib.import_module(module), name) for name, (module, *_rest) in sorted(LEXERS.items())
    }


def analyser_strings(cls):
    """The string constants of the source of a lexer's own analyser."""
    function = cls.__dict__.get("analyse_text")
    function = getattr(function, "__func__", function)
    if function is None or not function.__closure__:
        return []
    function = function.__closure__[0].cell_contents
    tree = ast.parse(textwrap.dedent(inspect.getsource(function)))
    return sorted({n.value for n in ast.walk(tree) if isinstance(n, ast.Constant) and isinstance(n.value, str)})


def analyser_texts():
    """Texts to score: the sample files of the corpus (by path), a few
    snippets of each language, and texts made for each analyser: strings that
    its patterns match, and the strings of its source, alone, at the start
    of a line and after other text."""
    files, texts = [], set()
    for directory in sorted(p for p in CORPUS.iterdir() if p.is_dir()):
        for source in sorted(directory.iterdir()):
            if source.suffix != ".tokens" and source.name != "random.json":
                files.append(str(source))
        snippets = directory / "random.json"
        if snippets.exists():
            texts.update(s["code"] for s in json.loads(snippets.read_text(encoding="utf-8"))[:5])
    snapshot = tomllib.loads((GRAMMARS / "analysers.toml").read_text(encoding="utf-8"))
    rng = random.Random("analysers")
    made = set()
    for name, analyser in snapshot["analysers"].items():
        for p in analyser["patterns"]:
            flags = 0
            for flag in p["flags"]:
                flags |= {"i": re.I, "m": re.M, "s": re.S, "x": re.X}[flag]
            for _ in range(3):
                text = sample(p["pattern"], flags, rng)
                if p["use"] == "shebang":
                    text = "#!/usr/bin/env " + text
                made.add(text)
            made.update(literals(p["pattern"], flags))
    for cls in classes().values():
        made.update(analyser_strings(cls))
    for text in made:
        texts.update({text, text + "\n", "x y\n" + text, "  " + text + " z"})
    # Vim modelines, which guess_lexer reads first.
    texts.update(MODELINES)
    return files, sorted(texts)


# Texts with Vim modelines (in the first or last lines, with known and
# unknown file types, and lexers rubricator lacks).
MODELINES = [
    "# vim: set ft=python:\nx = 1\n",
    "x = 1\n/* vim: ft=c */\n",
    "% vi: syntax=tex\n\\section{a}\n",
    "a\nb\nc\nd\ne\nf\ng\nh\n# vim<703: filetype=ruby:\n",
    "a\nb\nc\nd\ne\n# ex: ft=haskell:\nf\ng\nh\ni\nj\nk\n",
    "# vim: ft=nolanguage\ndef f(): pass\n",
    "# vim:ts=4:ft=sh:ft=perl\n",
    "# vim: ft=xquery\n",
    "evim: ft=java\n",
]


def analysers():
    """The scores of the analysers of all lexers for texts, the lexers
    Pygments picks for file names with those texts, and the lexers it
    guesses for them alone."""
    files, texts = analyser_texts()
    lexers = classes()
    contents = [pathlib.Path(f).read_text(encoding="utf-8") for f in files] + texts
    scores = []
    for i, text in enumerate(contents):
        for name, cls in lexers.items():
            score = cls.analyse_text(text)
            if score:
                scores.append([i, name, score])
    # File names that more than one lexer has a pattern for (as primary or
    # alias pattern), each with the texts that some of them score highest.
    candidates = {}
    for name, cls in lexers.items():
        for pattern in list(cls.filenames) + list(cls.alias_filenames):
            candidates.setdefault(filename_for(pattern), set())
    for filename in candidates:
        for name, cls in lexers.items():
            if any(_fn_matches(filename, p) for p in list(cls.filenames) + list(cls.alias_filenames)):
                candidates[filename].add(name)
    best = {}
    for i, name, score in scores:
        best.setdefault(name, []).append((score, i))
    choices = []
    for filename, names in sorted(candidates.items()):
        if len(names) < 2:
            continue
        picks = {0}
        for name in sorted(names):
            picks.update(i for _, i in sorted(best.get(name, []), reverse=True)[:3])
        for i in sorted(picks):
            text = contents[i]
            found = find_lexer_class_for_filename(filename, text)
            try:
                guessed = guess_lexer_for_filename(filename, text)
            except pygments.util.ClassNotFound:
                guessed = None
            # Pygments takes the first lexer with a score of 1 from a set:
            # several make the choice depend on the hash of classes.
            ones = [n for n in names if lexers[n].analyse_text(text) == 1.0]
            guessed = type(guessed).__name__ if guessed is not None and len(ones) < 2 else "?"
            choices.append([filename, i, found.__name__ if found else None, guessed])
    guesses = []
    for i, text in enumerate(contents):
        try:
            guesses.append([i, type(guess_lexer(text)).__name__])
        except pygments.util.ClassNotFound:
            guesses.append([i, None])
    return {"files": files, "texts": texts, "scores": scores, "choices": choices, "guesses": guesses}


def options():
    """Cases of the options all lexers take: for each directory of the
    corpus, its first snippet with blank lines, spaces and tabs around it
    and a line end of \\r\\n in it, with each set of OPTION_SETS. Robot
    Framework's lexer sets ``tabsize`` itself (rubricator keeps its tabs);
    snippets where Pygments' tokens are not the text it prepares are left
    out, as in ``random.json``."""
    cases = []
    for directory in sorted(p for p in CORPUS.iterdir() if p.is_dir()):
        language = directory.name
        snippets = directory / "random.json"
        if language == "robotframework" or not snippets.exists():
            continue
        code = json.loads(snippets.read_text(encoding="utf-8"))[0]["code"]
        code = "\n \n\t" + code + "\r\nx\ty \t\n\n "
        for opts in OPTION_SETS:
            signal.signal(signal.SIGALRM, time_out)
            signal.alarm(10)
            try:
                found = tokens(code, language, **opts)
            except Exception:
                continue
            finally:
                signal.alarm(0)
            text = new_lexer(language, **opts)._preprocess_lexer_input(code)
            if "".join(value for _, value in found) == text:
                cases.append({"language": language, "options": opts, "code": code, "tokens": found})
    for language, opts in OWN_OPTION_SETS:
        directory = CORPUS / language
        snippets = json.loads((directory / "random.json").read_text(encoding="utf-8"))
        codes = [source.read_text(encoding="utf-8") for source in sorted(directory.iterdir())
                 if source.suffix != ".tokens" and source.name != "random.json"]
        codes += [case["code"] for case in snippets[:OWN_OPTION_SNIPPETS]]
        codes += OWN_OPTION_TEXTS.get(language, [])
        for code in codes:
            found = tokens(code, language, **opts)
            text = new_lexer(language, **opts)._preprocess_lexer_input(code)
            if "".join(value for _, value in found) == text:
                cases.append({"language": language, "options": opts, "code": code, "tokens": found})
    return cases


def styles():
    """Each style as Pygments resolves it, and style sheets of them."""
    out = []
    for name in STYLE_MAP:
        style = get_style_by_name(name)
        types = {}
        for ttype in style._styles:
            d = style.style_for_token(ttype)
            found = [
                d["color"], d["bgcolor"], d["border"], d["bold"], d["italic"], d["underline"],
                bool(d["roman"]), bool(d["sans"]), bool(d["mono"]),
            ]
            # Types with nothing set are left out.
            if any(found):
                types[str(ttype).removeprefix("Token.")] = found
        out.append({
            "name": name,
            "description": docstring_headline(style),
            "background": style.background_color,
            "highlight": style.highlight_color,
            "line_numbers": [style.line_number_color, style.line_number_background_color,
                             style.line_number_special_color, style.line_number_special_background_color],
            "types": types,
        })
    css = []
    for name in STYLE_MAP:
        for selectors in CSS_SELECTORS:
            css.append({"style": name, "options": {}, "selectors": selectors,
                        "css": HtmlFormatter(style=name).get_style_defs(selectors)})
    for name in STYLE_MAP:
        css.append({"style": name, "formatter": "latex", "options": {},
                    "css": get_formatter_by_name("latex", style=name).get_style_defs()})
    for options in [{"commandprefix": "C"}, {"commandprefix": "P_Y"}]:
        css.append({"style": "default", "formatter": "latex", "options": options,
                    "css": get_formatter_by_name("latex", style="default", **options).get_style_defs()})
    for name in CSS_STYLES:
        for options in CSS_OPTIONS:
            for selectors in CSS_MORE_SELECTORS:
                css.append({"style": name, "options": options, "selectors": selectors,
                            "css": HtmlFormatter(style=name, **options).get_style_defs(selectors)})
    return out, css


def html_cases():
    """Code with the options of HTML_OPTIONS, as Pygments' HTML formatter
    writes it (``highlight``)."""
    codes = list(HTML_TEXTS)
    for language, count in HTML_SAMPLES:
        source = next(p for p in sorted((CORPUS / language).iterdir())
                      if p.suffix != ".tokens" and p.name != "random.json")
        codes.append((language, "".join(source.read_text(encoding="utf-8").splitlines(True)[:count])))
    cases = []
    for options in HTML_OPTIONS:
        for language, code in codes:
            lexer = get_lexer_by_name(language)
            html = pygments.highlight(code, lexer, HtmlFormatter(**options))
            if isinstance(html, bytes):
                html = html.decode(options.get("encoding", "utf-8"))
            cases.append({"language": language, "options": options, "code": code, "html": html})
    return cases


def formatter_cases():
    """Code as the other formatters write it (``highlight``)."""
    codes = list(FORMATTER_TEXTS)
    for language, count in HTML_SAMPLES:
        source = next(p for p in sorted((CORPUS / language).iterdir())
                      if p.suffix != ".tokens" and p.name != "random.json")
        codes.append((language, "".join(source.read_text(encoding="utf-8").splitlines(True)[:count])))
    cases = []
    for name, options in FORMATTER_OPTIONS:
        for language, code in codes:
            try:
                out = pygments.highlight(code, get_lexer_by_name(language), get_formatter_by_name(name, **options))
            except UnicodeEncodeError:
                # Text the encoding of the output has no characters for.
                continue
            if isinstance(out, bytes):
                out = out.decode(options.get("encoding", "ascii"))
            cases.append({"formatter": name, "options": options, "language": language, "code": code,
                          "output": out})
    return cases


def cli_cases():
    """The command lines of CLI_CASES as pygmentize (the pinned Pygments,
    ``python -m pygments``) runs them: its output, its status, and its
    message where it fails with 1."""
    env = {"PATH": os.environ.get("PATH", ""), "TERM": "dumb", "LC_ALL": "C.UTF-8"}
    cases = []
    for args, stdin in CLI_CASES:
        run = subprocess.run([sys.executable, "-I", "-m", "pygments", *args], input=stdin.encode(),
                             capture_output=True, env=env, check=False)
        case = {"args": args, "stdin": stdin, "status": run.returncode, "stdout": run.stdout.decode()}
        if run.returncode == 1:
            case["stderr"] = run.stderr.decode()
        cases.append(case)
    return cases


def write_styles():
    found, css = styles()
    STYLES.write_text('{\n"styles": ' + lines(found) + ',\n"css": ' + lines(css) + "}\n", encoding="utf-8")
    HTML.write_text(lines(html_cases()), encoding="utf-8")
    FORMATTERS.write_text(lines(formatter_cases()), encoding="utf-8")
    CLI.write_text(lines(cli_cases()), encoding="utf-8")


def write_analysers():
    found = analysers()
    ANALYSERS.write_text(
        '{\n"files": '
        + lines(found["files"])
        + ',\n"texts": '
        + lines(found["texts"])
        + ',\n"scores": '
        + lines(found["scores"])
        + ',\n"choices": '
        + lines(found["choices"])
        + ',\n"guesses": '
        + lines(found["guesses"])
        + "}\n",
        encoding="utf-8",
    )


def main() -> None:
    if pygments.__version__ != PYGMENTS_VERSION:
        sys.exit(f"needs Pygments {PYGMENTS_VERSION}, not {pygments.__version__}")
    if sys.argv[1:] == ["--analysers"]:
        write_analysers()
        return
    if sys.argv[1:] == ["--options"]:
        OPTIONS.write_text(lines(options()), encoding="utf-8")
        return
    if sys.argv[1:] == ["--styles"]:
        write_styles()
        return
    found = lookups()
    LOOKUPS.write_text(
        '{\n"filenames": ' + lines(found["filenames"]) + ',\n"mimetypes": ' + lines(found["mimetypes"]) + "}\n",
        encoding="utf-8",
    )
    # A directory for each lexer with a grammar and none yet.
    covered = {type(get_lexer_by_name(d.name)) for d in CORPUS.iterdir() if d.is_dir()}
    for path in sorted(GRAMMARS.glob("*.toml")):
        name = path.stem
        if name == "analysers":
            # The analysers' patterns, not a lexer's.
            continue
        helper = (GRAMMARS / f"{name}.override.toml").exists() and "feature" in tomllib.loads(
            (GRAMMARS / f"{name}.override.toml").read_text(encoding="utf-8")
        )
        if not name.endswith(".override") and not helper and type(get_lexer_by_name(name)) not in covered:
            (CORPUS / name).mkdir()
    for directory in sorted(p for p in CORPUS.iterdir() if p.is_dir()):
        language = directory.name
        for source in sorted(directory.iterdir()):
            if source.suffix == ".tokens" or source.name == "random.json":
                continue
            code = source.read_text(encoding="utf-8")
            out = source.with_name(source.name + ".tokens")
            out.write_text(lines(tokens(code, language)), encoding="utf-8")
        fragments, snippets, longest = FRAGMENTS.get(language), SNIPPETS, 30
        if not fragments:
            fragments, snippets, longest = grammar_fragments(language), GRAMMAR_SNIPPETS, 20
        if fragments:
            rng = random.Random(language)
            cases = []
            while len(cases) < snippets:
                code = "".join(rng.choice(fragments) for _ in range(rng.randint(1, longest)))
                # Where Pygments loses, repeats or reorders text (Shen,
                # Inform 6, some consoles) or raises (UrbiScript),
                # rubricator keeps the text as it is: such snippets are left
                # out.
                if keeps_text(code, language):
                    cases.append({"code": code, "tokens": tokens(code, language)})
            cases += [
                {"code": code, "tokens": tokens(code, language)}
                for code in bound_texts(language)
                if keeps_text(code, language)
            ]
            (directory / "random.json").write_text(lines(cases), encoding="utf-8")
    # Last: they take snippets of the corpus.
    OPTIONS.write_text(lines(options()), encoding="utf-8")
    write_analysers()
    write_styles()


if __name__ == "__main__":
    main()
