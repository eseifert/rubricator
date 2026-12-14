// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Chooses lexers by file name and code, as Pygments does with its
//! analysers: the first byte picks a file name that several lexers have a
//! pattern for (or the name is the input's first line, if the byte is past
//! the list), the rest is the code, which also guesses a lexer alone. Any
//! panic or hang is a bug.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rubricator::Lexer;

/// File names that more than one of Pygments' lexers has a pattern for.
static NAMES: &[&str] = &[
    "CMakeLists.txt", "Makefile.x", "meson_options.txt", "todo.txt", "x.ASM", "x.G", "x.S",
    "x.as", "x.asax", "x.ascx", "x.ashx", "x.asm", "x.asmx", "x.aspx", "x.axd", "x.b", "x.bas",
    "x.bug", "x.cl", "x.cp", "x.css", "x.def", "x.ecl", "x.feature", "x.fhtml", "x.fs", "x.g",
    "x.gd", "x.googlesql.sql", "x.h", "x.hh", "x.htm", "x.html", "x.i", "x.inc", "x.incl",
    "x.inf", "x.j", "x.js", "x.las", "x.lasso", "x.lasso8", "x.lean", "x.m", "x.mac", "x.mi",
    "x.mm", "x.n", "x.p", "x.php", "x.php3", "x.pl", "x.pm", "x.pro", "x.prolog", "x.rl",
    "x.s", "x.sc", "x.scd", "x.sql", "x.t", "x.toc", "x.tpl", "x.tst", "x.ttl", "x.u", "x.v",
    "x.vm", "x.xhtml", "x.xml", "x.xsl", "x.xslt", "xSpec.hs",
];

fuzz_target!(|input: &[u8]| {
    let Some((&pick, rest)) = input.split_first() else {
        return;
    };
    let Ok(rest) = std::str::from_utf8(rest) else {
        return;
    };
    let (name, code) = match NAMES.get(usize::from(pick)) {
        Some(name) => (*name, rest),
        None => rest.split_once('\n').unwrap_or((rest, "")),
    };
    let _ = Lexer::for_filename_and_code(name, code);
    let _ = Lexer::guess_for_filename(name, code);
    let _ = Lexer::guess(code);
});
