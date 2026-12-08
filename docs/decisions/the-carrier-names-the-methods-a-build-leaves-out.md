# The carrier names the methods a build leaves out

Status: accepted, 2026-12-07. Supersedes the answer of
[A mark for no method is a sentence](a-mark-for-no-method-is-a-sentence.md)
for a method the trait compiles out, on the evidence that record asked
for, and takes the direction
[An option names an item of every build](an-option-names-an-item-of-every-build.md)
did not choose. Serves rules 1 and 3 of the [vision](../vision.md), the
output is the hand's and a shape earns support when real code has it.
Reopen if a surveyed project needs the same for an associated type or
const, which the segment does not name.

## Context

A trait item's `#[cfg]` is decided in the trait's crate, so the trait a
block reads holds the items of this build
([the record](a-trait-items-cfg-is-decided-in-the-traits-crate.md)), and
a name a block gives for a method the trait compiles out could not be told
from a misspelling. The record above reported such a mark, with the way
around: the mark under the method's own `#[cfg]`. It was to be reopened
by a surveyed project that marks a method another crate's trait has under
a feature and cannot write the mark that way.

The survey that asked for the mark's check had the case. A wrapper struct
implements five traits of two other crates; one of them has 18 methods
under a `cfg` of its own crate, 13 under one feature, 3 under another and
2 under `not(target_arch = "wasm32")`. The wrapper keeps some of them at
the trait's default and, with the list of issue #49, names the ones it
forwards. A `#[cfg]` on the wrapper's side fails twice:

- A name in an attribute's list cannot carry one.
- A mark can, under a feature of the wrapper's crate that turns the trait
  crate's feature on. Features are unified over the build: when another
  crate turns on the trait crate's feature alone, the trait has the method
  and the mark is compiled out. The method is then forwarded, where the
  wrapper kept the default, or reported as missing under the list. A
  hand-written impl builds there when the method is provided.

## Decision

The carrier names the methods each of its definitions leaves out, in a
segment, `absent { .. }`, which it always writes. A mark or a listed name
for such a method is right, has nothing to apply to in that build, and is
passed over without a word. A name that is neither a method of this build
nor one the carrier leaves out is in no build of the trait, and is the
sentence.

A carrier written before the segment, in a trait crate built with an older
`whichever`, says nothing of what it leaves out. There the earlier answer
holds: such a mark is the sentence, which names the `#[cfg]` on the mark
as the way around until the trait's crate is rebuilt.

What a mark under its own `#[cfg]` does is as it was: it is in the block
where the `#[cfg]` holds, and so is what there is to say about it.

## Evidence

- The probes of 2026-12-07, two crates and a feature of the trait's crate:
  a mark without a `#[cfg]` builds with the feature off, and keeps the
  method at the default with it on, with no edit to the wrapper.
- `smoke/mixed`: a reader older than the segment reads a carrier that has
  it, since a reader skips a tag it does not know.
- `tests/ui`, `tests/behaviour` and the conformance matrix, whose cells
  with a mark for a method that is `cfg-off` pass.

## Not chosen

- A `#[cfg]` on each mark, and a spelling for one on a list's entry. It is
  the earlier answer, and feature unification is what it cannot follow.
- The signatures of the methods left out, in place of their names. A name
  is enough to tell a misspelling, and the segment is frozen into every
  published trait crate.
- A new version of the prefix. A segment is only added, and an older
  reader skips it.
- The same for `mismatch` on the enum and for an override of an associated
  type or const. Their record stands by its own condition. The segment it
  turned down exists now, so reopening it for a method costs a check in
  the reader and no change to the carrier.
