// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `Modula2Lexer.get_tokens_unprocessed`, with its options
//! `dialect` and `treat_stdlib_adts_as_builtins`. Its option `style`
//! (`algol`, `algol_nu`) only changes the text (reserved words lowercased,
//! `#` as `≠`), which rubricator keeps as it is.

use crate::Token;
use crate::custom::Words;

/// Pygments' dialects, in its order (the lists of words of each follow
/// each other in it).
const DIALECTS: [&str; 9] = [
    "unknown",
    "m2pim",
    "m2iso",
    "m2r10",
    "objm2",
    "m2iso+aglet",
    "m2pim+gm2",
    "m2iso+p1",
    "m2iso+xds",
];

/// The lists of words of each dialect, in their order.
const LISTS: usize = 10;
const REJECT: usize = 0;

/// The types of names in the lists after the lexemes to reject (reserved
/// words, builtins, pseudo-builtins, ADTs, modules, types, procedures,
/// variables, constants), the first list a name is in giving its type.
const NAMES: [Token; 9] = [
    Token::KeywordReserved,
    Token::NameBuiltin,
    Token::NameBuiltinPseudo,
    Token::NameBuiltinPseudo,
    Token::NameNamespace,
    Token::NameClass,
    Token::NameFunction,
    Token::NameVariable,
    Token::NameConstant,
];

/// Names get their types from the dialect's lists, lexemes it rejects are
/// errors, and so are numbers and comments it does not have; the first
/// special comment that names a dialect (`(*!m2pim*)`) sets it. The state
/// is the dialect, plus [`SET_BY_TAG`] once a comment has set it and
/// [`ADTS_AS_NAMESPACES`] where the standard library's ADTs are not
/// builtins (see [`start`]).
#[allow(clippy::unnecessary_wraps)] // The signature of a filter.
pub(crate) fn modula2(
    words: &[Words],
    state: &mut u32,
    token: Token,
    text: &str,
    _: &mut Vec<(Token, usize)>,
) -> Option<Token> {
    if *state & SET_BY_TAG == 0
        && token == Token::CommentSpecial
        && let Some(d) = tag(text)
    {
        *state = d | SET_BY_TAG | *state & ADTS_AS_NAMESPACES;
    }
    let dialect = (*state & !(SET_BY_TAG | ADTS_AS_NAMESPACES)) as usize;
    let adts_as_namespaces = *state & ADTS_AS_NAMESPACES != 0;
    let name = DIALECTS.get(dialect).copied().unwrap_or_default();
    let list = |i: usize| words.get(dialect * LISTS + i);
    Some(if token == Token::Name {
        NAMES
            .iter()
            .enumerate()
            .find(|&(i, _)| super::is_word(list(REJECT + 1 + i), text))
            .map_or(token, |(i, &t)| {
                if i == ADTS && adts_as_namespaces {
                    Token::NameNamespace
                } else {
                    t
                }
            })
    } else if token.is_in("literal.number") {
        number(name, token, text)
    } else if token.is_in("comment") {
        comment(name, token, text)
    } else if super::is_word(list(REJECT), text) {
        Token::Error
    } else {
        token
    })
}

/// The bit of the state that a comment has set the dialect.
const SET_BY_TAG: u32 = 1 << 31;

/// The bit of the state that the ADTs of the standard library are
/// namespaces, not builtins (`treat_stdlib_adts_as_builtins` off).
const ADTS_AS_NAMESPACES: u32 = 1 << 30;

/// The place of the ADTs in [`NAMES`].
const ADTS: usize = 3;

/// The state the filter starts in (Pygments' `__init__`): the first
/// dialect of the option `dialect` that is one of Pygments' but the
/// unknown one and the last (Pygments takes `dialects[1:-1]`), else the
/// unknown one; and whether ADTs are namespaces.
pub(crate) fn start(options: &crate::Options) -> u32 {
    let last = DIALECTS.len() - 1;
    let dialect = options
        .list("dialect")
        .unwrap_or_default()
        .iter()
        .find_map(|d| (1..last).find(|&i| DIALECTS.get(i) == Some(&d.as_str())))
        .unwrap_or(0);
    let adts = if options.switch("treat_stdlib_adts_as_builtins", true) {
        0
    } else {
        ADTS_AS_NAMESPACES
    };
    u32::try_from(dialect).unwrap_or(0) | adts
}

/// The dialect a special comment names (`(*!m2pim*)`), if it names one but
/// the unknown dialect.
fn tag(text: &str) -> Option<u32> {
    let indicator = text.strip_prefix("(*!")?.strip_suffix("*)")?;
    if text.len() <= 5 {
        return None;
    }
    let i = DIALECTS.iter().skip(1).position(|&d| d == indicator)?;
    u32::try_from(i + 1).ok()
}

/// The type of a number in the dialect.
fn number(dialect: &str, token: Token, text: &str) -> Token {
    let modern = matches!(dialect, "m2r10" | "objm2");
    if dialect != "unknown" && !modern {
        let prefix = text.chars().take(2).collect::<String>();
        if text.contains('\'') || matches!(prefix.as_str(), "0b" | "0x" | "0u") {
            return Token::Error;
        }
    } else if modern
        && (token == Token::NumberOct
            || token == Token::NumberHex && text.contains('H')
            || token == Token::NumberFloat && text.contains('E'))
    {
        return Token::Error;
    }
    token
}

/// The type of a comment in the dialect.
fn comment(dialect: &str, token: Token, text: &str) -> Token {
    let pim = dialect.starts_with("m2pim");
    let single = token == Token::CommentSingle && !matches!(dialect, "unknown" | "m2r10" | "objm2");
    let iso_pragma = token == Token::CommentPreproc && text.starts_with("<*") && pim;
    if single || iso_pragma {
        Token::Error
    } else if token == Token::CommentPreproc
        && text.starts_with("(*$")
        && dialect != "unknown"
        && !pim
    {
        Token::CommentMultiline
    } else {
        token
    }
}
