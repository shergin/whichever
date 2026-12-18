# The conformance matrix

The tests of the facade pin points: one behaviour module per capability,
one golden per expansion worth reading, one compile-fail case per sentence.
The defects the surveys found sat between those points, where two or three
features meet. The conformance matrix tests the space between them. It
holds a model of what the attributes support, generates one small program
per combination of features, and judges every program by checks that need
no expectation written by hand.

This crate is never published and nothing in the facade depends on it.

## The words

- An **axis** is one feature with its values: the receiver of a method, its
  return type, how a variant reaches its target. The first value of an axis
  is its neutral value.
- A **cell** is one value per axis. Its **id** spells the axes whose value
  is not neutral, as `name=word` pairs in axis order, such as
  `s0=deref-box recv=box ret=self`; the neutral cell is `base`. An axis
  added later is neutral in every id written before it, so an id stays
  valid.
- The **verdict** is what the model says a cell is. A cell passes; or it is
  a limit answered by named sentences; or it is rejected, a forwarding no
  hand can write in Rust and no sentence covers, where the hand gets a
  named rustc error; or it is not Rust at all, which is malformed. A cell
  the model cannot write yet is unmodelled, and one whose axes that do not
  matter are not neutral is non-canonical; neither is ever run.
- The **outcome** is what a run observed for a cell. A cell whose outcome is
  not what its verdict allows has **diverged**.
- A **suite** is a selection of cells. A zone is the full product of a few
  axes. An array is a covering array within one class of verdict: every
  combination of values of any three axes among the passing cells, or of
  any two among the limits of one sentence and among the rejected cells,
  meets in some cell, the zones' and pinned cells counted. The pinned cells
  and the known divergences are suites of their own.

`cargo run -p whichever-conformance --release -- axes` lists the axes and
their values.

## What a cell holds

A cell is one source file. Its header names the cell and its verdict. A
passing cell holds:

1. The trait, `Probe`, with `#[whichever::dispatchable]`: the method under
   test, `m`, and a control method, `base`, that every subject forwards.
2. The payloads `P0`, `P1` and `P2`, whose answers say which payload gave them,
   from which state and for which arguments; a method taking `&mut self`
   changes the state, and one answering `()`, which shows nothing, notes
   the number its answer would be made from in a `core::cell::Cell` of the
   support module, which the law reads back after the call. Each payload
   also has an inherent method named `m` that answers a poison value, so
   an arm that calls it instead of the trait's method shows in the law.
3. The subject, `E`, spelled with `#[whichever::dispatch(..)]`.
4. `mod hand`, the same enum with the forwarding a careful hand writes, as
   `docs/what-is-generated.md` and the goldens show it. The hand is written
   from the documents and from Rust's semantics, never from the macro
   crate's sources: a model that mirrors the implementation agrees with its
   defects.
5. `mod law`, two tests with one body, `subject` against `E` and `hand`
   against `hand::E`. For every variant and argument, the method called on
   the subject answers what it answers on a twin of the payload, converted
   as the return type asks, and leaves the payload in the twin's state.

A limit cell holds the trait, the payloads, the subject and a probe that
calls `base` through the trait, so a withheld impl or a cascade shows as an
error of its own. A rejected cell holds the subject and the hand and no
law; it agrees when the hand fails with the named error and the subject
fails with the same code and with nothing the hand does not get: a
sentence, which no rejected cell predicts, or an error of a code the hand
does not get, a cascade, diverges, and so does an error of the subject on
an attribute, which
`macros/ARCHITECTURE.md` 3.8 calls a defect. A malformed cell holds the
trait and the payloads.

The `callee` and `lift` axes are an inherent method's: whether the arm
calls the payload's method, of the same name or another, or reads the
target or a field of it, and what `with` wraps the result in. Under
`borrowing` the payload's method of the same name takes `&self` where the
inherent method takes `self` by value, the one receiver under which it
differs from `method`, so the arm, `(*inner).m(x)`, borrows the target
behind whatever pointer holds it; its answer for the subject's own
lifetime, `lent`, is the place the payload's own call answers, over a first
variant holding `&'a P0`, and a borrow of a target the arm owns and drops
is rustc's E0515 for the hand as well. Under `method` a payload's method
that takes `self` moves its target out from behind a pointer that does not
own it, rustc's E0507 for the hand's arm too. An inherent
method's `Self` argument is the enum, handed over as it is, which the
payload's method takes as any implementor of the trait and whose control
method its answer reads, so the law calls it with the argument holding the
same variant and the next: an arm that handed over a payload instead shows
there. On a struct it is the other value's field. Under `value` the two variants hold one payload
type, each reaching it as its target kind does. `with = Into::into` names
the enum in the return type and rebuilds it through the `From` impls the
attribute writes, which the hand writes for its own enum. The function
lifts, `support::by_ref` and `support::by_value`, declare their own
`u64`, so their arms rewrap and await nothing and the function is handed
the payload's answer as it is; a lift that does not take what its call
answers is a rejected cell, refused as the hand's call of it is.

Two more values of `callee` write the call in full, `call = m(..)`
(`docs/decisions/a-call-hands-on-the-parameters-it-names.md`), and the
method takes `spare: u64` after `x`. Under `listed` the mark is `call =
m(x)`, or `call = m(other, x)` beside a `Self` argument, and the payloads'
method takes no `spare`: it is the method's own, which its body for the
rest and its arms under `*` read. Under `reordered` the mark names every
parameter in the reverse of the method's order, `call = m(spare, x)` or
`call = m(spare, x, other)`, and the payloads' method declares them so.
The code that reads `spare`, the method's own or a payload's, keeps it in
`support`; the law hands over a `spare` no sample of `x` equals and reads
back after each call what was kept: that number where the method's own
code answered or the call hands it on, and nothing where the call leaves
it out. An arm that hands on every parameter, or the method's order, shows
there or as rustc's E0061. On a struct a `Self` the call names is the other
value's field, as without the list. A `spare` nothing reads in this build
is rustc's `unused_variables` for the hand as well, the user's own unused
argument, and the cell is unmodelled unless a sentence about the method
stands beside it. A call that names nothing or a parameter twice, a
parameter written as a pattern, a function without a receiver, an argument
rustc refuses, whose error is on the mark, and the three sentences of the
list, a name that is no parameter, `self` and an expression, are
`tests/ui`'s and the behaviour tests': like a mark that does not parse,
they judge the mark's own tokens, which the model writes only as a list of
its parameters.

