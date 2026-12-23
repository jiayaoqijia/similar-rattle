<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">similar-rattle</h1>

<p align="center">
  <strong>Diffs of texts and lists, with a proof that they give both sides back</strong>
  <br />
  The Rust crate <a href="https://github.com/mitsuhiko/similar"><code>similar</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20similar%203.3.0-60%2C000%20cases-blue" alt="tested against similar 3.3.0: 60,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/mitsuhiko/similar"><img src="https://img.shields.io/badge/port%20of-similar-dea584?logo=rust&amp;logoColor=white" alt="port of: similar" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Tested, but not proved:** that the operations are the same as the crate's, and no more than a change needs; where a
> text is cut into lines and words; `ratio`, `group_diff_ops`, `all_changes` and `unified_diff`. All of it is proved not
> to panic or overflow.
> **Limits:** `RawMyers` takes time in proportion to the length times the number of differences, so for two texts that
> have little in common it grows with the square of their length: two unlike lists of 8,192 items took 0.8 s. There is no
> deadline, so limit the size of what strangers send.
> **Missing:** every algorithm but `Algorithm::RawMyers`, deadlines, inline changes, byte texts, Unicode words and
> graphemes. The [whole list](#what-is-missing) is below.

A diff says which parts of an old text are kept, which go and which come in the new one. Tools that review, merge or
patch text rely on it, and a diff that drops a line, or calls two different lines equal, is hard to notice. Here it is
proved, for every input, that the operations cover both texts from start to end without a gap or an overlap, that each
part they call equal is equal, and that the parts they take from each side give that side back exactly.

```rust
use similar::{all_changes, capture_diff_slices, diff_text, ratio, unified_diff, Algorithm, ChangeTag, Unit};

let old = "fn main() {\n    let x = 1;\n    println!(\"{}\", x);\n}\n";
let new = "fn main() {\n    let x = 2;\n    let y = x + 1;\n    println!(\"{}\", y);\n}\n";
let diff = diff_text(Unit::Lines, old, new);
println!("{} old lines, {} new lines, {} operations", diff.old.len(), diff.new.len(), diff.ops.len());
// 4 old lines, 5 new lines, 3 operations
println!("ratio {}", ratio(&diff));                              // 0.44444445
print!("{}", unified_diff(Algorithm::RawMyers, old, new, 3, Some(("old.rs", "new.rs"))));
// --- old.rs
// +++ new.rs
// @@ -1,4 +1,5 @@
//  fn main() {
// -    let x = 1;
// ...

let ops = capture_diff_slices(Algorithm::RawMyers, &[1, 2, 3, 4], &[1, 3, 4, 5]);
// [Equal { old_index: 0, new_index: 0, len: 1 }, Delete { old_index: 1, old_len: 1, new_index: 1 },
//  Equal { old_index: 2, new_index: 1, len: 2 }, Insert { old_index: 4, new_index: 3, new_len: 1 }]
```

| Claim | Basis |
|:--|:--|
| `capture_diff_slices` gives a diff: the operations go from the start of both lists to their end, each from where the one before ended, and every `Equal` covers equal elements | **Proved**, for every input and every element type with `==` |
| The parts that the operations take from each side, in order, are that side | **Proved**, for every diff |
| Lines, words and characters, joined, give the text back, and none is empty | **Proved**, for every text |
| Nothing panics or overflows, and every call ends | **Proved**, for every input |
| It gives the same operations, ratios and unified diffs as the Rust crate with `RawMyers`, in 60,000 cases | **Tested** |
| A line diff of 2,000 lines takes 0.57 times as long as with the Rust crate, and a diff of 2,000 numbers 1.05 times | **Measured**, on one machine |

Rattle's standard library has no diff.

## Features

- **Any list**: `capture_diff_slices` diffs two slices of any type with `==`.
- **Texts by lines, words or characters**, with `\n`, `\r\n` and a lone `\r` as line endings, and Unicode white space
  between words.
- **The crate's script**: Myers' algorithm with its common prefix and suffix, its front anchor and its exact search for a
  small side, then the crate's moving of deletions and insertions and its joining into replacements.
- **Ratios, hunks with context, the changes one by one, and the unified format**, as the crate writes them.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [rustup](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so its compiler is built from source first. That takes four to six hours, needs 32 GiB of memory, and has to
be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/similar-rattle.git
cd similar-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/similar.txt 60000)
bazel run //tests/vector_test -- $PWD/tests/vectors/similar.txt
```

The first build took eleven minutes on a shared machine with 32 cores, most of it for the proofs of Rattle's standard
library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "similar_rattle")
local_path_override(module_name = "similar_rattle", path = "../similar-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@similar_rattle//similar",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in [`similar/specs`](similar/specs) of what a script of operations means. This is its core:

```
-- The `len` old elements from `o` are the same as the `len` new ones from `n`, place by place.
AgreeAt o n len = (i : ℕ) (x y : A) → i < len → get_elem? old (o + i) ≡ Some x → get_elem? new (n + i) ≡ Some y
                    → same x y ≡ true

-- One operation, which starts at old place `o` and new place `n`
Step o n (Equal old_index new_index len) =
    (old_index ≡ o) × (new_index ≡ n) × (o + len ≤ length old) × (n + len ≤ length new) × AgreeAt o n len
Step o n (Delete old_index old_len new_index) = (old_index ≡ o) × (new_index ≡ n) × (o + old_len ≤ length old)
...

-- Operations that lead from old place `o` and new place `n` to `o'` and `n'`, and a diff of the two lists
Run o n o' n' [] = (o ≡ o') × (n ≡ n')
Run o n o' n' (op ∷ rest) = Step o n op × Run (o + old_count op) (n + new_count op) o' n' rest
Diff ops = Run 0 0 (length old) (length new) ops

-- What the operations take from the old list, in order
from_old old [] = []
from_old old (op ∷ rest) = take (old_count op) (drop (old_start op) old) ++ from_old old rest
```

```mermaid
flowchart LR
    src["<b>similar/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>similar/specs</b><br/>what a diff is"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>similar/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Its contract |
|:--|:--|
| `capture_diff_slices(alg, old, new)` | `Diff T-PartialEq.eq old new result`: the operations are a diff of the two lists |
| `tokenize_lines`, `tokenize_words`, `tokenize_chars`, `tokenize` | `flat result ≡ text`, and no piece is empty |
| `diff_text(unit, old, new)` | `flat result.old ≡ old`, `flat result.new ≡ new`, `flat (from_old result.old result.ops) ≡ old` and `flat (from_new result.new result.ops) ≡ new` |

The theorems `rebuilds_old` and `rebuilds_new` in [`similar/lemmas/Rebuild.antt`](similar/lemmas/Rebuild.antt), which other crates import as
`Rattle.similar.specs.Lemmas.Rebuild`, say that
every diff, by whatever means it was found, gives back both lists: `from_old old ops ≡ old` and
`from_new new ops ≡ new`. Everything in the library ends, and nothing panics or overflows, for every input.

Two parts of the crate have no proof of their own: the moving of deletions and insertions, and the exact search for a
small side against a large one. Their results go through checkers that are proved, `is_diff` and `checked_run`, and are
kept only if a checker accepts them. Otherwise the program keeps what it had. In the tests every result was accepted.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`similar/src`](similar/src), and the definitions above.
- **The element type's `==`.** An `Equal` covers elements that it calls equal, which means more if it is an equivalence.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. That the script is a shortest one is not proved either. A program
can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,403 | 175 | 696 |

Most of the proofs are about runs of operations: that a run followed by a run is a run, that the joining into
replacements keeps a run, and the rebuilding theorem. Myers' halving needs no proof of where it splits: the split point
is checked when the program runs, and a part that would not shrink is written as one deletion and one insertion, as the
crate does when it runs out of time.

## Design

```mermaid
flowchart LR
    t["two texts"] --> tok["<b>tokenize</b><br/>lines, words or characters"]
    tok --> my["<b>Myers</b><br/>prefix, suffix, front anchor,<br/>small side, middle snake"]
    l["two lists"] --> my
    my --> cmp["<b>compact</b><br/>move deletions and insertions"]
    cmp --> chk{"<b>is_diff</b><br/>proved checker"}
    chk -- "accepts" --> rep["<b>replace</b><br/>join into replacements"]
    chk -- "refuses" --> keep["the script before moving"] --> rep
    rep --> ops["operations"]
    ops --> out["ratio, changes,<br/>hunks, unified diff"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class tok,my,cmp,rep step
    class ops done
```

**Myers' algorithm** finds the middle snake of a shortest path through the edit graph from both ends, and halves the
problem there. The crate's `RawMyers` first strips the common prefix and suffix, then looks for a long run of equal
elements a few places into the longer side (its front anchor), and, for a side of at most 64 elements against one of at
least 512, finds the longest common subsequence from a table. All three are here, in the crate's order.

**The texts** are not interned. The crate maps the pieces of large texts to numbers first, which doesn't change the
result. Here pieces are compared as text.

**The ratio** is computed with whole numbers and rounded as one `f32` division would round it, so no floating-point
operation has to be proved. Up to 2²⁴ pieces it is bit for bit the crate's value.

## API

| Part | Available |
|:--|:--|
| Lists | `capture_diff_slices`, with `Algorithm::RawMyers` |
| Operations | `DiffOp::{Equal, Delete, Insert, Replace}`, with the crate's fields; `op_ranges` |
| Texts | `diff_text` with `Unit::{Lines, Words, Chars}`, giving a `TextDiff` with `old`, `new` and `ops`; `tokenize`, `tokenize_lines`, `tokenize_words`, `tokenize_chars` |
| Reading a diff | `ratio`, `diff_ratio`, `quotient`, `group_diff_ops`, `all_changes`, `push_changes`, `Change` and `ChangeTag` |
| Output | `unified_diff(alg, old, new, context, header)` |

### What is missing

- Every other algorithm: `Myers`, the crate's default, which adds heuristics for large inputs; `Patience`; `Hunt`; and
  `Lcs`. `RawMyers` gives other scripts than `Myers` on some large inputs.
- Deadlines and timeouts, the `DiffHook` trait and its other hooks, and `capture_diff_deadline`.
- Inline changes within lines, `get_close_matches`, `TextDiffRemapper` and the `utils` module.
- Byte texts (`[u8]` with `bstr`), Unicode words and graphemes, `tokenize_lines_and_newlines`, whitespace modes, anchors
  and the indent heuristic.
- The configuration of the unified format beyond context and header: `missing_newline_hint(false)` and
  `newline_terminated`. The hint for a missing newline is always written.
- Iterators: `all_changes` gives a `Vec`, and `group_diff_ops` takes a slice.

## Use it with an AI model

[`skills/similar-rattle`](skills/similar-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/similar-rattle
/plugin install similar-rattle@similar-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/similar-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Diff the old and the new configuration file by lines, and prove that applying the operations to the old file gives
> the new one.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`similar/src`](similar/src) | The code, with its contracts |
| [`similar/specs`](similar/specs) | The definitions: what a diff is, and what it takes from each side |
| [`similar/proofs`](similar/proofs) | The proofs |
| [`similar/lemmas`](similar/lemmas) | The theorems that other crates may import, as `Rattle.similar.specs.Lemmas.NAME`: the rebuilding theorem and runs |
| [`example`](example) | A small program with contracts, one of them proved with the rebuilding theorem, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 60,000 cases, and compares each with what the Rust crate 3.3.0 gave with
`Algorithm::RawMyers`:

- 20,000 diffs of lists of numbers, from 2 to 30 symbols and mostly up to 300 elements, many of them made by changing
  the old list a little. Among them are shifts at the front with a long tail, where the front anchor acts, and a side of up to
  64 elements against one of 512 to 811, where the exact search acts. Each compares every operation.
- 20,000 text diffs by lines, words and characters, with `\n`, `\r\n` and a lone `\r`, a last line without an ending,
  white space such as tabs, U+00A0, U+2009 and U+3000, and characters of two, three and four bytes. Each compares the
  number of pieces on both sides, every operation and the bits of the ratio.
- 20,000 unified diffs with 0 to 4 lines of context, with and without a header, compared byte for byte.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Seventeen planted bugs: the build refused the fifteen in proved parts, and the tests found the other two</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and the
build refused each of them:

- the common prefix counts one element past the first that differs
- the common prefix compares each old element with the first new one
- an insertion after a deletion starts at the old start of the part
- a deletion is one element short
- the common suffix is written as equal from the start of the part
- a part that is not halved loses its new elements
- the front anchor's equal run is one longer
- the joining into replacements makes an equal run one longer
- the checker of moved scripts doesn't compare equal elements
- the checker of exact scripts doesn't compare equal elements
- a text loses its last piece
- a piece of text is cut one byte short
- the new text is cut from the old one

Each was read against its contract too, and breaks it. Two more were refused that take out a check, so that the moved
script and the exact script are kept without one. They do no harm while the unproved code is right, and they aren't
counted.

The build accepts two bugs in parts that no contract speaks of, and the vector test finds each: the exact search breaks
ties the other way (244 cases fail), and the hunk header gives the old range twice (11,529 fail).

</details>

## Benchmarks

One call, the best of 45 runs, and the lower the better. `Rust` is `similar` 3.3.0 with
`Algorithm::RawMyers`, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column
lets rustc assume it too. The texts are like source code: one line in 30 or in 10 is changed, dropped or added.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `capture_diff_slices`, 2,000 numbers, 5 % changed | 401 µs | 382 µs | **363 µs** |
| `diff_text` by lines, 2,000 lines, 3 % changed | **539 µs** | 937 µs | 846 µs |
| `diff_text` by words, 200 lines, 10 % changed | **665 µs** | 768 µs | 696 µs |
| `diff_text` by characters, 40 lines, 10 % changed | **439 µs** | 537 µs | 478 µs |
| `unified_diff`, 2,000 lines, 3 % changed | **625 µs** | 1.05 ms | 928 µs |

This was a shared cloud machine with 32 cores, which others were using at the time, so small differences mean little.
Why the text diffs are faster here was not looked into; the crate interns the pieces of large texts first, and this
port doesn't. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is the diff the shortest one?

Myers' algorithm finds a shortest script, and the tests show the same scripts as the crate. That they are shortest is
not proved. What is proved is that they are diffs, and that they give back both sides.

### Why only `RawMyers`?

It is the crate's Myers' algorithm without the heuristics that trade the length of the script for time. Those are the
next part to port.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `similar` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //similar:similar.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/similar-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

similar-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The algorithms, the interface and the output follow [`similar`](https://github.com/mitsuhiko/similar) by Armin Ronacher,
Pierre-Étienne Meunier, Brandon Williams and others, which is under the [Apache 2.0](licenses/similar/LICENSE) license.
Myers' algorithm is from Eugene W. Myers, "An O(ND) Difference Algorithm and Its Variations", Algorithmica 1, 1986.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
