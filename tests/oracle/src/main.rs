// Copyright 2026 The similar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `similar` 3.3.0, with `Algorithm::RawMyers`.
//!
//! A case is a line, with numbers in base 10 and texts as `x` and their bytes in hex. After the colon come the
//! answers. An operation is `0 old new len` (Equal), `1 old old_len new` (Delete), `2 old new new_len` (Insert) or
//! `3 old old_len new new_len` (Replace). The kinds are:
//!
//! - `s OLD NEW : OPS`, where a list is its length and its numbers: `capture_diff_slices` over `u32`s
//! - `t UNIT OLD NEW : PIECES_OLD PIECES_NEW OPS RATIO`, a text diff by lines (0), words (1) or characters (2), with
//!   the bits of the `f32` ratio
//! - `u CONTEXT HEADER OLD NEW : TEXT`, `unified_diff`, with the header `a`, `b` if HEADER is 1

use similar::{capture_diff_slices, udiff::unified_diff, Algorithm, DiffOp, TextDiff};
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn hex(out: &mut String, bytes: &[u8]) {
    out.push_str(" x");
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
}

fn ops_text(out: &mut String, ops: &[DiffOp]) {
    out.push_str(&format!(" {}", ops.len()));
    for op in ops {
        match *op {
            DiffOp::Equal { old_index, new_index, len } => out.push_str(&format!(" 0 {} {} {}", old_index, new_index, len)),
            DiffOp::Delete { old_index, old_len, new_index } => {
                out.push_str(&format!(" 1 {} {} {}", old_index, old_len, new_index))
            }
            DiffOp::Insert { old_index, new_index, new_len } => {
                out.push_str(&format!(" 2 {} {} {}", old_index, new_index, new_len))
            }
            DiffOp::Replace { old_index, old_len, new_index, new_len } => {
                out.push_str(&format!(" 3 {} {} {} {}", old_index, old_len, new_index, new_len))
            }
        }
    }
}

/// A list of numbers from an alphabet of `symbols`, mostly made by changing `base`.
fn sequence(r: &mut Random, base: &[u32], symbols: u64, max_len: u64) -> Vec<u32> {
    if base.is_empty() || r.below(4) == 0 {
        let len = r.below(max_len + 1);
        return (0..len).map(|_| r.below(symbols) as u32).collect();
    }
    let mut out = Vec::new();
    for &x in base {
        match r.below(10) {
            0 => {}
            1 => {
                out.push(r.below(symbols) as u32);
                out.push(x);
            }
            2 => out.push(r.below(symbols) as u32),
            _ => out.push(x),
        }
    }
    out
}

const LINES: &[&str] = &["a", "b", "c", "fn main() {", "}", "", "    x += 1;", "let y = 2;", "é中", "🙂 done"];
const ENDINGS: &[&str] = &["\n", "\n", "\n", "\r\n", "\r", ""];
const WORDS: &[&str] = &["the", "cat", "sat", "on", "mat", "naïve", "日本", "a", "b", "x1"];
const SPACES: &[&str] = &[" ", " ", "  ", "\t", "\n", "\u{a0}", "\u{3000}", "\u{2009}", "\u{85}", " \r\n"];
const CHARS: &[&str] = &["a", "b", "c", "a", "b", "é", "中", "🙂", " ", "\n"];

fn text(r: &mut Random, unit: u64, max: u64) -> String {
    let count = r.below(max + 1);
    let mut s = String::new();
    for i in 0..count {
        match unit {
            0 => {
                s.push_str(LINES[r.below(LINES.len() as u64) as usize]);
                let ending = if i + 1 == count { ENDINGS[r.below(6) as usize] } else { ENDINGS[r.below(5) as usize] };
                s.push_str(ending);
            }
            1 => {
                s.push_str(WORDS[r.below(WORDS.len() as u64) as usize]);
                if r.below(5) != 0 {
                    s.push_str(SPACES[r.below(SPACES.len() as u64) as usize]);
                }
            }
            _ => s.push_str(CHARS[r.below(CHARS.len() as u64) as usize]),
        }
    }
    s
}