The `item` axis is the attributes on the trait's method: a `#[cfg]` that
holds or does not, `#[deprecated]`, an `#[allow]` of a lint its signature
trips, and its own `#[inline(..)]`, which on a required method is its
forwarders' alone, the trait as emitted holding none for rustc to warn of;
and `sized`, the bound `where Self: Sized`, which a trait object does not
meet. Every impl that repeats the signature, a block's mark on `m`
included, repeats the bound and carries the method's `#[cfg]` and its
`#[allow]`, as a hand writes them. A method
under a `#[cfg]` that does not hold exists in no build: its sentences and
rejections are dropped, the hand writes none of it, and the law checks the
control method alone. On an inherent path the method is the block's, and
of these attributes only its `#[cfg]` is modelled, on the block's method
and the hand's: a method the block cannot forward is reported under it, so
a build that compiles the method out reports nothing, its sentence about
the method itself included. The sentences an inherent method gets for a
signature the model does not write, no receiver, a mark that does not
parse or a second mark, are not modelled; `tests/ui` and the behaviour
tests hold them, under a `#[cfg]` and without.

A boxed future is spelled as `#[async_trait]` writes it, as the golden
`boxed_futures` does: `Pin<Box<dyn Future<Output = T> + Send +
'async_trait>>`, the receiver's reference named `'life0` and a `Self`
argument's `'life1`, each bound to outlive the future, as are `Self` and
the method's type parameters, a parameter the converting block holds
declared `Send`.

Four values of `s0`, `struct`, `struct-marked`, `struct-named` and
`struct-marked-last`, make the subject a struct: one field, which the hand
matches with no rest pattern, a field marked `#[dispatch]` beside a label,
one named field, or a tuple struct whose marked field is the last of two,
`E(u64, #[dispatch] P0)`, which the hand matches as `E(_, inner)`. One
named field is the one the hand rebuilds by its braces and
which a `Self` under an `Option` or a `Result` cannot be rebuilt into. A struct
has no second variant, so `s1` stays `none`, and its one arm hands a
return-position `impl Trait` or a future over as it is, as
`docs/structs.md` says. A sentence about a struct speaks of the struct and
its field, never of an enum or a variant, and the wording checks it where
the model reaches one: a body beside a method forwarded to the struct's
field. A struct takes what its field's type has
(`docs/structs.md`, "Functions and generic associated types"): a generic
associated type no block declares, `type Item<'v> = <P0 as
Probe>::Item<'v> where Self: 'v;`, whose loan the arm hands over as it
is, and a method without a receiver, which the `agree` value `function`
writes. A struct's sentences the model does not reach stay with
`tests/ui`: a field reached through a route, which no struct value takes,
so none leaves an associated type to supply; an inherent method without a
receiver, which the `recv` axis does not write; and a method that names
the field it forwards to, which the paths write only to name another field
or two of them, below.

Two values of `path`, `inherent-fields` and `block-fields`, mark the
method on an inherent block or in a partial block `#[dispatch(held,
label)]`, over the struct whose `held` is marked beside a label: a struct
holds every field in every value, so it forwards a method to one, and the
second field named is the method's sentence, on the mark. They are limit
cells of that struct alone.

Two more values of `s0` make the subject a struct whose field names the
trait, `E { #[dispatch] label: u64, #[dispatch(Probe)] held: P0 }`, as
`docs/decisions/a-fields-trait-may-be-a-partial-blocks.md` has it: a field
names the traits it is the target of, whichever home implements them, the
struct's attribute or a partial block, and names each as that home spells
it. Under `struct-trait` the trait goes to `held` from either home, and the
bare `label`, a `u64` that implements nothing, is where it would go
otherwise, so a trait sent there is rustc's error; under a block's method
that names its field, `block-some`, the method names `label`, which is told
where the trait goes. Under `struct-trait-spelt` the home spells the trait
`spelt::Probe`, through a module of the cell that re-exports it, one name
spelled two ways, which is the home's sentence, on
the field for the attribute and on the header for a block. It stands
alone at both homes: the impl is written for the field that was meant, so
the probe through the trait resolves, where an impl for the bare `u64`
would be rustc's E0277 and a withheld one the probe's error. Under
`struct-trait-self` the field and the home both spell the trait
`self::Probe`, a path that begins with a keyword, one spelling, which
passes as `struct-trait` does. Every other trait would go to the
bare field, so a second trait, the inherent paths, whose `*` is the bare
field, generics, whose arguments the field would repeat, and the
conversions stay the plain struct's. A route keyed by another field, and a
trait spelled with and without its generic arguments, are `tests/ui`'s.

The `s0` value `struct-trait-typo` is that struct whose field names the
trait with a typo, `#[dispatch(Prob)]`, where the home spells `Probe`: the
home finds no field of its spelling and a field's trait one edit from it
that the struct's attribute does not name, and asks on the field's mark
whether `Probe` was meant, at either home. The impl is written for the
field, as for `struct-trait-spelt`, so the probe through the trait
resolves (`docs/decisions/a-typo-in-a-fields-trait-is-a-sentence.md`). A
block's trait one edit from the bare field's, the limit, and its way
around, `self::` in front, are `tests/ui`'s and the behaviour tests'.

The `s0` value `struct-unmarked` is that struct with no mark at all, `E {
label: u64, held: P0 }`: several fields and none marked, so the attribute
cannot tell which is meant, and the struct's sentence on its name is the
whole of what it reports. The impl is still written, around no field
(`docs/limits.md`), so the probe through the trait resolves, where a
withheld impl would be the probe's E0277 (#46). It is crossed with the two
paths that name the trait and no field, the struct's attribute and a block
silent about `m`, and nothing else. A trait named on two fields, two
fields marked bare, a struct of no field, and the sentence's
`#[dispatch(deref)]` over a pointer field are `tests/ui`'s.

The `s0` value `marked-last` marks the last field of a tuple variant,
`A(u64, #[dispatch] P0)`. No document shows the form; the hand binds it as
`A(_, inner)`, with no rest pattern, since none would have anything left to
skip, as rule 1 of `docs/vision.md` asks, where a marked first field,
`marked-tuple`, is bound as `A(inner, ..)`, as the goldens write it.

Four values of `s0` mark a struct variant's field. Under `marked-named`
the field is the variant's one field, `A { #[dispatch] held: P0 }`, which
the hand rebuilds by its braces, as a struct with one named field is, and
binds with no rest pattern; under an `Option` or a `Result` it is the
sentence that names the tuple variant, `A(P0)`, as the way around, and it
gets no `From` or `TryFrom`. Under `marked-deref` the field beside a
label takes `deref`, `A { label: u64, #[dispatch(deref)] held: Box<P0> }`,
as `marked-via` takes a route. Under `marked-trait` and `marked-from` it
takes what a variant's field does not, a trait's name or `from = false`:
the subject is not read, so its one sentence on the variant is the whole
of what the attribute reports, and no impl is written beside it, whatever
the method. Only the second and third variants depart from the neutral
cell there.

