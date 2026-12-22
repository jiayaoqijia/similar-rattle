// Copyright 2026 The similar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use similar::{capture_diff_slices, diff_text, ratio, unified_diff, Algorithm, Unit};

pub(crate) fn slices(old: &[u32], new: &[u32]) -> usize {
    capture_diff_slices(Algorithm::RawMyers, old, new).len()
}

pub(crate) fn text(unit: u8, old: &str, new: &str) -> (usize, u32) {
    let unit = if unit == 0 { Unit::Lines } else if unit == 1 { Unit::Words } else { Unit::Chars };
    let diff = diff_text(unit, old, new);
    (diff.ops.len(), ratio(&diff).to_bits())
}

pub(crate) fn unified(old: &str, new: &str) -> usize {
    unified_diff(Algorithm::RawMyers, old, new, 3, Some(("a", "b"))).len()
}

fn main() {
    times::all();
}
