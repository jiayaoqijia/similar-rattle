// Copyright 2026 The similar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use similar::{capture_diff_slices, diff_text, ratio, unified_diff, Algorithm, DiffOp, Unit};

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value.wrapping_mul(10).wrapping_add((data[i] - b'0') as u64);
        i += 1;
    }
    (value, i + 1)
}

fn nibble(b: u8) -> u8 {
    if b >= b'a' { b - b'a' + 10 } else { b - b'0' }
}

// The bytes written as `x` and hex at `from`, and where the next item starts.
fn bytes(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut i = from + 1;
    let mut out = Vec::new();
    while i + 1 < data.len() && data[i] != b' ' && data[i] != b'\n' {
        out.push(nibble(data[i]) * 16 + nibble(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

// The numbers from `from` to the end of the line, and where the next line starts.
fn rest_of_line(data: &[u8], from: usize) -> (Vec<u64>, usize) {
    let mut at = from;
    let mut out = Vec::new();
    while at < data.len() && data[at - 1] != b'\n' {
        let (x, next) = number(data, at);
        out.push(x);
        at = next;
    }
    (out, at)
}

fn push_ops(out: &mut Vec<u64>, ops: &[DiffOp]) {
    out.push(ops.len() as u64);
    for op in ops {
        match *op {
            DiffOp::Equal { old_index, new_index, len } => {
                out.push(0);
                out.push(old_index as u64);
                out.push(new_index as u64);
                out.push(len as u64);
            }
            DiffOp::Delete { old_index, old_len, new_index } => {
                out.push(1);
                out.push(old_index as u64);
                out.push(old_len as u64);
                out.push(new_index as u64);
            }
            DiffOp::Insert { old_index, new_index, new_len } => {
                out.push(2);
                out.push(old_index as u64);
                out.push(new_index as u64);
                out.push(new_len as u64);
            }
            DiffOp::Replace { old_index, old_len, new_index, new_len } => {
                out.push(3);
                out.push(old_index as u64);
                out.push(old_len as u64);
                out.push(new_index as u64);
                out.push(new_len as u64);
            }
        }
    }
}

// Checks one line, from `from`; gives whether it agrees and where the next line starts.
fn check(data: &[u8], from: usize) -> (bool, usize) {
    let kind = data[from];
    let mut at = from + 2;
    if kind == b's' {
        let mut lists: Vec<Vec<u32>> = Vec::new();
        for _ in 0..2 {
            let (len, next) = number(data, at);
            at = next;
            let mut list = Vec::new();
            for _ in 0..len {
                let (x, next) = number(data, at);
                at = next;
                list.push(x as u32);
            }
            lists.push(list);
        }
        at += 2;
        let mut got = Vec::new();
        push_ops(&mut got, &capture_diff_slices(Algorithm::RawMyers, &lists[0], &lists[1]));
        let (expected, next) = rest_of_line(data, at);
        return (got == expected, next);
    }
    if kind == b't' {
        let (unit, next) = number(data, at);
        let (old, next) = bytes(data, next);
        let (new, next) = bytes(data, next);
        at = next + 2;
        let old = String::from_utf8(old).unwrap();
        let new = String::from_utf8(new).unwrap();
        let unit = if unit == 0 { Unit::Lines } else if unit == 1 { Unit::Words } else { Unit::Chars };
        let diff = diff_text(unit, &old, &new);
        let mut got = Vec::new();
        got.push(diff.old.len() as u64);
        got.push(diff.new.len() as u64);
        push_ops(&mut got, &diff.ops);
        got.push(ratio(&diff).to_bits() as u64);
        let (expected, next) = rest_of_line(data, at);
        return (got == expected, next);
    }
    let (context, next) = number(data, at);
    let (header, next) = number(data, next);
    let (old, next) = bytes(data, next);
    let (new, next) = bytes(data, next);
    let (expected, next) = bytes(data, next + 2);
    let old = String::from_utf8(old).unwrap();
    let new = String::from_utf8(new).unwrap();
    let names = if header == 1 { Some(("a", "b")) } else { None };
    let got = unified_diff(Algorithm::RawMyers, &old, &new, context as usize, names);
    (got.as_bytes() == &expected[..] && data[next - 1] == b'\n', next)
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let (same, _) = check(&data, from);
        let mut end = from;
        while data[end] != b'\n' {
            end += 1;
        }
        if same {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, of kind {}", line, data[from] as char);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