Two more values of `s0` write the mark under `cfg_attr`, which an
attribute macro is handed undecided: `marked-cfg-attr` on a tuple
variant's field, `A(#[cfg_attr(all(), dispatch)] P0, u64)`, and
`struct-marked-cfg-attr` on a struct's field beside a label. The mark is
one sentence on its line, naming the variant's way around or the field's,
and the item is read as if the mark were plain, so the impl stands beside
it, and the second variant's own sentences with it (`docs/limits.md`).
Only the second variant departs from the neutral cell there; a mark under
`cfg_attr` on a variant or a method is `tests/ui`'s.

Four values of `s0` and `s1` reach their target by a route of several
steps, which `docs/routes.md` allows in any sequence: `via = *.payload`
behind a `Box` and behind an `Rc`, `via = .1.payload` through a tuple
holding a wrapper, and `via = .get().payload`, a field of what a method
lends, which a hand can neither borrow mutably nor move out of.

Two values of `s0` and one of `s1` reach their target through a getter
pair, `#[dispatch(via = .lend(), via_mut = .lend_mut())]`, on a variant or
on a marked field (`docs/routes.md`, "A route for a mutable borrow"):
a method that borrows the target mutably, by `&mut self`, by `self:
Pin<&mut Self>` or in a `&mut Self` argument, follows `via_mut`, anything
else follows `via`, and each `Self` argument the route of its own borrow,
in the hand as in the attribute. The mutable getter counts its loans in
`support`, which the law reads after each call: one for `self` and one for
a `Self` argument that borrow mutably through it, so that a route to the
field in its place, which skips what the getter does besides lending,
shows. `via-method` beside them names no `via_mut`, and a mutable borrow
through it is still the sentence, which names `via_mut`. A route on a
method's own mark and `via_mut(name = route)` beside a trait are
`tests/ui`'s and the behaviour tests'.

The receivers `rc` and `arc`, `self: Rc<Self>` and `self: Arc<Self>`, are
judged per target, as `box` is
(`docs/decisions/a-shared-pointer-is-cloned-where-its-holder-says-so.md`).
Two values of `s0` and of `s1`, `deref-rc-clone` and `deref-arc-clone`, hold
the pointer behind `#[dispatch(deref, clone)]`, and two of `s0` make the
subject a tuple struct whose one field is a dereferenced `Arc`,
`struct-deref-arc` without the mark and `struct-deref-arc-clone` with it.
A target that holds the receiver's kind of pointer, dereferenced and
marked, is forwarded: the enum is matched through its pointer, `match
&*self`, and the hand hands the payload a clone of the variant's own,
`<P0 as Probe>::m(Clone::clone(inner), x)`, as the record spells it. Every
other target is one sentence on its arm: the pointer there without the
mark, a pointer of another kind or a route that starts by dereferencing
one, a route that goes on past the receiver's own kind of pointer,
`deref-rc-field` under `rc`, whose sentence names `deref` alone as the
way, and a payload held plain. Every other method over these values is as over
`deref-rc` and `deref-arc`. The payloads' answer counts the owners of the
pointer they are handed, and the law calls a twin through a second owner,
`Rc::clone(&Rc::new(twin))`, so the subject's arm has to hand over the
variant's pointer with exactly one more owner. Under every variant under
`#[cfg]` the `match` is by place, as for a reference receiver. A boxed
future is awaited in a future of its own that the pointer moves into,
`Box::pin(async move { match &*self { .. } })`, whatever its output, so
that the subject's pointer lives until the forwarded call is over, as the
record says; its arms answer the output, a mismatch among them, as where
the output is converted. Under `rc` that future holds `self: Rc<Self>`
across its `.await`, which is not `Send`, and is rejected as beside a
variant over an `Rc`. A trait object under a method that requires `Self: Sized` is that
sentence alone on its arm.
Two values of `s0` write `clone` where it cannot apply, each one sentence
on the word, the impl written beside it: `marked-clone`,
`A(#[dispatch(clone)] Rc<P0>, u64)`, `clone` without `deref`, read as if
`deref` were there, and `marked-box-clone`, `A(#[dispatch(deref, clone)]
Box<P0>, u64)`, a pointer whose type ends in neither name, read as if
`clone` were not there. A method that takes `self: Rc<Self>` or `self:
Arc<Self>` says nothing more about that variant. They are crossed with
the second variant and the receiver, in the zone `misplaced-clones`. The receiver `pin-box`, `self: Pin<Box<Self>>`, is the
receiver that is not forwarded, one sentence on the method naming it and
the way out its path offers. A payload that is the pointer held without
`deref`, `clone` on a variant or a struct's field and given twice, a trait
object behind the pointer, `self: &Rc<Self>`, and an inherent method under
these receivers, and `clone` beside a route that is not `deref`, are
`tests/ui`'s and the behaviour tests'.

The `s1` value `deref-dyn` holds the second payload as a trait object,
`#[dispatch(deref)] B(Box<dyn Probe>)`, the open set beside the sized
payloads of `docs/routes.md`. The law builds it from a fresh `P1` and keeps
the twin concrete; the hand names the target `dyn Probe`, and `seen` reads
the payload's state through the control method, the one thing a trait
object shows. The trait stays dyn-compatible beside it, so whatever would
make it not, a `Self` in a signature, an `impl Trait` return, a generic or
`async` method, an associated item, a generic or second trait, is
non-canonical there, and so are the conversions, an inherent method and
another crate's enum or trait. A method that requires `Self: Sized`, the
`item` value `sized` or a default taking `self`, is the sentence of
`dyn_payload_under_sized_method` on that variant's arm, and a block's
`#[dispatch(default)]` leaves it to the trait's default; under `self` or
a pinned receiver, the trait object is rustc's E0277 for the hand as well.

Two values of `ret` return a generic associated type, `Self::Item<'_>`,
declared `type Item<'v> where Self: 'v;`, its parameter named apart from
the `'a` of a subject that borrows. Every payload gives it a loan of its
state, `support::Loan0<'v>`, which converts into the
`support::View<'v>` the enum declares, `type Item<'v> = support::View<'v>
where Self: 'v;`, as `docs/partial-impl-blocks.md` and the golden
`gat_in_a_partial_block` write it. Under `gat` a partial block declares it
where the cell has one; under `gat-undeclared` the block leaves it out.
Without the declaration, on the enum's attribute or in such a block, it is
the sentence of `generic_associated_type` and `gat_undeclared_in_block`
on the trait's declaration; a struct takes it from its field's type
instead, and a body the block writes for it there is unmodelled.

