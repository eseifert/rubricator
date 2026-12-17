// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The text a formatter writes.
//!
//! A `String` that doubles when full leaves up to half of its memory unused
//! at the end, and output can be large (several times the code). [`Output`]
//! grows as Python's buffers do, by an eighth, once it holds more than a few
//! pages: what the formatters write then takes about as much memory as it is
//! long. Copying the text when it grows still costs linear time in all.

use std::fmt;
use std::ops::Deref;

/// Below this many bytes an [`Output`] doubles when full (as a `String`).
const SMALL: usize = 1 << 16;

/// A `String` that grows by an eighth once it is large. It reads as a
/// `String`; it is written only through its own methods, which keep to how
/// it grows.
#[derive(Debug, Default)]
pub(crate) struct Output(String);

impl Output {
    /// An output with room for `capacity` bytes.
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self(String::with_capacity(capacity))
    }

    /// Appends text.
    #[inline]
    pub(crate) fn push_str(&mut self, text: &str) {
        self.room(text.len());
        self.0.push_str(text);
    }

    /// Appends a character.
    #[inline]
    pub(crate) fn push(&mut self, c: char) {
        self.room(c.len_utf8());
        self.0.push(c);
    }

    /// Puts text in front of what is there.
    pub(crate) fn insert_str(&mut self, index: usize, text: &str) {
        self.room(text.len());
        self.0.insert_str(index, text);
    }

    /// Makes room for `more` bytes.
    #[inline]
    fn room(&mut self, more: usize) {
        if self.0.capacity() - self.0.len() < more {
            self.grow(more);
        }
    }

    #[cold]
    fn grow(&mut self, more: usize) {
        let len = self.0.len();
        let step = if len < SMALL { len.max(64) } else { len / 8 };
        self.0.reserve_exact(more.max(step));
    }
}

impl Deref for Output {
    type Target = String;

    fn deref(&self) -> &String {
        &self.0
    }
}

impl From<Output> for String {
    fn from(output: Output) -> Self {
        output.0
    }
}

impl fmt::Write for Output {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.push_str(text);
        Ok(())
    }

    fn write_char(&mut self, c: char) -> fmt::Result {
        self.push(c);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Output, SMALL};

    #[test]
    fn grows_by_an_eighth_when_large() {
        let mut out = Output::default();
        let line = "x".repeat(1000);
        while out.len() < 4 * SMALL {
            out.push_str(&line);
        }
        assert!(out.capacity() <= out.len() + out.len() / 8 + line.len());
        let len = out.len();
        out.insert_str(0, "<");
        assert!(out.starts_with("<x"));
        assert_eq!(String::from(out).len(), len + 1);
    }
}
