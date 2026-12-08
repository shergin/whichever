# A mark beside the written method is a sentence

Status: accepted, 2026-12-07. Completes
[A mark for no method is a sentence](a-mark-for-no-method-is-a-sentence.md)
with the other way a mark applies to nothing. Serves rules 1 and 4 of the
[vision](../vision.md), the output is the hand's and a limit is one
sentence on the item. Reopen when a surveyed project loses a
`#[dispatch(default)]` to a method written under a `#[cfg]` that overlaps
the mark's without being spelled the same, or if a macro becomes able to
decide a `cfg` predicate.

## Context

A partial impl block could hold a method written in full and a mark of
the same name. The impl is planned from the trait's methods, and an item
the block writes in every build has no plan, so the marks of its name were
not looked at: the written method stood, and the mark did nothing without
a word. Two methods of one name written in full are rustc's E0201,
"duplicate definitions". Issue #65 has the case.

A method written under one `#[cfg]` and marked under another is the form
the mark is for, one method per build, so the pairs to report had to be
chosen, and a macro cannot evaluate a predicate. The probes of 2026-12-07
found four behaviours:

- a method written without a `#[cfg]`, beside any mark: silent;
- a method written under a `#[cfg]`, beside `#[dispatch(default)]` under
  the same one: silent, since such a mark writes nothing;
- a method written under a `#[cfg]`, beside a mark that forwards under the
  same one: rustc's E0201 on the two, since the forwarded method is
  written next to the user's;
- a method written under a `#[cfg]` that is off, beside a mark without
  one: the mark applies, as the page says.

## Decision

Two pairs are one sentence on the mark's method name, under the mark's
own `#[cfg]`, with the impl written as before so that the sentence stands
alone:

- a mark of any kind, under a `#[cfg]` or not, beside a method written
  without a `#[cfg]`, which is the block's in every build;
- `#[dispatch(default)]` under the very `#[cfg]` a written method of its
  name is under, spelled the same.

A mark that forwards, beside a method written under a `#[cfg]`, is left to
rustc, whose E0201 names both definitions in exactly the builds that have
both.

## Evidence

- Issue #65: the probes above, on the branch of #67 and after the fix.
- `tests/ui`, one case per sentence, and one for the E0201 that stays
  rustc's; `tests/behaviour`, `conditional_methods_in_a_partial_block`,
  the pairs that are right and build.
- The conformance matrix, whose cells with a method written and marked
  are limits answered by the sentence.

## Not chosen

- Comparing predicates beyond their spelling, `unix` against
  `not(windows)`. A macro cannot decide them, and a guess either reports a
  block that is right or misses one that is not. What is left unseen is a
  `#[dispatch(default)]` under a predicate that overlaps the written
  method's without being spelled the same, and `docs/limits.md` has the
  line.
- A sentence in place of rustc's E0201 for a mark that forwards. rustc
  decides the overlap exactly, and the macro would have to leave the
  method out to keep its sentence alone.
- A line in `docs/limits.md` and no sentence. The silent pair is the one
  in which the block's reader believes the mark.