The `s2` axis is a third variant, `C` over `P2`, beside a second: a
plain payload, a `Box` under `deref`, a field of a wrapper, or a unit
variant. With it a `match` has three arms, a mismatch is checked between
each variant and the next and between the last and the first, an
associated item is checked across three payloads, and in a block the
control method names every variant that holds a payload, with a body for
the rest.

The `decl` axis says how the trait is declared (`docs/restatements.md`).
Under `remote` the trait is declared without the attribute, in a module
`real` of the cell, in the sibling module or in the trait's crate, and the
subject's crate restates it with `#[whichever::dispatchable(remote =
path)]`, which the subject's attribute reads; under `remote-base` the
restatement lists the control method alone, so a provided `m` is the real
trait's default whatever its payload overrides. Under `foreign` the trait
is `whichever::foreign::Display`: the payloads implement
`core::fmt::Display`, beside an inherent `fmt` that prints a poison, the
hand implements `core::fmt::Display` with the same `match`, and the law
compares what the subject prints with what a twin of its payload prints.
Under `foreign-iterator` the trait is `whichever::foreign::Iterator`, there
for the promise that each restated provided method is forwarded: every
payload implements `core::iter::Iterator` over `u64`, yields its state
once from `next`, and overrides `any` to ask the predicate about a number
`next` never yields while taking nothing, so the override answers `true`
where the default, which runs `next`, answers `false` and leaves nothing to
yield. The law calls `any` and then `next` through the trait on the
subject and a twin, and the hand forwards the two; the other restated
methods are the behaviour tests'. `next` and `any` take `&mut self`, which
the `recv` axis does not say, so the value is crossed only with the targets
a `&mut` reaches through, a first variant that supplies `Item`, and the
enum's attribute and a block silent about both.
Under `unsafe` the trait is an `unsafe trait`, and every impl of it, the
payloads', the hand's and a block's, is an `unsafe impl`.

The `owner` axis says which crate declares the enum or the struct. Under
`remote` the trait's crate shard declares `E` generic over what its
variants or its field hold, as another crate declares `either::Either`,
and the subject's crate restates it with `#[whichever::dispatch(remote =
path)]` beside the trait's attribute; the impl is written for the real
path, with the bound `Tk: Probe` per payload parameter, the hand is the
same generic enum or struct with that bound, and the law takes both at the
payloads, `type S = E<P0, P1>;`. A conversion option on a restated enum is
its sentence, and on a restated struct the struct's. A restated struct
lists the fields it forwards to and the real one may have more, so its
pattern always ends in `..` (`docs/restatements.md`, "Structs from other
crates"), and the hand's does too, naming its struct by a path, `self::E(inner,
..)`, as the attribute names the real one.

The `path` axis says how `m` reaches the subject: the trait named on the
subject's attribute, a partial impl block (silent about `m`, `*`, naming
the first variant with a body for the rest, `default`, or writing `m`
itself), or an inherent block forwarding to the payloads' own `m`. The law
expects, per variant, what a twin of the payload answers, the body the
block writes, or what the trait's default answers. Under `block-macro` the
block, silent about `m`, also invokes a macro of the cell that writes
nothing; the block is not read, so the invocation's sentence is all it
reports and no impl is written, whatever the method, and only the variants
depart from the neutral cell. Under `block-macro-on` the invocation is
under `#[cfg(all())]`, which holds, and is the same sentence; under
`block-macro-off` it is under `#[cfg(any())]`, so it is not in the block in
this build, the block is read without it, and the cell is judged as
`block`, its hand the hand's block in that build. The same holds for every
item a block cannot read, and two more values write the simplest of them,
`m` without a body and without a mark: under `block-bodiless-on` it is
under `#[cfg(all())]` and is its sentence, the block withheld; under
`block-bodiless-off` it is under `#[cfg(any())]` and the cell is judged as
`block`. A mark that does not parse, names an inherent method's option or
stands beside a second, and `#[dispatch(default)]` on a method with a
body, are the other items, `tests/ui`'s and the behaviour tests'.

Six more values of `path` hold a mark for a method the trait does not
have in this build. The carrier names the methods its definition leaves
out, so a mark for one of them is passed over without a word, and a name
the trait has in no build is one sentence on the method's name; the impl
is written without the mark, so the sentence stands alone and the cell is
judged as `block`, the sentence added
(`docs/decisions/a-mark-for-no-method-is-a-sentence.md`,
`docs/decisions/the-carrier-names-the-methods-a-build-leaves-out.md`).
Under `block-default-gone`, `block-star-gone` and `block-some-gone` the
block, silent about `m`, marks `fn purge(..)`, a name the trait never had,
with `default`, with `*`, or with `A` and a body, which is dropped with the
mark, and the sentence asks you to name a method of the trait or drop the
mark; under `block-star-typo` it marks `fn mm(..)` with `*`, and the
sentence asks whether `m` was meant. Under `block-default-gone-off` the
`default` mark on `fn purge(..)` is under `#[cfg(any())]`, so the mark is
in no build and neither is its sentence, and the cell passes as `block`.
Under `block-default-unconditional` the block marks `m` itself with
`default` but without the `#[cfg]` the trait method is under, so beside
`item=cfg-off` the mark is for a method the carrier leaves out, and the
cell passes as `block`, as `block-default` does with its mark under that
`#[cfg]`. They are crossed with the subject, its variants and the trait's
home alone, and `A` with an enum. Over the restatement of
`decl=remote-base`, which lists the control method alone, a mark on `m`,
`default` or one that forwards, is the same sentence in the list's words.
A mark for no method beside an impl the block withholds, and a typo over
a restatement, are `tests/ui`'s. A carrier written before it named what
it leaves out, beside which such a mark is still the sentence, is not
modelled: every cell's carrier is written by the crate under test.

Five more values of `path` write `m` in full in the block and mark it
too, a second item of the name
(`docs/decisions/a-mark-beside-the-written-method-is-a-sentence.md`). A
method written without a `#[cfg]` is the block's in every build, so a
mark beside it applies to nothing and is one sentence on the mark's
method name; the impl is written with the written method, and the cell is
judged as `block-written`, the sentence added where the mark is in this
build. Under `block-written-default` and `block-written-star` the mark is
`default` or `*` without a `#[cfg]`, and is the sentence; under
`block-written-default-off` it is `default` under `#[cfg(any())]`, in no
build, and the cell passes as `block-written`. Under
`block-written-default-same` the method and a `default` mark are both
under `#[cfg(all())]`, spelled the same, the second sentence. Under
`block-written-off-default` the method is written under `#[cfg(any())]`
and the `default` mark has no `#[cfg]`, the documented form, one method
per build, and the cell is judged as `block-default`. They are crossed
with the subject, its variants, the trait's home and whether `m` is
provided, in the zone `marks-beside-written`. A mark that forwards beside
a method written under the same `#[cfg]`, rustc's E0201, a mark naming a
variant with a body, and predicates that overlap without being spelled
alike are `tests/ui`'s.

