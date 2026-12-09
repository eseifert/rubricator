// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `MakefileLexer`, which is Python code, not rules.

use crate::Token;
use crate::engine::{Cx, Spliced};
use crate::generated::basemake;
use crate::generated::make::{COMMENT_SLOTS, SPECIAL_SLOTS, comment, special};

/// `MakefileLexer.get_tokens_unprocessed`: lines of directives (and the
/// lines they continue with a backslash) are preprocessor comments, lines
/// of comments comments, and the rest goes to the base lexer.
pub(crate) fn lex(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    let mut code = Spliced::default();
    let mut continued = false;
    let mut start = 0;
    for end in super::line_ends(t) {
        let line = t.get(start..end).unwrap_or_default();
        let mut s = [usize::MAX; SPECIAL_SLOTS];
        let mut c = [usize::MAX; COMMENT_SLOTS];
        if continued || special(line.as_bytes(), 0, cx, &mut s).is_some() {
            code.insert(Token::CommentPreproc, start, end);
            continued = line.trim_matches(super::is_space).ends_with('\\');
        } else if comment(line.as_bytes(), 0, cx, &mut c).is_some() {
            code.insert(Token::Comment, start, end);
        } else {
            code.push(t, start, end);
        }
        start = end;
    }
    super::splice_into(cx, base, &code, basemake::lex);
}
