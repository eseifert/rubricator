// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' `ErbLexer`, which is Python code, not rules.

use crate::Token;
use crate::engine::Cx;
use crate::generated::RUBY;

/// The tags of `ErbLexer._block_re`, in its order, but for the line of
/// Ruby (`^%[^%].*?$`), which comes last.
const TAGS: [&str; 8] = ["<%%", "%%>", "<%=", "<%#", "<%-", "<%", "-%>", "%>"];

/// The length of the tag at `i`, if one starts there (as
/// `ErbLexer._block_re` with `re.MULTILINE` matches): one of [`TAGS`], or
/// a line that starts with `%` and a character other than `%` (which may
/// be a line end) up to its end.
fn tag_at(t: &str, i: usize) -> Option<usize> {
    let rest = t.get(i..)?;
    if let Some(tag) = TAGS.iter().find(|tag| rest.starts_with(*tag)) {
        return Some(tag.len());
    }
    let line_start = i == 0 || t.as_bytes().get(i - 1) == Some(&b'\n');
    let mut chars = rest.chars();
    match (chars.next(), chars.next()) {
        (Some('%'), Some(c)) if line_start && c != '%' => {
            let after = 1 + c.len_utf8();
            let end = rest
                .get(after..)
                .and_then(|r| r.find('\n'))
                .map_or(rest.len(), |e| after + e);
            Some(end)
        }
        _ => None,
    }
}

/// `ErbLexer._block_re.split(t)`: the ranges of the text and the tags,
/// alternately (text first and last, maybe empty).
fn split(t: &str) -> Vec<(usize, usize)> {
    let mut pieces = Vec::new();
    let (mut text, mut i) = (0, 0);
    while i < t.len() {
        match tag_at(t, i) {
            Some(len) => {
                pieces.push((text, i));
                pieces.push((i, i + len));
                i += len;
                text = i;
            }
            None => {
                i += t
                    .get(i..)
                    .and_then(|r| r.chars().next())
                    .map_or(1, char::len_utf8);
            }
        }
    }
    pieces.push((text, t.len()));
    pieces
}

/// `ErbLexer.get_tokens_unprocessed`: the text between the tags is other
/// text, the code in `<% %>`, `<%= %>`, `<%- %>` and on `%` lines Ruby, the
/// text in `<%# %>` a comment, the tags preprocessor comments (a closing
/// tag without an opening one an error).
pub(crate) fn erb(t: &str, base: usize, _stack: &[u16], cx: &mut Cx<'_>) {
    let mut pieces = split(t).into_iter();
    let text = |(s, e): (usize, usize)| t.get(s..e).unwrap_or_default();
    // What comes next: text (0), a tag (1), or the tag that ends a block
    // (2).
    let mut state = 0;
    while let Some(piece) = pieces.next() {
        let (s, e) = piece;
        match state {
            0 => {
                cx.push(Token::Other, base + s, base + e);
                state = 1;
            }
            1 => match text(piece) {
                "<%%" | "%%>" => {
                    cx.push(Token::Other, base + s, base + e);
                    state = 0;
                }
                "<%#" => {
                    cx.push(Token::CommentPreproc, base + s, base + e);
                    if let Some((cs, ce)) = pieces.next() {
                        cx.push(Token::Comment, base + cs, base + ce);
                    }
                    state = 2;
                }
                "<%" | "<%=" | "<%-" => {
                    cx.push(Token::CommentPreproc, base + s, base + e);
                    if let Some(code) = pieces.next() {
                        cx.using(&RUBY, t, base, code, &[0]);
                    }
                    state = 2;
                }
                "%>" | "-%>" => {
                    cx.push(Token::Error, base + s, base + e);
                    state = 0;
                }
                _ => {
                    // A line of Ruby after `%`.
                    cx.push(Token::CommentPreproc, base + s, base + s + 1);
                    cx.using(&RUBY, t, base, (s + 1, e), &[0]);
                    state = 0;
                }
            },
            _ => {
                let token = match text(piece) {
                    "%>" | "-%>" => Token::CommentPreproc,
                    _ => Token::Other,
                };
                cx.push(token, base + s, base + e);
                state = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn splits_as_the_regular_expression() {
        let pieces = |t: &'static str| -> Vec<&'static str> {
            split(t).into_iter().map(|(s, e)| &t[s..e]).collect()
        };
        assert_eq!(pieces(""), [""]);
        assert_eq!(pieces("a<%= x %>b"), ["a", "<%=", " x ", "%>", "b"]);
        assert_eq!(pieces("<%%>"), ["", "<%%", ">"]);
        assert_eq!(pieces("%x y\nz"), ["", "%x y", "\nz"]);
        assert_eq!(pieces("a\n%\nb\nc"), ["a\n", "%\nb", "\nc"]);
        assert_eq!(pieces("a%x\n%%y\n%>"), ["a%x\n%%y\n", "%>", ""]);
        assert_eq!(pieces("%é"), ["", "%é", ""]);
    }
}
