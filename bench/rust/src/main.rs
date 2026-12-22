// Copyright 2026 The similar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use similar::{capture_diff_slices, udiff::unified_diff, Algorithm, TextDiff};

pub(crate) fn slices(old: &[u32], new: &[u32]) -> usize {
    capture_diff_slices(Algorithm::RawMyers, old, new).len()
}

pub(crate) fn text(unit: u8, old: &str, new: &str) -> (usize, u32) {
    let mut config = TextDiff::configure();
    config.algorithm(Algorithm::RawMyers);
    let diff = match unit {
        0 => config.diff_lines(old, new),
        1 => config.diff_words(old, new),
        _ => config.diff_chars(old, new),
    };
    (diff.ops().len(), diff.ratio().to_bits())
}

pub(crate) fn unified(old: &str, new: &str) -> usize {
    unified_diff(Algorithm::RawMyers, old, new, 3, Some(("a", "b"))).len()
}

fn main() {
    times::all();
}
