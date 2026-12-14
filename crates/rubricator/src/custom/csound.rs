// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! The callbacks of Pygments' `CsoundOrchestraLexer`: opcodes the code
//! defines, which are functions for the rest of the text, and names, which
//! are builtin opcodes (the data's list of words), defined ones, or
//! variables with a prefix of their type.

use super::Call;
use crate::Token;
use crate::engine::span;

/// `opcode_name_callback`: the name of an opcode that the code defines.
pub(crate) fn opcode_name(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 0) else {
        return;
    };
    let name = c.t.get(start..end).unwrap_or_default();
    c.cx.csound_opcodes.insert(name.to_owned());
    c.cx.push(Token::NameFunction, c.base + start, c.base + end);
}

/// The length of a variable's type prefix (`g?[afikSw]`) in `name`, if a
/// word character follows it (`re.search(r'^(g?[afikSw])(\w+)', name)`;
/// names are word characters).
fn type_prefix(name: &str) -> Option<usize> {
    let b = name.as_bytes();
    let kind = |i: usize| b.get(i).is_some_and(|c| b"afikSw".contains(c));
    let n = if b.first() == Some(&b'g') && kind(1) {
        2
    } else if kind(0) {
        1
    } else {
        return None;
    };
    (name.len() > n).then_some(n)
}

/// `name_callback`: a name (group 1), a builtin or defined opcode or a
/// variable, and its type annotation (`:` and a letter, groups 2 and 3).
pub(crate) fn name(c: &mut Call<'_, '_>) {
    let Some((start, end)) = span(c.s, 1) else {
        return;
    };
    let base = c.base;
    let name = c.t.get(start..end).unwrap_or_default();
    let mut annotation = Token::KeywordType;
    if c.g
        .words
        .first()
        .is_some_and(|w| w.contains(name.as_bytes()))
    {
        c.cx.push(Token::NameBuiltin, base + start, base + end);
    } else if c.cx.csound_opcodes.contains(name) {
        c.cx.push(Token::NameFunction, base + start, base + end);
    } else {
        annotation = Token::Name;
        match type_prefix(name) {
            Some(n) => {
                c.cx.push(Token::KeywordType, base + start, base + start + n);
                c.cx.push(Token::Name, base + start + n, base + end);
            }
            None => c.cx.push(Token::Name, base + start, base + end),
        }
    }
    if let (Some((a, e)), Some((x, y))) = (span(c.s, 2), span(c.s, 3))
        && a < e
    {
        c.cx.push(Token::Punctuation, base + a, base + e);
        c.cx.push(annotation, base + x, base + y);
    }
}

/// The callback of this function's name (after `csound::`).
pub(crate) fn callback(function: &str) -> Option<super::Callback> {
    // A closure or function as a callback.
    const fn f(f: super::Callback) -> super::Callback {
        f
    }
    match function {
        "opcode_name" => Some(f(opcode_name)),
        "name" => Some(f(name)),
        _ => None,
    }
}
