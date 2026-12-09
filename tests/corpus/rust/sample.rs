//! A sample that tries the corners of Rust's syntax.
#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::fmt::{self, Display};

/// A doc comment with `code`.
#[derive(Debug, Clone, PartialEq)]
pub struct Point<T: Copy + Default = i32> {
    pub x: T,
    y: T,
}

pub enum Shape<'a> {
    Circle { r: f64 },
    Named(&'a str),
}

impl<T: Copy + Default + Display> Display for Point<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/* A block /* nested */ comment */
const MAX: u64 = 0xFFFF_FFFF;
static NAME: &str = "tab\t\"quoted\" \u{e9}";

async fn run<'a>(items: &'a [u8]) -> Result<usize, Box<dyn std::error::Error>> {
    let raw = r"C:\path";
    let hashes = r#"a "quoted" string"#;
    let more = br##"bytes "#" inside"##;
    let byte = b'x';
    let chars = ['a', '\n', '\'', '\u{1F600}'];
    let float = 1.5e-3_f32;
    let bin = 0b1010u8;
    let oct = 0o755;
    let mut map: HashMap<String, Vec<i32>> = HashMap::new();
    map.entry("k".to_owned()).or_default().push(-1);
    'outer: for (i, &b) in items.iter().enumerate() {
        match b {
            0..=9 if i % 2 == 0 => continue 'outer,
            b'a' | b'b' => break,
            _ => {}
        }
    }
    let closure = |x: i32| -> i32 { x * 2 };
    let r#type = closure(2) as usize;
    println!("{raw}{hashes}{more:?}{byte}{chars:?}{float}{bin}{oct}{type}", type = r#type);
    unreachable!()
}

macro_rules! square {
    ($e:expr) => {
        $e * $e
    };
}
