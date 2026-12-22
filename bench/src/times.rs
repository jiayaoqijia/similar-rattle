// Copyright 2026 The similar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `similar`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 24
    }
}

// A source file of `lines` lines, and a copy with about one line in `every` changed, dropped or added.
fn files(lines: usize, every: u64) -> (String, String) {
    let mut r = Random { state: 20261223 };
    let mut old = String::new();
    let mut new = String::new();
    for i in 0..lines {
        let line = format!("    let value_{} = compute({}, {});\n", i % 97, r.next() % 1000, i);
        old.push_str(&line);
        let pick = r.next() % every;
        if pick == 0 {
            new.push_str("    // changed\n");
        } else if pick == 1 {
            new.push_str(&line);
            new.push_str("    extra();\n");
        } else if pick != 2 {
            new.push_str(&line);
        }
    }
    (old, new)
}

fn numbers(len: usize, every: u64) -> (Vec<u32>, Vec<u32>) {
    let mut r = Random { state: 7 };
    let old: Vec<u32> = (0..len).map(|_| (r.next() % 50) as u32).collect();
    let mut new = Vec::new();
    for &x in &old {
        let pick = r.next() % every;
        if pick == 0 {
            new.push((r.next() % 50) as u32);
        } else if pick != 1 {
            new.push(x);
        }
    }
    (old, new)
}

const RUNS: usize = 15;

fn report(name: &str, best: u64) {
    println!("{:<34} {:>12} ns", name, best);
}

fn timed<F: FnMut() -> usize>(name: &str, mut f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(f());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best);
}

pub fn all() {
    let (old, new) = numbers(2000, 20);
    timed("slices, 2,000 numbers, 5% changed", || crate::slices(black_box(&old), black_box(&new)));
    let (old, new) = files(2000, 30);
    timed("lines, 2,000 lines, 3% changed", || crate::text(0, black_box(&old), black_box(&new)).0);
    let (old, new) = files(200, 10);
    timed("words, 200 lines, 10% changed", || crate::text(1, black_box(&old), black_box(&new)).0);
    let (old, new) = files(40, 10);
    timed("chars, 40 lines, 10% changed", || crate::text(2, black_box(&old), black_box(&new)).0);
    let (old, new) = files(2000, 30);
    timed("unified, 2,000 lines, 3% changed", || crate::unified(black_box(&old), black_box(&new)));
}