Eleven more values of `path` give `forward(..)`, the methods a partial
block forwards as they are, with which the block accounts for every
method of the trait (`docs/decisions/a-block-may-account-for-every-method.md`).
The block's attribute is written over several lines, so that the
`forward` keyword, which the sentence naming the methods left out is on,
and the last entry, which a sentence about an entry is on, have lines of
their own. The control method is listed first wherever the block does
not mark it. The impl is written either way, so each cell is judged as
the same block without the list, its sentences added. Under
`block-forward` the block is silent about `m` and lists it, and passes as
`block`; under `block-forward-missing` it lists the control method alone,
and `m` is the one sentence on `forward`, a provided `m` left to the
trait's default beside it, so that a sentence a forward of it would carry
is not told, and a required one forwarded; under `block-forward-empty` it
gives `forward()`, and the sentence names both methods, in the trait's
order. Under `block-forward-twice` the second entry for `m` is its
sentence, and under `block-forward-typo` the entry `mm` asks whether `m`
was meant, beside the sentence on `forward` where this build has `m`.
Under `block-forward-written` and `block-forward-star` the block writes or
marks `m` without a `#[cfg]` and lists it too, which leaves the entry no
build to forward it in, the entry's sentence beside what `block-written`
and `block-star` say; under `item=cfg-on` the item follows the trait
method's `#[cfg]` and the entry is no sentence. Under
`block-forward-written-unlisted` the block writes `m` and lists the rest,
`forward()` where it marks the control method, and passes as
`block-written`. Under `block-forward-written-off` it writes `m` under
`#[cfg(any())]` and lists the rest: a method is accounted for by its name
in every build, so the list says nothing, but with the list a block
forwards only what the list names and what it marks, so in this build a
provided `m` is the trait's default, judged as a block that leaves it
there, and a required `m` is one sentence on the written method's name.
Under `block-forward-written-off-listed` the list names `m` too, and the
cell passes as `block`, which forwards it. Beside `item=cfg-off` an entry for `m` is passed over,
and a typo still asks about `m`, which other builds have. Under
`attribute-forward` the list is on the subject's own attribute, one
sentence on the keyword, and the cell is judged as `attribute`. A
receiver the attributes cannot forward is crossed with `block-forward`,
where its sentence is on the entry for `m` rather than on the trait's
method, with `attribute-forward`, where it stays on the method, and with
`block-forward-missing`, where it is on the method only where `m` is
required; and
over the restatement of `decl=remote-base` the entry for `m` is the
sentence in the list's words. They are crossed with the subject, its
variants, the trait's home, the method's `#[cfg]` and whether it is
provided, in the zone `forward-lists`. A list given twice, an entry behind
a carrier written by an older `whichever`, a list beside another attribute
and a list of many methods are `tests/ui`'s.

Two more values of `path`, `block-arms` and `inherent-arms`, put `m` under
`#[dispatch(*)]` with a body that is one `match self` holding the arms the
enum answers itself, and the `arms` axis says what that body holds: an arm
for the second variant, whatever it holds, and one for every later variant
without a payload; the second variant's arm under a `#[cfg]` that holds or
one that does not, where the variant is forwarded instead; an arm for the
second variant alone, which leaves a third without a payload unanswered; a
wildcard arm beside them; a body that is no `match`; or the arms of
`answered` behind a statement, `if false { return .. }`, a body with code
before its `match self`, which is the sentence of
`inherent_all_with_code_around_its_match` alone on either path, the method
written with the sentence as its body. Beside a return a lift cannot
wrap, whose sentence keeps the method as written, the arms are not read,
so a wildcard arm is no sentence there. An arm answers the
constant a body for the rest answers, so the law tells it from the
payload's, and the arm of a variant of two fields reads its label where the
method answers a number. The hand writes the forwarding arms in the enum's
order and then the arms as written, with no wildcard, and `--shape`
compares both in that order. On a struct, which has no variant for an arm
to name, every body is the sentence of `inherent_all_with_body_on_a_struct`.
The axis is neutral on every other path.

A provided method's default body knows no payload. It answers a number
made from the control method, a place it leaks for that number where the
type borrows, `support::leak`, the `self` it owns where the method takes
`self` or `self: Box<Self>`, and `None`, an `Err` or an empty `Vec` where
nothing else of the type can be made; an associated type it would have
to bound, and a `Self` a block leaves to the default, whose twin
`Defaulted` cannot be, stay unmodelled.

A mismatch answers a constant of the return type: a number, `None`, an
`Err`, a place it leaks where the type borrows mutably, and for `Self`
the first variant built around a fresh payload, what the variant stores
built around it, a reference by leaking a box. Only the enum's attribute
can name the variant, so a mismatch on the trait answering `Self` stays
unmodelled.

The `home` axis says where the trait and the payloads live: in the cell's
module, in a sibling module the subject imports the trait from, or in
another crate. There the cell is written as two files that keep its line
numbers: the trait's crate, a `traits-NNN` shard every other shard depends
on, holds the cell up to its payloads, and the subject's shard holds the
rest and takes `support` from the trait's crate. A cell whose trait's crate
fails is set aside from both, its findings kept, and the check repeats. A
trait in a sibling module names its argument `crate::support::Count`, and
one in another crate names `crate::Tally`, a type only the trait's shard
declares at its root, so the rewrite of `crate::` paths to the trait's
crate is exercised: left as written, the path names nothing in the
subject's crate.

The `qual` value `generic-named` is the method's own type parameter named
as the impl names something around the method: `fn m<T: Into<u64>>` over
the subject's parameter `T` under `generic=payload`, and `fn m<P0:
Into<u64>>` over the payload `P0`, which an arm names, elsewhere. The impl
the attribute writes renames it as a hand does, `T2` or `P02`, the first
number neither the impl nor the trait writes (`docs/what-is-generated.md`),
and so do the hand and the payloads' impls; the trait keeps the name. A
trait-side `mismatch` names it, `<T as Into<u64>>::into(x) * 0` added to
the constant, and follows the rename. It is crossed with the enum's
attribute and a silent block only, since a method a block writes or marks
keeps its names, and with no other generics. Not modelled: a lifetime or a
const parameter renamed, a name the impl header's bounds or an argument
given to the trait or an override's type brings, a turbofish that follows
a renamed parameter, and a `mismatch` naming it inside a macro's arguments
or a format string, which `tests/ui` and the behaviour tests hold.

The `generic` axis is a payload that is the enum's type parameter, a trait
generic over a format dispatched at `support::Json`, a trait generic over
a const dispatched at the enum's own parameter, a defaulted parameter
left out, a trait whose argument is `F::Pair<F>`, a projection whose
later segment has generic arguments of its own, and a trait with a
lifetime parameter the enum names, `Probe<'static>`. The law names a
generic subject by an alias at the argument it takes it at, `type S =
E<P0>;`, and builds and takes apart a generic tuple struct by its path,
`Built::<P0>(..)`, which an alias cannot spell.

