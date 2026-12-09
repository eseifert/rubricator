// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Looks lexers up by arbitrary names, file names and MIME types. Any panic
//! or hang is a bug.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rubricator::{Lexer, is_pygments_name};

fuzz_target!(|data: &str| {
    let _ = Lexer::by_name(data);
    let _ = is_pygments_name(data);
    let _ = Lexer::for_filename(data);
    let _ = Lexer::for_mimetype(data);
});
