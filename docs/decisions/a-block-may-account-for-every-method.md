# A block may account for every method

Status: accepted, 2026-12-07. Serves rules 1, 3 and 4 of the
[vision](../vision.md): the output is the hand's, a shape earns support
when real code has it, and a limit is one sentence on the item. Reopen if
a surveyed project needs the same check over associated types or consts,
or wants it without a list, on the enum's or the struct's own attribute.

## Context

A partial impl block holds what the enum or struct writes itself, and the
rest of the trait is forwarded. For a struct that wraps a target, a
decorator, that is a decision per method: a method the trait gains later
is forwarded as it is, without the wrapping, and nothing says so. The
block's file does not change, so it is not in a diff either. Issue #49 has
the case and #64 the second.

- A library with two decorators over a trait of 44 methods. A change that
  added one method wrapped it in the first decorator and forwarded it on
  purpose in the second. With a block in each, the second is right
  unedited and the first is wrong until someone looks.
- A wrapper over five traits of two other crates, about a hundred methods
  forwarded as they are. Its project wrote a CI gate that fails when a
  wrapper neither defines a method nor lists it as kept at the default.
  The traits gained 50 provided methods in 11 weeks, and for 2 of them a
  silent forward would have been wrong. The same project's other wrapper
  only passes calls on and wants the silence.

The hand's tool is `clippy::missing_trait_methods` on a hand-written impl,
and clippy never looks at an impl a macro wrote. The issue gave four
directions: a block that has to name every method, with a mark and a
signature for each plain forward; the same over names only; the trait's
method names as data for a test; and a paragraph in the docs.

## Decision

The second, with the first's form counted. A partial impl block's
attribute takes `forward(name, ..)`, the methods the block forwards as
they are. With it the block accounts for every method of the trait:

- Each method, required or provided, is written in the block, marked in
  it, or named in the list. `forward()` is the block that marks or writes
  them all.
- The methods it does not account for are one sentence on `forward`,
  naming all of them and the ways out.
- An entry is one sentence on its own name when it is given twice, when
  the block writes or marks that method without a `#[cfg]`, which leaves
  the entry no build, and when the trait has no such method, with the
  closest name where one is a typo away.
- A listed method that cannot be forwarded has its sentence on its name in
  the list, where the trait's own tokens may be another crate's.
- A method is accounted for by its name. An item under a `#[cfg]` accounts
  for it in every build, and an entry for a method the trait compiles out
  is passed over
  ([the record](the-carrier-names-the-methods-a-build-leaves-out.md)).
- With the list a block forwards what the list names and what it marks,
  and nothing else. In the builds an item under a `#[cfg]` leaves, a
  method the list names too is forwarded; one it does not name is left to
  the trait's default, as a hand-written impl has it there, and a required
  method has no body, which is one sentence in those builds.
- The impl is written either way, forwarding what the block does not hold,
  so each sentence stands alone.

Methods only, and an enum's block the same. Over a restatement the trait
is the list the restatement gives. Without the option a block is as it
was. On the enum's or the struct's own attribute the option is a sentence:
there is no block for it to speak of.

## Evidence

- Issue #49's decorator: adding `audit` to the trait fails the build with
  one sentence naming it, and listing, writing or marking it builds.
- The probes of 2026-12-07: each sentence alone; a listed method under a
  feature of the trait's crate builds with the feature on and off with no
  edit; a listed `self: Arc<Self>` method across crates is reported on its
  name.
- The second project's wrapper over the real signatures of its traits,
  with 76 names in one list, under `#[async_trait]`. With the trait
  crate's feature turned on alone, the methods the wrapper writes under
  its own feature were forwarded unwrapped by the first version of this
  record, which left those builds to the plain forwarding; they run the
  trait's default now, as they do in the wrapper's hand-written impl.
- `tests/ui`, one case per sentence; `tests/behaviour`; `smoke/`, the two
  crates and the feature; the conformance matrix.

## Not chosen

- A signature for every plain forward, a bare switch and marks. About a
  hundred signatures for the wrapper above, each free to drift from the
  trait's. It is still there for whoever wants it: `forward()` and marks.
- The method names as data. A new kind of public item, and the check
  moves from `cargo build` to a test the project has to write.
- The list the other way round, naming what is not forwarded. That is a
  block as it is today, and it is the one that cannot be asked about a
  method it has not heard of.
- Accounting per build, so that an item under a `#[cfg]` accounts for its
  method only where the `#[cfg]` holds. Features are unified across a
  build: another crate turning one on would make a method missing with no
  edit to the block, where a hand-written impl builds.
- Forwarding in the builds an item under a `#[cfg]` leaves, as a block
  without the option does. Under the list that forwards a method nobody
  named.
- A sentence per missing method. An upgrade of the trait's crate can add
  several at once.
- The check without the option. The wrapper that only passes calls on
  wants every new method forwarded, and it would break every block.
