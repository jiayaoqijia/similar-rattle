# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `similar`

By Armin Ronacher, Pierre-Étienne Meunier, Brandon Williams and the crate's other authors, under the
[Apache 2.0](licenses/similar/LICENSE) license. The crate has no NOTICE file.

| Files | Follow |
|:--|:--|
| `similar/src/myers.rt` | `src/algorithms/myers.rs` of version 3.3.0: the common prefix and suffix, the middle snake in both directions and the halving, as `Algorithm::RawMyers` runs them |
| `similar/src/compact.rt` | `src/algorithms/compact.rs`: how deletions and insertions are moved up and down, and joined |
| `similar/src/replace.rt` | `src/algorithms/replace.rs`: how a deletion next to an insertion becomes a replacement |
| `similar/src/tokens.rt` | `src/text/abstraction.rs`: where a line, a word and a character end |
| `similar/src/output.rt` | `src/common.rs`, `src/iter.rs` and `src/udiff.rs`: the ratio, the groups with context, the order of changes and the unified format |

The file headers say GPL-3.0-only, which covers what is new in them. The parts that follow the crate stay under its
Apache 2.0 license as well, and are marked as changed by this list.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
