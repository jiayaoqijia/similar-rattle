# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`capture_diff_slices` gives a diff**, for every two lists and every element type with `==`. Read in order, the
operations start at place 0 of both lists and end at the end of both. Each one starts where the one before ended, stays
inside both lists, and an `Equal` covers only places where the old and the new element are equal by `==`. The
definition is `Diff` in [`similar/specs/Scripts.antt`](similar/specs/Scripts.antt).

**Every diff rebuilds both lists.** What the operations take from the old list, one after the other, is the old list,
and the same for the new list. The theorems are `rebuilds_old` and `rebuilds_new` in
[`similar/lemmas/Rebuild.antt`](similar/lemmas/Rebuild.antt), over the definitions `from_old` and `from_new` of
[`similar/specs/Text.antt`](similar/specs/Text.antt).

**Texts rebuild from their pieces.** `tokenize_lines`, `tokenize_words` and `tokenize_chars` cut a text into pieces
that, joined, are the text, and no piece is empty. `diff_text` puts the two together: the old pieces that its
operations take, joined, are the old text, and the new ones the new text.

**All of it ends, and nothing panics or overflows**, for every input. The crate is total.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## How two parts are proved

The crate moves deletions and insertions up and down after Myers' algorithm has run, so that they line up with what a
reader expects, and it has an exact search for a small side against a large one. Neither has a proof of its own here.
Each result goes through a checker that is proved, `is_diff` and `checked_run`, and the program keeps the result only if
the checker accepts it. Otherwise it keeps what it had: the script before moving, or the halving of Myers' algorithm. In
the tests the checker accepted every result.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the operations the same as the crate's? | The vector test compares them all, and nothing is proved |
| Is the script the shortest one? | Nothing. Myers' algorithm finds a shortest one, but the moving and the shortcuts of `RawMyers` are not proved to keep it so |
| Are `group_diff_ops`, `all_changes` and `unified_diff` right? | They are tested against the crate, byte for byte, and proved not to panic |
| Is `ratio` right? | It is computed with whole numbers and rounded as `f32` division does, and tested against the crate bit for bit |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that. The halving recurses about log₂ of the number of changes deep |

## What the proofs rest on

- **The definitions** in [`similar/specs`](similar/specs): what a diff is, and what it takes from each side.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **The element type's `==`.** An `Equal` is proved to cover elements that `==` calls equal. If `==` is not an
  equivalence, that is all it means.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