Two more values of `generic` are a partial block's own header
(`docs/partial-impl-blocks.md`, "The impl header"). Under `every` the
trait is generic over a format and the block implements it for every
`F`, `impl<F: support::Format<Value = u64>> Probe<F> for E {}`, with the
bound the payloads' impls take so that their answers count the argument;
under `instance` the enum is generic over its first payload, `enum E<T> {
A(T), .. }`, and the block implements the trait for the instantiation the
law takes, `impl Probe for E<P0> {}`, whose arms name `P0`. The enum's own
options, `from = false` beside the parameter, stay on its attribute. Both
are a block's alone.

The `conv` axis checks the conversions the subject's attribute writes:
`From` per payload, `from = false`, the three `try_from` forms, `into =
support::Sink`, and the variant's own `from = false` and `try_from = true`.
The law builds the enum through each `From` and takes each payload back
through `TryFrom`, its own variant answering the payload and another
handing the enum back; both convert what a variant of one field stores, a
`deref` variant's pointer included, as the golden `inherent` writes
`TryFrom<AnyShape> for Box<Square>`. An impl the docs say is not written,
beside a variant with other fields, on a struct or under `from = false`, is
written by hand beside the subject, which compiles only if the attribute
wrote none. A payload that is the enum's type parameter takes the
conversions too: its `From` beside another variant's, and its `TryFrom`,
are each a sentence on the variant. The conversions are the enum's and
written once, so four more values spell them across the subject's two
attributes, the second trait's beside the first under `stack=second`:
`from-agreed`, `from = false` on both, which is `from-off`;
`from-contradicted`, `from = true` on the first and `from = false` on the
second, which is the sentence on the second; `into-repeated`, `into =
support::Sink` on both, and `into-twice`, the target twice on the first,
each the sentence on the later. A conversion option on the first
attribute alone beside a second stays unmodelled, and so do `try_from`
forms that add up and different `into` targets, which need a second
target type.

The `agree` axis gives the trait associated items of its own beside those
the return types name: a type the payloads give differently, consts of
every checked type that agree or of which one differs, a const of a type
the check does not compare, and consts fixed on the enum with `NAME =
value`. A disagreement is a limit on the variant that disagrees with the
supplier, the first variant without a `#[cfg]` whose target has a type; a
variant reached through a field or a method takes no part, and a const on
an enum with a type or const parameter is not checked; a lifetime is no
matter. The hand takes each
item from the supplier or as fixed, and the law reads every item through
the subject. Under `type-returned` the type that differs is returned by a
method every subject forwards as it forwards the control method, `fn
kind(&self) -> Self::Kind`, whose arms are rustc's E0308 on the enum where
two of them differ, beside the check's E0271 or alone where the variant
takes no part in the check. Under `function` the trait declares a
provided method without a receiver, `fn label() -> u64 { 7 }`, which
every payload overrides: an enum leaves it to its default, and a struct
forwards it to its field's type, `<P0 as Probe>::label()`, so that the
field's override is what runs
(`docs/structs.md`); the law
calls it through the subject. A second trait would declare one of the same
name, and a restatement one without its body, so it stands beside neither.

The `stack` axis dispatches a second trait, `Other`, a subtrait `Other:
Probe`, or a supertrait the trait under test requires, `Probe: Other`, on
the same subject through an attribute of its own. Its
one method takes the control method's receiver and is checked by the law
as `base` is; it declares the associated items the `agree` axis gives
`Probe` and takes the same overrides. In a block path the subject's
attribute names `Other` and the block is the impl of `Probe`. The
`deprecated` axis puts `#[deprecated]` on a variant: the hand writes its
arms and the conversions that name it under `#[allow(deprecated)]`, and
the law, which names it, allows the lint.

## Running it

```sh
cargo run -p whichever-conformance --release -- run
cargo run -p whichever-conformance --release -- run --suite boxed --filter recv=box
cargo run -p whichever-conformance --release -- run --whichever ../another-checkout
cargo run -p whichever-conformance --release -- list --suite pinned
cargo run -p whichever-conformance --release -- show 's0=via-field recv=mut'
cargo run -p whichever-conformance --release -- census
```

A run writes a workspace of shard crates under `target/conformance/ws`, one
file per cell, and builds it in `target/conformance/target`. A file is
written only when it changed, so a second run rebuilds only what moved.
The shards are named by kind, `pass-NNN`, `limit-NNN`, `rejected-NNN`,
`malformed-NNN` and `traits-NNN`, and a cell's shard is its hash modulo
the number of shards of its kind. That number follows the run's cells: as
many as hold each shard to about 500 passing cells, or 1,500 of the other
kinds, and no fewer than 16 passing shards, 24 of limits, 8 rejected and
1 malformed, so a run of a few thousand cells still builds on several
cores and a run of one cell builds one shard. A cell moves only when its
kind's count changes. The traits shards are always 8, since a cell's
source names its trait's crate before the run's cells are counted; they
hold traits and payloads alone.

The bound is the runner's memory. One compiler builds a shard, and its
memory grows about linearly with the shard's cells: on macOS arm64 with
stable, the test build of a passing shard peaked at 1.35 GB resident over
500 cells, 2.45 GB over 1,000 and 5.2 GB over 2,150, the size the matrix
had grown to under a fixed 16 shards, while a limit shard of 1,179 cells
is checked in 0.6 GB. CI's runner, `ubuntu-latest`, has 4 cores and 16 GB
and builds four shards at once; four passing shards of 2,150 cells
starved it, and the runner was lost. On 2026-11-17, over 64,943 cells, a
run with `--jobs 4` wrote 70 passing shards of at most 547 cells, whose
test build peaked at 1.24 GB, and the `rustc` processes it ran at once
never held more than 4.3 GB together; it took 8 minutes. The job needs a
runner with 4 cores and 8 GB of memory, and about 1.5 GB of disk for the
workspace and its build beside the outer build.

