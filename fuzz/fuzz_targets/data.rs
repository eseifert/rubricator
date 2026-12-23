// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Loads data as a lexer and highlights a few texts with it: the input as
//! it is (first byte even), or a lexer's data in the repository with bytes
//! changed (first byte odd: it picks the data, then each four bytes change
//! one, at the position of the first three). Any panic, hang or excessive
//! allocation is a bug; data that loads may give any tokens.

#![no_main]

use libfuzzer_sys::fuzz_target;
use rubricator::LoadedLexer;

static DATA: &[&[u8]] = &[
    include_bytes!("../../crates/rubricator/src/generated/python.bin"),
    include_bytes!("../../crates/rubricator/src/generated/yaml.bin"),
    include_bytes!("../../crates/rubricator/src/generated/ruby.bin"),
    include_bytes!("../../crates/rubricator/src/generated/tex.bin"),
    include_bytes!("../../crates/rubricator/src/generated/markdown.bin"),
    include_bytes!("../../crates/rubricator/src/generated/ini.bin"),
    // Compressed after Bash's data (its base lexer).
    include_bytes!("../../crates/rubricator/src/generated/docker.bin"),
    // With gates that check only long matches.
    include_bytes!("../../crates/rubricator/src/generated/typescript.bin"),
];

static TEXTS: &[&str] = &[
    "",
    "x = \"a\\nb\" # c\n",
    "<a href='x'>{{ y }}</a>\n\t$ z: [1, 2]\n",
    "\\begin{x}\n```\nfoo <<EOF\n/* é */\n",
];

fuzz_target!(|input: &[u8]| {
    let Some((&mode, rest)) = input.split_first() else {
        return;
    };
    let bytes = if mode % 2 == 0 {
        rest.to_vec()
    } else {
        let mut data = DATA[usize::from(mode / 2) % DATA.len()].to_vec();
        for change in rest.chunks_exact(4) {
            let at = u32::from_le_bytes([change[0], change[1], change[2], 0]) as usize;
            let len = data.len();
            data[at % len] ^= change[3];
        }
        data
    };
    if let Ok(lexer) = LoadedLexer::from_bytes(&bytes) {
        for text in TEXTS {
            for (_, part) in lexer.highlight(text).iter() {
                std::hint::black_box(part);
            }
        }
    }
});