/// Changes a text a little, by its own pieces.
fn edited(r: &mut Random, base: &str, unit: u64, max: u64) -> String {
    if r.below(4) == 0 {
        return text(r, unit, max);
    }
    let pieces: Vec<&str> = match unit {
        0 => base.split_inclusive('\n').collect(),
        1 => base.split_inclusive(' ').collect(),
        _ => base.split("").filter(|p| !p.is_empty()).collect(),
    };
    let mut s = String::new();
    for p in pieces {
        match r.below(8) {
            0 => {}
            1 => {
                s.push_str(&text(r, unit, 2));
                s.push_str(p);
            }
            2 => s.push_str(&text(r, unit, 1)),
            _ => s.push_str(p),
        }
    }
    s
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let count: u64 = std::env::args().nth(2).map(|c| c.parse().unwrap()).unwrap_or(20000);
    let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut r = Random { state: 7 };
    for case in 0..count {
        let mut line = String::new();
        match case % 3 {
            0 => {
                let (symbols, max) = match r.below(4) {
                    0 => (2, 12),
                    1 => (4, 40),
                    2 => (10, 90),
                    _ => (30, 300),
                };
                let old = sequence(&mut r, &[], symbols, max);
                let mut new = sequence(&mut r, &old, symbols, max);
                // Now and then a small side against a large one, where `RawMyers` finds an exact script
                if r.below(8) == 0 {
                    let small: Vec<u32> = (0..1 + r.below(64)).map(|_| r.below(symbols) as u32).collect();
                    let large: Vec<u32> = (0..512 + r.below(300)).map(|_| r.below(symbols) as u32).collect();
                    let (a, b) = if r.below(2) == 0 { (small, large) } else { (large, small) };
                    line.push('s');
                    for list in [&a, &b] {
                        line.push_str(&format!(" {}", list.len()));
                        for x in list.iter() {
                            line.push_str(&format!(" {}", x));
                        }
                    }
                    line.push_str(" :");
                    ops_text(&mut line, &capture_diff_slices(Algorithm::RawMyers, &a, &b));
                    line.push('\n');
                    file.write_all(line.as_bytes()).unwrap();
                    continue;
                }
                // Now and then a shift at the front and a long tail, where the front anchor of `RawMyers` acts
                if r.below(6) == 0 && old.len() > 96 {
                    let mut shifted: Vec<u32> = (0..r.below(5)).map(|_| r.below(symbols) as u32).collect();
                    shifted.extend_from_slice(&old);
                    let tail = old.len() as u64 + r.below(50);
                    shifted.extend((0..tail).map(|_| r.below(symbols) as u32));
                    if r.below(2) == 0 {
                        new = shifted;
                    } else {
                        new = old.clone();
                        let old_shifted = shifted;
                        line.push('s');
                        for list in [&old_shifted, &new] {
                            line.push_str(&format!(" {}", list.len()));
                            for x in list.iter() {
                                line.push_str(&format!(" {}", x));
                            }
                        }
                        line.push_str(" :");
                        ops_text(&mut line, &capture_diff_slices(Algorithm::RawMyers, &old_shifted, &new));
                        line.push('\n');
                        file.write_all(line.as_bytes()).unwrap();
                        continue;
                    }
                }
                line.push('s');
                for list in [&old, &new] {
                    line.push_str(&format!(" {}", list.len()));
                    for x in list.iter() {
                        line.push_str(&format!(" {}", x));
                    }
                }
                line.push_str(" :");
                ops_text(&mut line, &capture_diff_slices(Algorithm::RawMyers, &old, &new));
            }
            1 => {
                let unit = r.below(3);
                let max = [1, 4, 12, 40][r.below(4) as usize];
                let old = text(&mut r, unit, max);
                let new = edited(&mut r, &old, unit, max);
                let mut config = TextDiff::configure();
                config.algorithm(Algorithm::RawMyers);
                let diff = match unit {
                    0 => config.diff_lines(&old, &new),
                    1 => config.diff_words(&old, &new),
                    _ => config.diff_chars(&old, &new),
                };
                line.push_str(&format!("t {}", unit));
                hex(&mut line, old.as_bytes());
                hex(&mut line, new.as_bytes());
                line.push_str(&format!(" : {} {}", diff.old_len(), diff.new_len()));
                ops_text(&mut line, diff.ops());
                line.push_str(&format!(" {}", diff.ratio().to_bits()));
            }
            _ => {
                let max = [1, 4, 12, 40][r.below(4) as usize];
                let old = text(&mut r, 0, max);
                let new = edited(&mut r, &old, 0, max);
                let context = r.below(5) as usize;
                let header = r.below(2);
                let names = if header == 1 { Some(("a", "b")) } else { None };
                let out = unified_diff(Algorithm::RawMyers, &old, &new, context, names);
                line.push_str(&format!("u {} {}", context, header));
                hex(&mut line, old.as_bytes());
                hex(&mut line, new.as_bytes());
                line.push_str(" :");
                hex(&mut line, out.as_bytes());
            }
        }
        line.push('\n');
        file.write_all(line.as_bytes()).unwrap();
    }
}