The nested cargo runs with none of the outer cargo's environment but
`CARGO_HOME` and `CARGO_INCREMENTAL`: a run that starts cold, as CI's does,
sets `CARGO_INCREMENTAL=0`, since an incremental cache no later run reads
only fills the disk. A run of ten thousand cells or more builds the macro
crate and its dependencies optimised, which pays over the whole matrix;
a smaller one builds them unoptimised, which is several times faster to
build and no slower to expand over that many cells.
`cargo check` runs first; a passing cell whose subject has an error is
checked again rendered with its hand alone, so that its hand's law still
runs and the divergence is known to be the macro's, and the check repeats
until the passing shards are clean; then `cargo test` runs their laws.
`--shape` expands every passing shard with `cargo expand` and compares the
operations of each forwarded method with its hand's, arm by arm, each
arm's rest patterns `..` counted, so that a rest with nothing to skip
shows while `ref` and binding names stay erased, and its attributes:
`#[inline]` or the trait method's own, what the trait method passes on, and
nothing on an inherent method the user did not write; and that the impl
the subject's attribute writes is `#[automatically_derived]`; `--random N --seed S`
adds N random cells of the three classes for a soak run, outside the
census. `--cell ID`, given once per cell, runs exactly those cells, each
spelled as the tool prints it, and compares no census. `--whichever PATH` judges another checkout, an older release
exported with `git archive` or a mutated copy, with the same model. `--jobs
N` is handed to cargo.

The run exits 0 when nothing diverged and the ledger agrees, 1 on a
divergence or a ledger that disagrees, and 2 on a usage error, a harness
error, or a hand that does not compile or fails its own law. The full
table is written to `target/conformance/report.tsv`.

## Reading a divergence

A divergence is printed like this one, which a forwarding that called the
payload's inherent `m` would give:

```text
diverges: `s0=deref-box recv=pin-mut`
  note      diverged
  verdict   pass
  outcome   law:subject
  message   law subject: assertion `left == right` failed: m on A with x = 2
  file      target/conformance/ws/pass-003/src/c_5f3a2b1c0d9e.rs
  show      cargo run -p whichever-conformance --release -- show 's0=deref-box recv=pin-mut'
```

An outcome is `pass` or a list of findings:

- `sentence:KEY@PLACE`, a sentence of the macro by its catalogue key, or by
  its text in quotes when the catalogue does not hold it, and where it was
  reported: an anchor such as `method` or `variant-1`, or `line-N`;
- `wording:KEY`, a predicted sentence that lacks what the cell asks of it:
  the way out its catalogue entry names, as its `tests/ui` snapshot spells
  it; the method's own way out where the sentence ends in one, by hand,
  a body, leaving the variant to the body the method has, or writing the
  variant's arm in a body that holds the enum's own arms; and the names
  it interpolates, the method's, the variant's, what the method takes as
  the signature spells it, and the payload's type as written;
- `error:CODE@PART`, a rustc error, by code, in a part of the cell:
  `trait`, `payloads`, `subject`, `probe`, `hand`, `law-subject` or
  `law-hand`;
- `warning:LINT@PART`, a warning;
- `law:subject` or `law:hand`, a failed test of the law; the message is the
  panic's first line;
- `shape:METHOD`, a forwarded method whose operations or attributes
  differ from the hand's under `--shape`, or `shape:impl`, an impl the
  subject's attribute writes without `#[automatically_derived]`; the
  message lists the differences.

An error whose span covers an attribute line of the cell is in the part
`attribute`, whatever part the line is in, unless it reaches a variant's
route, `#[dispatch(via = ..)]`: rustc's judgement of what a route's method
returns is located on the method's name in the route, the user's tokens,
and the span may run there from the enum's name across the attributes
between.

The file is the cell as it was compiled; `show` prints it again from the
model. A finding in the hand, in its law, or in the payloads blames the
model and is reported as `model-broken`.

## Settling a divergence

Every divergence is settled in exactly one of three ways.

1. **The model was wrong**: the hand, the payloads, the law, a verdict rule.
   Fix the model. A hand that does not compile or fails its law is always
   this.
2. **A limit was missing from the table**: the outcome is a sentence that
   `docs/limits.md` or a `tests/ui` case documents. Add the rule to
   `src/model/verdict.rs`, quoting the document, and the sentence to the
   catalogue in `src/model/limits.rs` with the case that pins it.
3. **The macro is wrong**: a rustc error in generated code where the hand
   compiles, a wrong answer, a sentence on a shape the documents say is
   supported, a cascade, a warning from generated code, or a limit the
   documents promise that does not appear. Reduce it to a standalone crate,
   then add the cell to `known.tsv` with the outcome the run printed and one
   sentence saying what is wrong. The hand and the verdict stay as the
   documents say.

Where the documents are silent or ambiguous, a rule takes the reading the
documents and the goldens best support and says so in a comment beginning
"Open question".

## The ledger

- `known.tsv` holds the known divergences, tab-separated: a pattern, a
  finding, and the reason, which is one sentence. A pattern is spelled as
  an id: the axes it names hold those values, a neutral value included
  when written out, and every other axis is free, so `base` matches every
  cell. A cell that diverges is excused when every finding that makes it
  diverge is excused by a line whose pattern matches it. Which findings
  make a cell diverge is decided per verdict in one place: for a pass,
  every finding; for a limit, every finding that is not a predicted
  sentence, `missing:sentence` when none appears, and `missing:KEY@ANCHOR`
  for a predicted sentence about the subject that does not, a variant's
  shape, an agreement or a conversion option, and for an anchor none of
  whose predicted sentences of the method does, since an arm or a method
  carries one of them; for a rejected cell,
  `compiles:subject`, `missing:error:CODE@subject` when the subject fails
  without the code the model names, and every finding of the subject that
  is not an error off the attributes of a code the hand gets too; for a
  malformed cell, `compiles:trait`. A line names the axes that cause its
  defect, so that it cannot excuse another defect's finding. A line that
  excuses no finding in a complete run, every suite and no filter, fails it
  as stale; a line about a shape is judged so only under `--shape`. The
  pattern's own cell is always run when the model selects it, and a line
  is judged stale whether or not it does.
- `pinned.txt` holds cells always run, one id per line, with a `#` comment
  naming where the shape came from.
- `census.txt` counts, for every suite, the cells by verdict and the
  combinations never selected by reason. A run compares it exactly, so a
  rule that silently empties a suite shows as a difference. The census is
  a function of the selection alone, so `census` compares it without
  building anything, in seconds, and `census --bless` rewrites it; `run
  --bless` rewrites it too, and runs the matrix besides. Neither touches
  `known.tsv`.

## Adding a value to an axis

