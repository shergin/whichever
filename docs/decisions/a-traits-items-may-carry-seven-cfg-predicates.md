# A trait's items may carry seven `cfg` predicates

Status: accepted, 2026-12-09. Supersedes the limit of four predicates in
[A trait item's `cfg` is decided in the trait's crate](a-trait-items-cfg-is-decided-in-the-traits-crate.md);
the rest of that record stands. Serves rules 3 and 4 of the
[vision](../vision.md), a shape earns support when real code has it and a
limit is one sentence on the item. Reopen if a surveyed trait reaches seven
predicates, if a trait under seven is measured adding more than two seconds
to a build of its crate, or on that record's own condition, which would
make the carriers linear in the predicates.

## Context

The carrier macro is written once per combination of the distinct
predicates among the trait's items, so each predicate doubles the
definitions. The earlier record stopped at four, sixteen definitions,
without a measurement.

A surveyed trait of 105 methods, 90 of them provided, sits at four: two
features of its crate, `not(target_arch = "wasm32")`, and `test` on one
method. Its crate adds feature-gated methods to it as it grows. The next
predicate would fail the trait's own crate, and the error's two ways out,
combining predicates that are independent features or moving methods to a
trait of their own, change a public trait that other crates implement
(issue #69).

## Decision

A trait's items may carry seven distinct predicates, 128 definitions; the
eighth is reported, with the same sentence and the same ways out.
`cfg(test)` counts like any other predicate: the trait's crate may
dispatch the trait in its own tests, and there the carrier has to hold the
test-only items.

The cost is paid only by a trait that carries the predicates, and only in
its own crate: every definition but one is configured out there, so a
crate that dispatches the trait reads one. It is paid on every build of
that crate, incremental ones included, since a proc macro runs again each
time.

## Evidence

The surveyed trait's real signatures over stand-in types, with feature
predicates added to its methods and the limit raised in a copy of 0.10.1.
`cargo check` of the trait's crate, `CARGO_INCREMENTAL=0`, the median of
five runs with the crate's own source touched, Rust 1.97.0 on an Apple M1
Pro, 2026-12-09. Without the attribute the crate checks in 0.30 s.

| predicates | definitions | expansion | check | added |
| --- | --- | --- | --- | --- |
| 4 | 16 | 1.1 MB | 0.49 s | 0.19 s |
| 5 | 32 | 2.1 MB | 0.59 s | 0.29 s |
| 6 | 64 | 3.9 MB | 0.84 s | 0.54 s |
| 7 | 128 | 7.7 MB | 1.28 s | 0.98 s |
| 8 | 256 | 15.2 MB | 2.18 s | 1.88 s, and 116 MB more memory |

The cost grows with the trait's items as well: each definition holds the
items that exist under its combination.

`tests/ui/too_many_cfg_predicates.rs` holds the eighth predicate.

## Not chosen

- Five or six: one or two predicates more for a trait that already gains
  them as its crate grows, where seven costs a second at the size measured.
- Eight or more: two seconds and 15 MB of expansion at eight for the same
  trait, doubling after. A proc macro cannot warn on stable, so the error
  is the only signal an author gets before a build slows past that.
- Not counting `cfg(test)`: the trait's crate dispatching the trait in its
  own tests would then meet a carrier without the test-only items, and no
  answer for that was found. The higher limit leaves room without it.
- A budget on the expansion, definitions times items, instead of a count:
  an author cannot count it from the source, and the sentence would have
  to name a size.
- A gate per predicate: still unreachable by path from the trait's own
  crate, as the earlier record says.
