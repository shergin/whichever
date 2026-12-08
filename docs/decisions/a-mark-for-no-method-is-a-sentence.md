# A mark for no method is a sentence

Status: accepted, 2026-12-07. Its answer for a method the trait compiles
out, that the mark is reported unless it is under the method's `#[cfg]`,
was superseded the same day by
[The carrier names the methods a build leaves out](the-carrier-names-the-methods-a-build-leaves-out.md),
when the condition below was met; the rest stands. Serves rules 1 and 4 of
the [vision](../vision.md), the output is the hand's and a limit is one
sentence on the item. Reopen when a surveyed project marks, in a partial
impl block, a method that another crate's trait has under a feature of
that crate, and cannot write the mark the way the sentence names.

## Context

A marked method of a partial impl block is not written into the impl as it
stands. The impl is written from the trait's methods, each looked up in
the block, so a mark on a name the trait does not have was never read. It
compiled. `#[dispatch(default)] fn purge`, beside a trait whose method had
become `purge_all`, left a read-only wrapper passing the call on, and a
mark with a body lost the body. rustc refuses the same method written in
full, E0407, "not a member of trait", and a hand-written impl that leaves
a provided method out keeps the trait's default through the rename. Issue
#63 has the probes, and #64 the wrapper they were written for.

That much is a defect. One question under it had real alternatives. A
trait method under a `#[cfg]` that is off is not in the trait the block
reads ([the record](a-trait-items-cfg-is-decided-in-the-traits-crate.md)),
so a mark for it names nothing in that build, and nothing tells it from a
misspelling. Such a mark, written without a `#[cfg]` of its own, compiled
in both builds. Two directions: report it as a misspelling is, with the
way around; or let the carrier name the methods its combination leaves
out, so that only a name the trait never had is reported.

## Decision

The first. A mark names a method the trait has in the build the mark is
in. One that does not is one sentence on the method's name, with the
closest name where one is a typo away, and the impl is written without the
mark, so the sentence stands alone. The sentence follows the mark's own
`#[cfg]`, as every sentence about an item of a block does. A mark under
the trait method's `#[cfg]` is therefore in no build that lacks the
method, and the sentence names that way around where it has no closer
name to offer. It is what
[the page](../partial-impl-blocks.md#marks-under-cfg) already tells its
reader to write, and what a hand writes: rustc gives E0407 for an override
of a method the trait compiled out, with no word about `cfg`.

Over a restatement the trait is the list the restatement gives, which
cannot see the real trait's other methods. A mark for a method it does not
list is the same sentence in the list's words: under `#[dispatch(default)]`
the method is left to the default already, and a mark that forwards needs
the method listed.

## Evidence

- Issue #63: the probes of 2026-12-07 on 0.9.1 and on `main`, each a build
  without a warning. `#[dispatch(default)]` and `#[dispatch(*)]` on a
  stale name, a list of variants with a body and the enum's own arms under
  `*`, whose bodies were dropped, and `#[dispatch(*)]` over a restatement
  for a method it does not list, which was not forwarded.
- The same probes for the `cfg`: a mark without a `#[cfg]` for a method
  under a feature that is off built, the mark under the feature builds
  either way, and the hand's method without the `#[cfg]` is E0407.
- `tests/ui`, one case per form of the sentence; `tests/behaviour`,
  `marks_under_the_trait_methods_cfg`, the way around, which was the
  tested form before the sentence.
- The conformance matrix, whose cells with a mark for no method are
  limits answered by the sentence.

## Not chosen

- A segment of the carrier naming the methods a combination leaves out.
  [An option names an item of every build](an-option-names-an-item-of-every-build.md)
  turned it down for `mismatch`, as a change to a surface frozen into
  every published trait crate, and the way around is smaller here: a
  `#[cfg]` on the mark, where an option on the enum needed `cfg_attr`
  twice. It would loosen this check and never tighten it, so it can be
  added without breaking a build. What it would buy is one corner. A mark
  in another crate, for a method under a feature of the trait's crate,
  goes under a feature of its own crate that turns that one on, as a
  hand's override does. When a third crate turns on the trait crate's
  feature alone, the mark is compiled out and the method is forwarded. A
  wrapper that has to refuse such a method depends on the feature outright
  and writes the mark without a `#[cfg]`.
- A sentence only for a name a typo away from a method. The rename,
  `purge` to `purge_all`, is the case that changes what a wrapper does,
  and it is four edits.
- Accepting `#[dispatch(default)]` for any name over a restatement, since
  the real trait may have the method. A misspelt mark for a listed method
  would stay silent, and the restatement cannot tell the two apart.
- A line in `docs/limits.md` and no sentence. The forward stays silent
  where the hand's is one error.