An axis is an enum declared with `axis!` in `src/model/axes.rs`, one
documented `Value = "word"` line per value. A value describes itself through
its descriptor, in the module of its kind: a target kind through its
storage, its form and the steps of its route (`src/model/target.rs`); a
receiver through how the enum is unwrapped and the target handed over
(`src/model/receiver.rs`); a return type through a small tree of nodes
(`src/model/returns.rs`). The renderers interpret descriptors, so a new
value is one variant and its descriptor. Every `match` over an axis or a
descriptor is exhaustive, so the compiler names every place that needs to
know about the new value, the verdict among them. Then run the suite, settle
what diverges, and bless the census with `census --bless`.

A new axis is one more line in the `cell!` invocation in `src/cell.rs`, its
neutral value first, so no id changes. A new zone is one more entry in
`src/select/zones.rs`.

## The mutants

A matrix that agrees says nothing of what it would notice. A **mutant**
is one small change to the crate under test that a developer could make
by mistake and that leaves the macros compiling: a borrow dropped in an
arm, a limit no longer reported, an `#[inline]` lost. The mutants measure
the matrix: each is injected alone, and the matrix either notices it or
does not.

A mutant is a file of `mutants/`, `<name>.mutant`:

```text
file: macros/src/forwarding.rs
breaks: The arms of an `async fn` are awaited, as `docs/what-is-generated.md` says.
expect: killed
witness: ret=future

find:
            value = quote_spanned! { site => #value.await };
replace:
            value = quote_spanned! { site => #value };
```

`file` is the source file it changes, relative to the repository's root;
`breaks` is the promise it breaks and the document that makes it;
`expect` is `killed`, or `survives` with a line `reason:` saying in one
sentence what the matrix lacks. A mutant expected to be killed names its
**witnesses**, one `witness:` line per cell id, spelled as the tool prints
it: cells that agree on the unmodified crate and diverge under the change.
A witness is a cell the model selects, though no suite need hold it, so
one that is pinned or short does not go away when an array is drawn
again; a mutant whose check is `shape` needs a passing witness, and one
whose check is `law` a witness whose law runs. A mutant expected to
survive names none. The lines between `find:` and `replace:` are the text
to find, which occurs exactly once in the file, and the lines after
`replace:` replace it. A mutant whose text no longer occurs exactly once
is stale: the macros moved on, and the mutant is updated or deleted rather
than left to mutate something else. Unit tests of this crate check that
every mutant still applies and that every mutant expected to be killed has
a witness.

```sh
cargo run -p whichever-conformance --release -- mutants
cargo run -p whichever-conformance --release -- mutants --only await-dropped
cargo run -p whichever-conformance --release -- mutants --shard 2/4
cargo run -p whichever-conformance --release -- mutants --full --only await-dropped --suite boxed-futures
cargo run -p whichever-conformance --release -- run --shape --cell ret=future
```

By default the command judges each mutant by its witnesses. It runs the
witnesses of the mutants asked for once on the unmodified crate, with
`--shape`, as `run --cell ID` runs any cells, and stops with a harness
error naming the mutant and the id when a witness is no cell the model
selects or does not agree, since such a witness measures nothing. Then,
per mutant, it copies the crate under test, the facade's manifest and
sources and the macro crate's, to `target/conformance/mutants/<name>`,
applies the change, checks that the copy compiles, and runs that mutant's
witnesses against the copy. A run of a few cells builds the macro crate
unoptimised, which takes seconds where an optimised build takes tens, so a
mutant is judged in a few seconds once the dependencies are built, and
every mutant shares them. `--shard I/N` takes every `N`-th mutant of the
sorted list, starting at the `I`-th, so that a few jobs share the list
without naming the mutants. A mutant expected to survive has no witness
and is listed as not judged.

`--full` runs the matrix, every suite or those `--suite` names, with
`--shape` unless `--no-shape`, once on the unmodified crate and once per
mutant, about as long per mutant as a cold run of the matrix; `--baseline
PATH` reads the unmodified run's table from a file instead, which must
come from `run` with the same suites and shape, and is refused if a cell
in it does not agree. A full run is how a witness is found, the cell in
its `example` column, and how widely a mutant is noticed; it is also the
one that judges a mutant expected to survive.

A mutant is **killed** when a witness that agreed now diverges, or in a
full run when a cell that agreed in the baseline diverges or a line of
`known.tsv` goes stale; otherwise it **survived**. The table is printed
and written to `target/conformance/mutants.tsv`, one line per mutant:

- `result`: `killed` or `survived`; `not judged` for a mutant expected to
  survive outside a full run; `stale` for a text that does not occur
  once, `uncompiled` for a copy that does not compile, and `harness` for
  a run that could not judge, which count as neither;
- `expected`: what the mutant's `expect:` line says;
- `checks`: what caught it: `verdict` for an error, a warning or a
  sentence where the verdict allows none, or a sentence missing; `law`;
  `shape`; `stale` for a known line that excuses nothing; `hand` for a
  hand that broke, where the mutant changed what the trait's attribute
  writes;
- `witness`: the first witness that diverges; in a full run the column
  is `cells`, how many cells newly diverge;
- `example`: a diverging cell, with its first new finding and its message,
  or the stale line. For a survivor of a full run, the cells that agreed
  in the baseline and now diverge where a line of `known.tsv` excuses
  them, if any: a line wider than its defect hides a mutant there.

Below the table come the kill rate among the mutants that compiled and
ran, and every mutant whose result is not its `expect:` line. The command
exits 0 when every result is what its mutant expects; 1 when a mutant
expected to be killed survived, or one expected to survive was killed,
whose `expect:` line is then updated as a stale `known.tsv` line is
removed; and 2 on a usage or harness error, a stale or uncompiled mutant,
a mutant expected to be killed with no witness and a witness that does
not agree included. A mutant that survives its witnesses is not run more
widely: either the matrix lost the check, or the witness no longer shows
it, and `--full --only NAME` finds the cells that do.

`.github/workflows/mutants.yml` runs the mutants on every push to `main`
and every pull request that touches `macros/src/` or `conformance/`,
weekly, and on demand: four jobs, each `mutants --shard I/4`, and a last
job that joins their tables into the run's summary. Started by hand with
`full` set, it runs instead one job per mutant with `--full` against a
baseline job's `report.tsv`, for measuring.

A mutant expected to survive is a gap of the matrix with its reason, and
the reason says what would close it: an axis value, a zone, a check. When
the matrix grows to close it, the full run says so and the line becomes
`expect: killed`, with the witness the run found. A defect the matrix
should have caught becomes a mutant when it is fixed: the fix reverted is
the mutant, so the matrix keeps proving that it would notice the defect
again.
