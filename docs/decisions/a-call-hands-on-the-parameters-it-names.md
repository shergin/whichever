# A call hands on the parameters it names

Status: accepted, 2026-12-17. Serves rule 1 of the [vision](../vision.md),
what the output is, and rule 3, what earns a shape. It completes
[Under `*`, a method's body holds the enum's own
arms](under-star-a-methods-body-holds-the-enums-own-arms.md): an arm of the
enum's own may now read a parameter the payloads' method does not take.
Reopen if a surveyed enum's forwarding arms all hand on one value that is
no parameter and a method written in front without a mark does not serve
it, or if two surveyed projects write argument lists that differ by
variant in a pattern one list per variant would write.

## Context

An inherent method's mark describes the arm a hand writes,
`wrap(target.name(arguments))`, one part at a time: `with` is the wrap,
`via` the target, `call` the name. The arguments were the one part that
could not be said. Every forwarding arm was handed every parameter, in the
method's order, so an enum's method could not take more than its
payloads' method does.

An enum takes more when it answers some variants itself and needs
something for them the payloads have no use for. topos at `0c3ad47` has
it in `Op<Tensor<E>>::forward`, the engine's call per node. 24 variants
hold an operation whose `forward` takes the operands alone. Three are
sources, answered from the run's parameter and input slots, which are two
more parameters. Its blocks forward five other methods with
`#[dispatch(*)]`; `forward` stayed 24 arms written out, because under `*`
each arm handed on all three arguments and rustc answered every payload
with E0061.

What existed expressed it only as a second method: `forward` written by
hand, answering the sources and calling a marked `compute` for the rest,
which then needs arms for the sources that say `unreachable!()`. That is
two `match`es in the source, a wildcard arm and a panic no hand writes.
Whether the two become one dispatch is the optimizer's decision. It rests
on the second method being inlined into the first, which nothing in the
source shows. The suite's `wider` bench holds both outcomes beside the one
`match` ([benchmarks/README.md](../../benchmarks/README.md)): with both
methods inlined the composition compiles to one dispatch, and with the
second out of line it is a call with the second dispatch inside. topos's
own benchmark of its run loop had the composition slower until `compute`
was marked `#[inline(always)]` (#79).

Earlier surveys met nearby shapes and called them not dispatch, and they
stay so. rsipstack 0.8.5's `send` and `serve_loop` and uucore's
`FormatItem::write` hand each variant a different list. mindus 5.0.46's
`Block::io` and `Block::image` hand on `self.name`, a value that is no
parameter. In topos every forwarding arm is the same call, and what
differs is only which variants forward, which the record this one
completes already lets a method say.

## Decision

`call = name(a, b)` writes the call of every forwarding arm in full: the
method, and what it is handed after the receiver.
`#[dispatch(*, call = forward(operands))]` makes each arm
`inner.forward(operands)`. `call = name` keeps its meaning, the method
under another name handed every parameter in the method's order, and a
mark without `call` is that with the method's own name.

- An argument is a parameter of the marked method, by name. One list
  serves every forwarding arm of the method: that the arms are one call
  is what makes them forwarding.
- The list is the call's own, written as a hand writes it in an arm. It
  names parameters in any order, one of them more than once or not at
  all, and `call = name()` hands on nothing. rustc judges the call it
  makes: a wrong count is E0061, a wrong type E0308, a value moved twice
  E0382, each reported on the argument where the mark names it.
- A parameter the call does not name is the method's own. The arms the
  method writes itself under `*` read it, or its body for the variants it
  does not name, and it may be written as any pattern, since no arm needs
  a name for it. One that nothing reads is rustc's `unused_variables`, as
  in the hand's method; a sentence could not know of an arm that reads it
  under a `#[cfg]`.
- A struct's method takes the same option. A `Self` parameter the call
  names is the other value's field, as it is without the list, and one it
  leaves out is not looked at. A struct's function without a receiver
  takes it too, and a `Self` parameter the call names there is the
  sentence it was, since no value holds a field to hand on.
- The receiver is the call's receiver and is not listed. `self`, an
  expression and a name that is no parameter are one sentence each, on
  the argument. An expression's sentence names the composition that
  serves it: a method written without a mark computes the value and
  passes it to the marked one as a parameter, which costs one more call
  and no second `match`.
- Nothing else about the mark changes. Beside `field` or `value`, which
  make no call, `call` is the sentence it was. In a partial impl block
  `call` stays refused: a trait method has the trait's signature on both
  sides, so there is nothing to leave out. A generic method's call spells
  its generic arguments as before, decided by the method's whole
  signature.
- The arm that only keeps a `match` exhaustive beside a variant's own
  error reads every parameter, named by the call or not, so that the
  error stands alone in every build.

## Evidence

- topos at `0c3ad47`, `src/core/op/op.rs`: `forward` as the one marked
  method expands to the `match` topos wrote by hand, the 24 forwarding
  arms in the enum's order and then the three arms as written, and its
  tests pass over it (the probe of 2026-12-17).
- The `wider` bench: the attribute's method compiles to what the hand's
  does at 8 and at 32 variants (`benchmarks/scripts/codegen.py`), and the
  composition is there with its second method inlined and out of line,
  each checked against the hand before anything is timed. Its timings
  join `benchmarks/RESULTS.md` with the next run of the suite on an idle
  machine.
- The probes of 2026-12-17: an argument of the wrong type, one too many
  and a `String` handed on twice each get rustc's error on the argument
  in the attribute; a variant with two fields under `*` gets its sentence
  alone, with no lint about a parameter the call leaves out.
- `tests/expand/call_written_in_full.rs`; `tests/behaviour/`,
  `calls_written_in_full`; `tests/ui`, one case per sentence; the
  conformance matrix.

## Not chosen

- `args(..)`, a second option beside `call`. It takes two options to say
  one call, `call = compute, args(operands)`, a new word for the glossary,
  and a new sentence beside `field` and `value` where `call` has one
  already. The chosen form costs the name written twice where the
  payloads' method has the method's own.
- A selection of the parameters, kept in the method's order and each
  named once. It is two more sentences for what rustc judges already,
  and a list that is not the call: `inner.blend(color, color)` is an arm
  a hand writes.
- A mark on each parameter the call leaves out. It scatters one call
  over the signature, and the call's order and a repeat cannot be said.
- A list per variant. Arms that differ are not forwarding; no surveyed
  project writes them in a pattern, and the two that write them at all
  keep their hand-written method.
- An expression as an argument. It makes the attribute a place to write
  code, `self` in an arm of a `match self` borrows what the `match` holds
  under `&mut self`, and the composition above serves it. mindus's two
  methods are one-line forwarders on a struct, where the mark would save
  nothing.
- A sentence for a parameter nothing reads, or for one named twice: each
  is a rustc diagnostic a hand gets on the same token.
- Leaving the shape to the composition, as an example. It is not the
  hand's output, and what it compiles to is not the author's to say.
