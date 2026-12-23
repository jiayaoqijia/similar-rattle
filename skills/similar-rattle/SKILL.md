---
name: similar-rattle
description: "Use similar-rattle, a proved text and sequence diff for Rattle. Use when Rattle code (.rt files) compares two texts or two lists, by lines, words or characters, needs a unified diff or a similarity ratio, when porting Rust code that uses the `similar` crate, or when a proof has to say that a diff gives back both sides."
license: GPL-3.0-only
---

# similar-rattle

Myers' diff over any list whose elements have `==`, and over texts cut into lines, words or characters. The contracts
are proved: the operations form a diff of the two lists, and taken in order they give back both of them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `similar-rattle`. If there is none, clone `https://github.com/jiayaoqijia/similar-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "similar_rattle")
   local_path_override(module_name = "similar_rattle", path = "../similar-rattle")
   ```

3. Add `"@similar_rattle//similar"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use similar::{all_changes, capture_diff_slices, diff_text, ratio, unified_diff, Algorithm, ChangeTag, DiffOp, Unit};

let ops = capture_diff_slices(Algorithm::RawMyers, &[1, 2, 3, 4], &[1, 3, 4, 5]);
// [Equal 0 0 1, Delete 1 1 1, Equal 2 1 2, Insert 4 3 1]

let diff = diff_text(Unit::Lines, "a\nb\nc\n", "a\nc\nd\n");     // also Unit::Words, Unit::Chars
for change in &all_changes(&diff) {
    // change.tag is ChangeTag::Equal, Delete or Insert, and change.value the line
}
let r = ratio(&diff);                                             // 2 × kept / (old + new), as an f32
let text = unified_diff(Algorithm::RawMyers, "a\nb\n", "a\nc\n", 3, Some(("old", "new")));
```

- **Only `Algorithm::RawMyers`.** The crate's default, `Algorithm::Myers`, adds heuristics and a deadline, and gives
  other scripts on large inputs. Patience, Hunt and LCS are missing.
- **A `TextDiff` has public fields** `old` and `new`, the pieces as `Vec<&str>`, and `ops`.
- **Lines keep their endings**: `\n`, `\r\n` or a lone `\r`. A last line without one gets the hint `\ No newline at end
  of file` in the unified format.
- **Words** are runs of white space and runs of anything else, with `char::is_whitespace`.
- There are no inline changes, no byte texts, no Unicode words or graphemes, no timeouts and no `DiffHook`. The README has
  the list.

## Prove with it

`Rattle.similar.specs` has the definitions.

| Word | Meaning |
|:--|:--|
| `Diff same old new ops` | The operations lead from place 0 of both lists to their ends, each from where the one before ended, and each `Equal` covers elements that `same` calls equal |
| `Run same old new o n o' n' ops` | The same, from places `o`, `n` to `o'`, `n'` |
| `from_old old ops`, `from_new new ops` | What the operations take from each side, in order |
| `flat pieces` | The pieces of a text, joined |

| After | The fact is |
|:--|:--|
| `capture_diff_slices(alg, old, new)` | `known.capture_diff_slices.ensures.value : specs.Diff T-PartialEq.eq old.now new.now result` |
| `tokenize_lines(text)` and the others | `.ensures.rebuilds : specs.flat result ≡ text.now`, and `.ensures.nonempty` |
| `diff_text(unit, old, new)` | `.ensures.old_back : flat (from_old result.old result.ops) ≡ old.now`, and `new_back` |

The theorems `rebuilds_old` and `rebuilds_new` of `Rattle.similar.specs.Lemmas.Rebuild` turn a `Diff` into
`from_old old ops ≡ old` and `from_new new ops ≡ new`. `run_append` and `then_run` in `Rattle.similar.specs.Lemmas.Runs`
join two runs.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes several minutes on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
