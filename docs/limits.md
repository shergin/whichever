# Limits

A [limit](glossary.md#limit) is something `whichever` cannot forward: a
kind of trait method, variant or option that the attribute refuses. This
page lists every one of them.

When you hit a limit, you get a one-sentence error on the item at fault:
the variant, the trait method, the field or the option. Where there is
something to do instead, the error says what. The rest of the enum still
compiles, so you see the error for the thing to fix, and no wall of
follow-on errors.

Every limit has a compile-fail case in
[`tests/ui`](../tests/ui), with the exact error text.

Have an error message and want the fix? Start at
[troubleshooting.md](troubleshooting.md). It goes from the message to the
cause, and covers the errors that rustc writes, too.

Each limit below has three parts: **the limit, in bold**; why it exists;
and what to do instead.

On this page:

- [The enum and its variants](#the-enum-and-its-variants)
- [Receivers](#receivers)
- [`Self` in arguments and return types](#self-in-arguments-and-return-types)
- [Methods that return `impl Trait`](#methods-that-return-impl-trait)
- [Routes, pointers and `deref` variants](#routes-pointers-and-deref-variants)
- [Trait objects and `Self: Sized`](#trait-objects-and-self-sized)
- [Associated types and consts](#associated-types-and-consts)
- [Forward to every variant, with arms of your own](#forward-to-every-variant-with-arms-of-your-own)
- [Partial impl blocks](#partial-impl-blocks)
- [Inherent methods](#inherent-methods)
- [Structs](#structs)
- [Conversions](#conversions)
- [`#[cfg]`](#cfg)
- [Names, scope and imports](#names-scope-and-imports)
- [Lints](#lints)
- [The carrier macro](#the-carrier-macro)
- [When and where you see the error](#when-and-where-you-see-the-error)
- [Errors that are not limits](#errors-that-are-not-limits)

## The enum and its variants

- **A dispatch enum needs at least one variant.** An enum with no
  variants has nothing to forward to. Add the variants, or leave the
  attribute off.
- **An attribute names one trait.** The options after a trait are that
  trait's, so in a list such as `#[whichever::dispatch(Shape, Drawable)]`
  nothing would say which trait an option belongs to. You get an error
  on `Drawable` that says to give it an attribute of its own. Repeat the
  attribute, one trait per attribute, on an enum or a struct:
  `#[whichever::dispatch(Shape)]` and `#[whichever::dispatch(Drawable)]`.
  Each trait in the list still gets its impl, so the error is the only
  one. A name after the trait is taken for a second trait when it is a
  path or begins with a capital; a lowercase name, such as `inline`, is
  an unknown option.
- **Every variant a trait is forwarded to holds exactly one unnamed
  field, `Name(Payload)`, or marks the field to forward to with
  `#[dispatch]`.** The forwarding arm needs one value to call the method
  on. Write the variant as `Name(Payload)`, or mark one field with
  `#[dispatch]`. You get the error under the variant's own `#[cfg]`, so a
  variant that is compiled out, such as a test-only mock, is no error.
- **Every [target](glossary.md#target) implements the trait.** The arm
  calls the trait method on it, as a hand-written arm would. Implement
  the trait for the payload, or reach a target that implements it with a
  [route](routes.md).
- **The impl's automatic bound is a bare parameter's.** A payload that is
  a type parameter, `Raw(T)` or `Box<T>` under `deref`, gives the impl
  `T: Trait`. A payload that only mentions one, `Wrapped(Boxed<T>)`,
  gives none, and you get rustc's E0277 on the payload. What `Boxed<T>`'s
  impl asks of `T` is not written in the enum. And a bound on the
  payload's type would leave an enum that names itself,
  `Node(Box<Tree<T>>)`, with an impl no type satisfies. List no trait on
  the attribute, and write the header in an empty
  [partial impl block](partial-impl-blocks.md#the-impl-header):
  `impl<T: Shape> Shape for AnyShape<T> {}`, or `where Boxed<T>: Shape`.
- **An enum that only forwards [inherent methods](inherent-methods.md)
  may hold variants of any other form.** Those variants have no payload
  to forward to, so they take the method's body.
- **The marked field of a variant takes `deref`, `clone`, `via = route`
  and `via_mut = route` only.** The other variant options belong to the variant itself:
  `from` and `try_from` go on the variant, not on its field.
- **A variant's marked field cannot list a trait**, as a struct's field
  may. The variant is already the target of every trait its enum
  forwards, so the trait would say nothing new, and you get an error. A
  trait that needs its own route through the variant gets it on the
  enum: `via(Variant = route)`.

## Receivers

- **A receiver is `self`, `&self`, `&mut self`, `self: Box<Self>`,
  `self: Pin<&Self>` or `self: Pin<&mut Self>`, or `self: Rc<Self>` or
  `self: Arc<Self>` over a pointer marked `clone`.** `self: Box<Self>` is
  forwarded only to `deref` variants that hold a `Box`. The two `Pin`
  receivers need every payload to be `Unpin`.
- **`self: Rc<Self>` and `self: Arc<Self>` are forwarded only through
  a pointer of the same kind, marked `#[dispatch(deref, clone)]`.** The
  payload is handed a clone of the pointer its variant or field holds,
  one reference count a call, which the signature does not ask for, so
  it is never done unasked. See
  [Hand the pointer on: `clone`](routes.md#hand-the-pointer-on-clone).
  What stays out, each an error on the payload that names the way out:
  - **A plain payload.** It has no pointer to hand over, and making one
    would allocate on every call. Hold `Arc<Payload>` in a
    `#[dispatch(deref, clone)]` variant or field, or implement the
    method by hand.
  - **A `Box` or another pointer under `deref`**, or a pointer of the
    other kind, an `Rc` for `self: Arc<Self>`. There is no pointer of
    the receiver's kind to hand a clone of over.
  - **The pointer held without `deref`, or with `deref` but without
    `clone`.** Nothing says that it may be cloned. Add
    `#[dispatch(deref, clone)]`.
  - **A route that goes on past the pointer**, such as
    `#[dispatch(via = *.inner)] Through(Arc<Holder>)`. The pointer
    that would be handed over is the one around `Holder`, not one of the
    target's. Reach the target with `deref` alone,
    `#[dispatch(deref, clone)]`, or implement the method by hand.
- **`clone` goes on a pointer spelled `Rc<..>` or `Arc<..>`.** On any
  other type, such as `Box<Base>`, it is an error on `clone`, since it
  could never apply. The kind is read from the name the type ends in,
  because a macro sees the type as it is spelled and cannot resolve a
  name. So:
  - **A type alias of `Arc`**, such as `type Shared<T> = Arc<T>;`, is
    not taken for one, and gets the error. Spell the field `Arc<..>`; a
    full path, `std::sync::Arc<..>`, is fine.
  - **Another crate's type that happens to be named `Arc`** passes the
    check, and is then rustc's type error.
- **Through the wrapper, the forwarded method sees one more owner** of
  its pointer than without it, the clone and the wrapper's own pointer,
  until the call returns. Your value's own pointer is let go after the
  call, since letting it go first could drop the wrapper before the call
  it forwards. So `Arc::try_unwrap(self)` or `Arc::get_mut` in that
  method does not succeed through the wrapper. A method that returns a
  boxed future, as `#[async_trait]` writes an `async fn`, is forwarded
  inside a future of its own: your value's pointer moves into it, the
  clone is made when it is polled, and the wrapper is dropped after the
  forwarded call completes, as in a hand-written `async fn`.
- **`clone` goes with `deref`.** Alone, it is an error, since the
  pointer it clones is the one `deref` reaches the target through. The
  error says to write `#[dispatch(deref, clone)]`, and the variant or
  field is otherwise read as if `deref` were there, so the error stands
  alone.
- **Any other receiver with a type is not forwarded**, such as
  `self: Pin<Box<Self>>`, `self: &Arc<Self>` or a receiver type of your
  own. `self: Pin<Box<Self>>` would need the payload boxed again, which
  allocates, and the attribute writes no arm for the others. The error
  names the method and its receiver, since the receiver may be written
  in another crate, and the way out: leave a provided method to the
  trait's default with `#[dispatch(default)]` in a
  [partial impl block](partial-impl-blocks.md), or write the method
  there. For a required method, it names that block by its header, such
  as `impl Service for Wrapper`. A marked method with a body in a
  partial impl block is told to drop its mark, so that the body handles
  every variant. An inherent method's error names its own way out, such
  as its body.
- **On an enum, a method without a receiver, such as `fn new() -> Self`,
  needs a default body or an implementation of your own.** It has no
  value to match on, so there is no variant to forward to. Give the trait
  method a default body, which the enum then uses, or write the method in
  a [partial impl block](partial-impl-blocks.md). A struct forwards it to
  its field's type, within the limits under [Structs](#structs).

## `Self` in arguments and return types

- **A trait method's `Self` argument is `Self`, `&Self` or `&mut Self`,
  and nothing else.** A `Self` nested in another type, such as
  `other: Option<&Self>`, is an error. The argument is matched beside
  `self`, on the same variant, and only a plain `Self`, `&Self` or
  `&mut Self` can be matched that way. Write such a method yourself in a
  [partial impl block](partial-impl-blocks.md), or, if the trait gives it
  a body, leave it to that default with `#[dispatch(default)]` there.
  The error names the method, the argument and the block to write, since
  it may land on your attribute when the trait is in another crate:
  "`merge` takes `other: Option<&Self>`, which mentions `Self` where no
  arm can match it".
- **A method whose return type wraps `Self` in anything but `Option`,
  `Result` or a tuple cannot be forwarded.** An example is a combinator,
  `fn buffered(self) -> Buffered<Self>`. The payload returns
  `Buffered<Payload>`, which is not the enum's `Buffered<Self>`. If the
  method is provided, leave it to the trait's default with
  `#[dispatch(default)]` in a [partial impl block](partial-impl-blocks.md).
  The default then wraps the enum. Otherwise the error names the fix
  that fits: implement the method by hand, or, for an inherent method,
  give it a body. The error begins with the method and its return type,
  "`buffered` returns `Buffered<Self>`", so you can find the method when
  the error lands on your attribute.
- **`Option` and `Result` count only by those names, and a tuple only
  outside them.** The return type that can be forwarded is `Self`,
  `Option<Self>`, `Result<Self, E>`, or a tuple of those, such as
  `(Self, u32)` or `(Option<Self>, u32)`. So:
  - `Option` and `Result` are recognised by those names, under any path,
    so `io::Result<Self>` works. An alias with another name, such as
    `Fallible<Self>` for `Result<Self, u8>`, is an error: write
    `Result<Self, u8>` in the signature.
  - A tuple inside an `Option` or a `Result`, such as
    `Option<(Self, u32)>`, is an error. Rewrapping it would need a
    closure, which the attribute does not write. Implement the method by
    hand.
- **Under `with = Some` or `with = Ok` on an inherent method, the return
  type cannot wrap `Self` twice**, as in `Option<Option<Self>>`. The
  payload's result is rebuilt into the variant and then lifted once, so
  there is no second layer to fill. Drop the method's `#[dispatch(..)]`
  and let its body return a value for every variant.
- **A variant whose one field is named and marked,
  `Named { #[dispatch] shape: Square }`, cannot forward a method that
  returns `Option<Self>` or `Result<Self, E>`.** Inside an `Option` or a
  `Result`, the value is rebuilt with a path, and no path builds a
  variant with a named field. Write it as a tuple variant,
  `Named(Square)`. A method returning plain `Self` is fine: the braces
  rebuild the variant. A struct with one named field has the same limit,
  under [Structs](#structs).

On an enum with more than one variant, a `Self` argument also needs a
`mismatch`, the value to return when `self` and the argument hold
different variants. That is an option, not
a limit: see [options.md](options.md).

## Methods that return `impl Trait`

- **An enum cannot forward a method that returns `impl Trait`**, at any
  depth of the return type. A `match` must return one type, and the
  variants' hidden types are usually different ones. Even where every
  variant reaches a target of one type, as variants routed to fields of
  the same type do, the attribute cannot tell: the type of a field or of
  a method's result cannot be read off the payload. The exception is
  `impl Future<Output = T>`, which is awaited like an `async fn`.
  Otherwise, return a concrete type or a boxed trait object. Where every
  variant does reach one type, write the method in a
  [partial impl block](partial-impl-blocks.md), through an accessor that
  lends the common target. The error begins with the method and its
  return type, "`edges` returns `impl Iterator<Item = u32>`", so you can
  find the method when the error lands on your attribute.
- **A method with a `Self` argument over several variants needs a
  `mismatch`, even where every variant reaches one type** and a hand would
  forward the two values. The attribute cannot tell that the targets
  agree. If the trait gives the method a body, you can leave it to that
  default with `#[dispatch(default)]` in a partial impl block. The
  default calls the forwarded methods on both values, so it looks at
  them, where a `mismatch` expression cannot.
- **A struct forwards any `impl Trait`.** It forwards to one field, so
  there is only one hidden type.

## Routes, pointers and `deref` variants

A [route](routes.md) is the steps from the payload to the target: `*`
(deref), `.field` or `.method()`. A `deref` variant is the route `*`.

- **A method step in a route takes no arguments.** `.second()` is a
  step; `.get(1)` is an error. Give the payload a method without
  arguments that returns the target, and route through that.
- **A variant reached through a route, `deref` included, cannot take part
  in a method that returns `Self`.** There is no way to put the result
  back behind the pointer, or back through the route. Drop the route on
  that variant (`deref` or `via`), or implement the method by hand.
- **Neither can a variant with other fields beside the marked one.** The
  macro has no values for the other fields, so it cannot build the
  variant around the result. Write the method in a
  [partial impl block](partial-impl-blocks.md). Where the method is
  under `*` with arms you write, write that variant's arm in the
  method's body instead.
- **A route that ends in a method call serves a method that borrows
  mutably only when a route is given for the mutable borrow**: through
  `&mut self`, `self: Pin<&mut Self>` or a `&mut Self` argument. The
  method call returns a value, handed over as it is, and the attribute
  cannot see whether it is a `&mut`. Give the route for a mutable borrow,
  `via_mut = ..` on the variant or the field, or `via_mut(Variant = ..)`
  after the trait, or route through the method's own mark. Otherwise you
  get an error that names `via_mut` and says which of the three borrows
  it is, or implement the method by hand.
- **`via_mut = route` after a trait is an error.** After a trait, a
  route is keyed by what it goes through: write `via_mut(Variant =
  route)`.
- **A variant and its marked field cannot both give `via_mut`.** One of
  them is the route; two would leave you guessing which wins.
- **A method's own mark takes `via`, not `via_mut`.** The method follows
  its own route whatever it borrows, and its receiver is beside the mark,
  so a second route would say nothing.
- **A route's method that returns its target by value serves `self`
  alone.** Under `&self` or `&mut self`, the arm hands the value where a
  reference is asked for, and rustc's mismatch ("expected `&_`") lands on
  the method's name in the route. By hand you could borrow the temporary,
  `&inner.parsed()`, which the attribute does not write. Implement the
  method by hand, in a partial impl block for a trait.
- **A `deref` variant over an `Rc`, an `Arc` or a `&T` cannot serve a
  method that borrows mutably.** Those pointers lend what they point at
  shared only. Hold a `Box` or a `&mut`.
- **An inherent method cannot return a place as `&mut` through such a
  variant** (an `Rc`, an `Arc` or a `&T`), for the same reason. Hold a
  `Box` or a `&mut`.
- **A trait method that takes `self` or a `Self` argument by value cannot
  be forwarded to a `deref` variant that holds anything but a `Box`.**
  The method takes its target by value, as its signature says, and a
  value cannot be moved out of an `Rc`, an `Arc` or a `&T`. You get the
  error on the payload, naming the variant whose value would move. Hold a
  `Box`, give the method a body, or implement the trait method by hand.
- **An inherent method's `value` or `field` under `self` or
  `self: Box<Self>` cannot move out of such a variant**, unless the
  return type borrows the place. For the same reason, you get the error
  on the payload, naming the variant. Hold a `Box`, or give the method a
  body.
- **A method that takes `self: Box<Self>` cannot be forwarded to such a
  variant.** There is no box to hand over. Hold a `Box`, give the method
  a body, or implement the trait method by hand.
- **Not a limit: an inherent method forwarded as a call (no `field` or
  `value`) under `self`.** Its arm is what you would write by hand,
  `(*inner).name(..)`, and the payload's method decides what moves. A
  payload method taking `&self` borrows what the variant points at. One
  taking `self` gets rustc's E0507. A reference it returns out of an
  `Rc` that the arm drops gets rustc's E0515.

For the moves above, the error also suggests the fix that fits the
method:

- for a method that lists its variants and has a body for the rest, the
  error suggests moving the variant into that body;
- for a method under `*` whose body has arms you write, the error
  suggests writing the variant's arm there.

## Trait objects and `Self: Sized`

- **A method that requires `Self: Sized` cannot be forwarded to a `deref`
  variant that holds a trait object.** A trait object is not `Sized`, so
  the method cannot be called on it. Leave the method to the trait's
  default with `#[dispatch(default)]` in a
  [partial impl block](partial-impl-blocks.md); the rest is forwarded.
- **Where the pointer implements the trait itself, hold it without
  `deref`.** `Box<dyn Iterator>` and `&mut dyn Iterator` implement
  `Iterator`, so a plain variant holding one gets every method forwarded
  to it, with no partial impl block. `deref` stays the way for a trait
  the pointer does not implement, such as your crate's own
  `Box<dyn Shape>`.
- Every method of `whichever::foreign::Iterator` except `next`,
  `size_hint` and `nth` has the `Self: Sized` bound.

## Associated types and consts

- **An associated type or const needs a variant that can supply it in
  every build.** A variant under `#[cfg]` may be compiled out, and the
  type of a target reached through a field or a method cannot be named.
  So when every variant is one or the other, no variant can supply the
  item, and you get an error on the enum for each such item. Set it on
  the enum with an [override](glossary.md#override), `Tag = ..`. The
  same goes for a struct whose field is reached through a field or a
  method: set the associated type on the struct.
- **An override, `Name = Type`, converts what a method returns, not an
  argument that uses the overridden type.** The argument is handed to
  the payload as it is. So the method compiles only where every
  payload's own type is the override's; elsewhere, you get a type error
  from rustc in that arm. The methods of `foreign::Iterator` that take a
  closure over `Self::Item` are such methods under `Item = Wide`.
  Restate the trait with only the methods to forward, or leave the
  method to the trait's default with `#[dispatch(default)]` in a partial
  impl block.
- **An enum's generic associated type comes from a partial impl
  block.** It cannot come from the first variant: nothing could check
  that the variants agree on it for every argument. No option on the
  attribute gives it either. Write `type Item<'a> = ..;` in a
  `#[whichever::dispatch] impl` block. A struct takes it from its field's
  type, except through a route, where the field's type cannot be named.
- **A public impl cannot take an associated type from a private type.**
  The attribute writes the type through the type it comes from,
  `type Item = <Inner as Store>::Item;`: the field's type on a struct,
  the first variant's payload on an enum. An associated type is part of
  the impl's public face, so where the impl is public and `Inner` is
  private, rustc refuses that line with E0446, "private type `Inner` in
  public interface". The impl is public when the struct or enum is `pub`
  and so is the trait; for a [restatement](glossary.md#restatement), that
  is the trait it restates, such as `core::future::Future`. A hand writes
  the type itself, `type Item = u32;`, which the attribute does not know,
  and a macro cannot see that a type is private, so the error is rustc's.
  Write the type yourself: with an [override](glossary.md#override) on
  the attribute, `#[whichever::dispatch(Store, Item = u32)]`, or in a
  [partial impl block](partial-impl-blocks.md), `type Item = u32;`, which
  a generic associated type needs. The methods, consts and functions
  without a receiver are forwarded as usual.
- **An associated const is checked against every variant only in some
  cases.** An associated const is taken from the first variant without
  a check when:
  - its type is anything but an integer, a float, `bool`, `char` or
    `&str`;
  - or the enum has a type or const parameter.

  And a variant reached through a field or a method is left out of the
  check: its const is not compared with the first variant's.
- **A projection through a trait parameter with several bounds cannot
  be qualified at the enum.** With `F: Format + Clone`, `F::Value` has
  no single bound to say which trait `Value` belongs to. Write
  `<F as Format>::Value` in the trait. The error names the method, type
  or const that uses the projection, "`encode` names `F::Value`", since
  it may land on your attribute when the trait is in another crate.
- **A partial impl block cannot declare an associated type or const
  under `#[cfg]`.** The forwarded methods convert into the type in every
  build, so it must exist in every build. Put the whole block under the
  `cfg`, with a second block for the other builds.

## Forward to every variant, with arms of your own

Under `#[dispatch(*)]` a method is forwarded to every variant. Its body
may be one `match self` with arms for some variants, written by path,
`Self::Name(..) => ..`. Those are the arms the enum handles itself; every
other variant is forwarded. See
[partial-impl-blocks.md](partial-impl-blocks.md#forward-to-every-variant-but-a-few)
and [inherent-methods.md](inherent-methods.md#forward-to-every-variant-but-a-few).

- **A method under `*` cannot be forwarded to a variant without a
  payload.** You get the error on the method, naming the variant. Write
  that variant's arm in the method's body, as one `match self` with
  `Self::Empty => ..`. Where the method cannot take such an arm (the
  next two bullets), list the variants that have a payload in
  `#[dispatch(..)]` and give the method a body for the rest.
- **A trait method with a `Self` argument cannot have arms you write
  yourself under `*`.** The `Self` argument is matched beside `self`,
  and an arm you write would be for `self` alone. List the variants in
  `#[dispatch(..)]` and give the method a body for the rest. An inherent
  method passes a `Self` argument on as it is, so this does not apply to
  it.
- **A method with a reference receiver cannot have arms you write
  yourself under `*` when every variant of the enum is under
  `#[cfg]`.** That covers `&self` and `&mut self`, plain or pinned. Such
  a method is matched as `match *self` with `ref` bindings, and the arms
  are written for `match self`. List the variants in `#[dispatch(..)]`
  and give the method a body for the rest.
- **A body under `*` must be one `match self`.** Any other body would
  never run, because every variant is forwarded, so you get an error. A
  body with code around its `match self`, such as a check before it, is
  told so: the attribute writes the whole body, and there is no place in
  it for that code. Keep the code in a method without a mark, and move
  the `match` into an inherent method marked `#[dispatch(*, call =
  name)]` that the first one calls. See
  [inherent-methods.md](inherent-methods.md#code-around-the-match).
- **Each arm you write names its variants by path, `Self::Name(..)`.**
  An arm that names none, `_` or a binding, is an arm for every other
  variant, and that is what a list of variants with a body already
  says. So you get an error. List the forwarded variants in
  `#[dispatch(..)]` instead, and make that arm's result the method's
  body.

## Partial impl blocks

A [partial impl block](partial-impl-blocks.md) is a trait impl with
`#[dispatch]` on it: you write some items, and the rest are forwarded.

- **An option of a trait's impl goes after the trait, or on the block's
  attribute.** An override (`Name = ..`), `mismatch(..)` or `via(..)` on
  an enum's or a struct's attribute that lists no trait would be read by
  no impl, so you get an error on the option. Write it after the trait,
  `#[whichever::dispatch(Trait, mismatch(..))]`, or on the attribute of
  the partial impl block that implements the trait. Where the enum or the
  struct lists exactly one trait on its own attributes, the option is
  read beside that trait as well, so the error stands alone. A name close
  to one of the enum's or the struct's own options, `form = false`, is
  reported as that option misspelled, and is not read.

- **A macro invocation in a partial impl block is not read.** The items
  it writes could not be told apart from the ones to forward, so you get
  an error. Write the items out in the block.
- **A macro invocation under `#[cfg]` gives an error only where the
  `cfg` is on.** Where it is off, the invocation is not in the block.
  The block is read without it and forwards as usual, as it does for any
  item of the block that cannot be read.
- **A mark names a method the trait has.** A marked method is not
  written into the impl as it stands: the impl is written from the
  trait's methods, each looked up in the block. So rustc never sees the
  name on a mark, and a mark for a method the trait renamed or removed
  would apply to nothing, losing its body and leaving the method you
  meant forwarded. A mark on a name the trait has in no build gets an
  error on the method's name, with "did you mean" where a method of the
  trait is a typo away, and the impl is still written without the mark.
  Correct the name, or drop the mark. A mark for a method the trait has
  under a `#[cfg]` that is off in this build is no error: the carrier
  macro names the methods each build leaves out, and the mark is passed
  over. Behind a carrier macro written by an older `whichever`, it is
  the error; see [`#[cfg]`](#cfg). Over a restatement, the trait is the list the
  restatement gives: drop a `#[dispatch(default)]` for a method it does
  not list, which is left to the trait's default already, and add a
  method you mark to forward to the list
  ([restatements.md](restatements.md#marks-in-a-block-over-a-restatement)).
- **A method is written in full or marked, not both, in any one build.**
  A method written without a `#[cfg]` is the block's in every build, so
  a mark of the same name, of any kind and under a `#[cfg]` or not, has
  no build left to apply to. Without an error it would be ignored without
  a word, where two methods of one name written by hand are rustc's E0201, "duplicate
  definitions". You get an error on the mark's method name, and the impl
  is still written with your method, so the error is the only one. Drop
  the mark or the method, or put the method under a `#[cfg]` the mark is
  not under: one method per build is right, and the mark applies in the
  builds the written method leaves. For a method and a mark both under a
  `#[cfg]`, see [`#[cfg]`](#cfg), and
  [A method is written in full or marked, not both](partial-impl-blocks.md#a-method-is-written-in-full-or-marked-not-both).
- **`forward(..)` goes on a partial impl block's attribute.** It lists
  the methods the block forwards as they are, so that the block accounts
  for every method of the trait. The enum's or the struct's own
  attribute forwards every method and has no block to account for, so
  `forward(..)` there is an error on `forward`, and the impl is written
  without it. Put it on the attribute of the partial impl block that
  implements the trait, or leave it off.
- **`forward(..)` accounts for methods only.** Associated types and
  consts need no entry and are not checked: an override or the first
  variant supplies them as before.
- **Over a restatement, `forward(..)` sees only the methods the
  restatement lists.** The trait the block reads is the restatement, so
  a method the real trait has and the restatement does not list is
  neither required in the block nor reported when the real trait gains
  it; it is left to the real trait's default. An entry for such a method
  is an error that says to list it in the restatement to forward it. See
  [Account for every method with `forward(..)`](partial-impl-blocks.md#where-the-option-goes).

The `#[cfg]` rules for the other items a block cannot read are under
[When and where you see the error](#when-and-where-you-see-the-error).

## Inherent methods

- **On an enum, an inherent method without a receiver cannot be
  forwarded.** It has no value to match on, so there is no variant to
  forward to. Leave the `#[dispatch(..)]` off and give it a body: methods
  without one are left alone. A struct forwards it to its field's type.
- **An inherent method cannot list a variant without a payload.** There
  is nothing in it to forward to. Leave the variant out of the list; it
  runs the method's body.
- **A forwarded parameter is a plain name.** A pattern, such as
  `(x, y): (u32, u32)`, is an error, because the arm passes each
  parameter on by its name. Take the value as one named parameter,
  `point: (u32, u32)`. A parameter that
  [`call = name(a, b)`](inherent-methods.md#call--namea-b-hand-on-the-parameters-you-name)
  leaves out is not handed on, so it may be a pattern.
- **`call = name(a, b)` names parameters of the method.** One list is
  the call of every forwarding arm, so an argument is a parameter the
  method has, by its name. Any other name is an error on the argument,
  which ends in one of four ways: "did you mean" a parameter whose name
  is close; the name is part of a parameter written as a pattern, which
  has no name of its own to hand on; the method's parameters, listed;
  or that the method has none to hand on. Name a parameter, or take the
  value as one named parameter.
- **`self` is not listed in `call = name(a, b)`.** Every arm makes the
  call on the payload, and the list is what the call is handed after it.
  You get an error on `self`. Leave it out.
- **An argument of `call = name(a, b)` is not an expression.** The
  attribute is not a place to write code, and one list serves every
  arm, so `call = describe(!quiet)` is an error on the argument. Compute
  the value in a method written without a mark, and pass it to the
  marked one as a parameter: one more call and no second `match`. See
  [Code around the `match`](inherent-methods.md#code-around-the-match).
- **`with` takes the path of a function, not a closure.** `with` calls
  that function on each arm's result. Write a helper function instead,
  generic over the result when the payloads' results differ.
- **Another crate's enum or struct gets no inherent block.** The language
  allows an inherent impl only in the type's own crate, so a
  [restated](restatements.md#enums-from-other-crates) enum or
  [struct](restatements.md#structs-from-other-crates) cannot have one.
  Forward through a trait of your crate, or write free functions.

The other limits of [inherent methods](inherent-methods.md) sit with the
topic they touch:

- the `with = Some` lift over a doubly wrapped `Self`, under
  [`Self` in arguments and return types](#self-in-arguments-and-return-types);
- `value`, `field` and `&mut` places through a shared pointer, under
  [Routes, pointers and `deref` variants](#routes-pointers-and-deref-variants);
- an inherent method of a struct, under [Structs](#structs);
- the `#[cfg]` rules for a method of an inherent block, under
  [When and where you see the error](#when-and-where-you-see-the-error).

## Structs

A [dispatch struct](glossary.md#dispatch-struct) forwards a trait to one
of its fields. See [structs.md](structs.md).

- **A dispatch struct needs a field.** A unit struct has nothing to
  forward to. Give it the field that implements the trait.
- **A dispatch struct with several fields marks the one to forward to.**
  Mark it with `#[dispatch]`, or list the trait on it,
  `#[dispatch(Trait)]`. Otherwise the attribute cannot tell which field
  is meant, and you get an error. The impl is still written, around no
  field, so you get the one error and no follow-on errors. The same
  holds for a trait listed on two fields and for two fields marked bare.
  When a field is a pointer to the [target](glossary.md#target), such as
  `inner: Box<dyn Shape>`, mark it `#[dispatch(deref)]`, which forwards
  to what the pointer points at. The error names that mark when a field
  is a `Box`, an `Rc`, an `Arc` or a reference to the target. A field
  that points at a string or a slice, such as `label: &'static str`, is
  a label or a buffer, so the error does not name it. A bare
  `#[dispatch]` on a pointer is not refused, because the pointer may
  implement the trait itself, as `Box<dyn Iterator>` does.
- **A dispatch struct with other fields beside the marked one cannot
  forward a method that returns `Self`.** The macro has no values for
  the other fields, so it cannot build the struct around the result.
  Write the method in a [partial impl block](partial-impl-blocks.md).
- **A trait is forwarded to one field.** A method of a partial impl
  block that names another field, or a route on the attribute keyed by
  another field, `via(holder = ..)`, is an error. To forward the trait
  to that field, list the trait on it, `#[dispatch(Trait)]`.
- **An inherent method of a dispatch struct forwards to one field,
  `#[dispatch(square)]`.** Every value holds every field, so a second
  field in the list would be an arm no value reaches, and you get an
  error. Write a method that needs two fields by hand.
- **On a struct whose fields all list their traits, `#[dispatch(*)]` on
  an inherent method names no field.** `*` means the field marked with
  a bare `#[dispatch]`, and there is none. Mark the field to forward to
  with a bare `#[dispatch]`, or name it on the method,
  `#[dispatch(field)]`.
- **A dispatch struct whose one field is named,
  `struct Named { shape: Square }`, cannot forward a method that returns
  `Option<Self>` or `Result<Self, E>`.** Inside an `Option` or a
  `Result`, the value is rebuilt with a path, and no path builds such a
  struct. Make it a tuple struct, `struct Named(Square);`. A method
  returning plain `Self` is fine either way: the braces rebuild it.
- **A field lists a trait exactly as the impl's home spells it.** The
  home is the struct's attribute or a partial impl block's header. A
  macro cannot resolve names, so it compares spellings. A home whose
  trait no field lists as it is spelled there, next to a field that
  lists the same name another way, is an error. Another way means more
  or fewer path segments, `Catalog` and `traits::Catalog`, or with or
  without its generic arguments, `Encoder` and `Encoder<F>`. Spell it as
  the home does. The impl is still written for that field, so you get no
  follow-on errors.
- **Two different traits with the same name look like one.** A `Named`
  and a `wire::Named` are taken for one name spelled two ways. Import one
  of them under another name to tell them apart.
- **A field's trait a typo away from a home's is taken for a typo.** A
  home whose trait no field lists, next to a field that lists a trait the
  struct's attribute does not name, on the same path and one edit away,
  or two between names of five letters or more, as `YoutubeUrAlg` for
  `YoutubeUrlAlg`, gets an error on the field that asks whether the
  home's trait was meant. Without it the home's trait would quietly go to
  the bare field. The impl is still written for that field, so you get
  no follow-on errors. The struct does not see its partial impl blocks,
  so a block's trait that close to a trait the bare field takes, as
  `Decoder` beside `Encoder`, is taken for a typo too. Write the block's
  trait with a path in front, `self::Decoder`, on the field and in the
  block's header. A struct of one field is not asked, since its field
  takes every trait.
- **A method without a receiver is the field type's only where the struct
  names that type**: the one field or the marked one, directly or through
  `deref`. These are left as on an enum:
  - a function that takes a `Self` argument, which is unwrapped beside a
    receiver only;
  - a function over a field that holds a trait object, which has no
    function to call without a value;
  - a function over a field reached through a field or a method, whose
    type the struct does not say.

  A provided one is left to the trait's default. A required one is an
  error: give it a default body, or write it in a partial impl block. An
  inherent one is an error that asks for a body. `-> Self` is built only
  around a struct with no other field.
- **`field` and `value` on an inherent method without a receiver are an
  error.** There is no value whose field they could hand over.
- **A struct takes no conversion options.** `from`, `try_from` and
  `into` are options of an enum; a struct gets no conversions, so they
  are an error on it.
- No error: a field's mark for a trait that no home implements, unless
  it is a typo of a home's trait, as above. The struct does not see its
  impl blocks, so it cannot tell. The trait's first use says that the
  impl is missing.

## Conversions

The `From`, `TryFrom` and `into` impls belong to the enum and are written
once, whatever attributes it has. See [options.md](options.md).

- **`from = true` on one of the enum's attributes and `from = false` on
  another contradict each other.** You get the error on the later one.
  Give `from` one value, or write it once.
- **An `into` target can be written only once**, whether on two of the
  enum's attributes or twice on one. It would be the same
  `From<Enum> for Target` written twice. You get the error on the second.
  Write each target once.
- **A payload that is a type parameter of the enum gets no `From`.**
  `From<T>` would overlap the `From` impls of the other variants. Add
  `from = false` on the enum, or `#[dispatch(from = false)]` on that
  variant.
- **Nor does it get `TryFrom` under `try_from`.** `TryFrom<Enum> for T`
  would implement a foreign trait for a type parameter, which the orphan
  rules forbid. Add `#[dispatch(try_from = false)]` on that variant.
- **A payload that is an associated type of a type parameter,
  `Out(S::Out)` or `Out(<S as Source>::Out)`, gets no `From`, even when
  it is the only variant.** `S::Out` may be any type, the enum itself
  included, so `From<S::Out>` would overlap `core`'s `From<T> for T`. A
  hand cannot write that impl either. Add `from = false` on the enum, or
  `#[dispatch(from = false)]` on that variant.
- **Nor does it get `TryFrom` under `try_from`.** For the same reason,
  `TryFrom<Enum> for S::Out` would overlap the `TryFrom` that `core`
  implements for every type. Add `#[dispatch(try_from = false)]` on that
  variant.
- Not a limit: a projection from a type that is not a type parameter,
  such as `<Fixed as Source>::Out`. rustc can name that type, so the
  payload gets its `From` and `TryFrom` like any other.
- **The `From` impls reach one level.** An enum held by another gives the
  outer enum `From<Inner>`, and nothing for the inner enum's payloads,
  because the outer attribute cannot see what the inner enum holds. Write
  one blanket impl, `impl<T> From<T> for Outer where Inner: From<T>`, with
  `#[dispatch(from = false)]` on the variant, as
  [options.md](options.md#an-enum-inside-an-enum) shows. It fits one inner
  enum per outer enum, and not an inner enum of another crate beside a
  direct payload of another crate.
- **`into = Target` needs every variant to hold a payload.** It converts
  every variant's payload, so a variant without one, or with other
  fields beside its payload, is an error. Write the `From<Enum> for
  Target` impl by hand instead. `#[dispatch(from = false)]` does not take
  a variant out of `into`, because `into` has to cover every variant, so
  it is no way around this error.
- **A restated enum takes no conversion options**, not even
  `from = false`. `From`, `TryFrom` and `into` would implement a foreign
  trait for another crate's type, which the orphan rules forbid, so it
  gets no conversions at all. Leave the options off. A restated struct
  gets the error any struct gets for them.
- **`remote` goes on the enum's or the struct's own attribute.** It
  restates the type, and a partial impl block's attribute takes the
  trait's options only, so `remote` there is an error.
- **A restated struct's pattern ends in `..`**, so a field the
  restatement leaves out is not caught. `-> Self` built around a struct
  that has such fields fails against the real struct.

## `#[cfg]`

- **A `mismatch` on the enum lists a method the trait has in every
  build.** A method the trait declares under a `#[cfg]` that is off is
  not in that build's trait, so the option names nothing and you get an
  error. Put the mismatch on the trait method,
  `#[dispatch(mismatch = ..)]`, which travels under the method's `cfg`.
  For another crate's trait, write the enum's attribute twice, under
  `cfg_attr` with the trait's predicate.
- **A mark for a method the trait leaves out needs a carrier macro
  written by this `whichever` or a later one.** The carrier macro names
  the methods each build of the trait leaves out, so a mark written
  without a `#[cfg]` for a method under a `#[cfg]` that is off is passed
  over in that build. A carrier macro written by an older `whichever`
  does not name them, so there such a mark cannot be told from a
  misspelt one, and you get an error on the method's name. Put the mark
  under the same `#[cfg]` as the trait method; for a feature of the
  trait's crate, a feature of your crate that turns it on,
  `purge = ["service/purge"]`. Or build the trait's crate with this
  version of `whichever`. Associated types and consts are not named this
  way, only methods. A method written in full is emitted as written, so
  it needs the trait method's `#[cfg]` in any case, or rustc gives
  E0407. See
  [A trait method under `#[cfg]`](partial-impl-blocks.md#a-trait-method-under-cfg).
- **An entry of `forward(..)` for a method the trait leaves out needs a
  carrier macro written by this `whichever` or a later one**, for the
  same reason. With one, the entry is passed over in the builds without
  the method. Behind an older carrier macro, it is an error on the entry,
  ending "a method under a `#[cfg]` that does not hold in this build is
  marked in the block under that `#[cfg]`, until the trait's crate is
  built with this `whichever`". Take the entry out and mark the method in
  the block under the trait method's `#[cfg]`, or build the trait's crate
  with this version of `whichever`. See
  [`forward(..)` and `#[cfg]`](partial-impl-blocks.md#forward-and-cfg).
- **Under `forward(..)`, an item under a `#[cfg]` leaves its method
  forwarded in the other builds only if the list names it.** With the
  list, a block forwards what the list names and what it marks, and
  nothing else, so that nothing is forwarded that nobody named. Where
  the item's `#[cfg]` is off, a provided method the list does not name
  runs the trait's default, as in a hand-written impl. A required method
  has no body there, and that is an error on the item in those builds:
  "`get` has no default body in `Store`, and this block holds it under a
  `#[cfg]` only, so the other builds have nothing for it; list it in
  `forward(..)` to forward it there, or write it for them too". A
  hand-written impl gets rustc's E0046 in the same builds. List the
  method to forward it there, or write it for the other builds too. See
  [`forward(..)` and `#[cfg]`](partial-impl-blocks.md#forward-and-cfg).
- **A `#[dispatch(default)]` beside a method of its name written in full
  is seen only under the same `#[cfg]`, spelled the same.** A macro
  cannot evaluate a predicate, so the attribute compares their spelling.
  `#[dispatch(default)]` under the very `#[cfg]` the written method is
  under is an error on the mark. A mark that forwards, `*` or a list of
  variants, under a `#[cfg]` that overlaps the written method's gets
  rustc's own E0201, "duplicate definitions", on both methods, in
  exactly the builds that have both. What is left unseen is
  `#[dispatch(default)]` under a `#[cfg]` that overlaps the written
  method's without being spelled the same, `unix` against
  `not(windows)`: it writes nothing, so in the builds that have both,
  your method stands and the mark does nothing. Write the two under
  predicates that cannot both hold, such as `#[cfg(unix)]` and
  `#[cfg(not(unix))]`. See
  [A written method and a mark under `#[cfg]`](partial-impl-blocks.md#a-written-method-and-a-mark-under-cfg).
- **A trait's items carry at most seven distinct `#[cfg]` predicates**,
  and you get the error on the eighth. The carrier macro is written once
  per combination of them, so each predicate doubles the copies of it
  that the trait's crate builds, on every build of that crate. Only that
  crate pays: a crate that dispatches the trait reads the one copy its
  `cfg` leaves. Combine the predicates, or move the items under the
  eighth to a trait of their own. `cfg(test)` counts like any other
  predicate, because the trait's crate may dispatch the trait in its own
  tests, and there the carrier macro has to hold the test-only items.

- **A mark cannot go under `cfg_attr`.** That covers
  `#[cfg_attr(feature = "x", dispatch)]` on a struct's field, a variant, a
  variant's field or a method of a block. An attribute macro is handed its
  item before a `cfg_attr` inside the item is decided, and a macro cannot
  decide a predicate itself, so such a mark would be read in no build. You
  get an error on the mark, and the item is read as if the mark were
  plain, so nothing else follows. Instead:
  - a struct marks its field in every build, with a bare
    `#[whichever::dispatch]` beside the trait's attribute under
    `cfg_attr` (see [structs.md](structs.md#a-trait-in-some-builds-only));
  - a variant or a method whose mark differs between builds is written
    twice, under `#[cfg(..)]` with the mark and under `#[cfg(not(..))]`
    without it.

An associated type or const under `#[cfg]` in a partial impl block is
under [Associated types and consts](#associated-types-and-consts).

## Names, scope and imports

- **The types in the trait's signatures must be in scope where the enum
  is**, as for a hand-written impl. They are written into the enum's
  module. Paths that start with `crate::` are rewritten to the trait's
  crate; `super::` and `self::` paths are not.
- **They must also be nameable from the enum's module.** A private alias
  or type in a signature limits the trait to its own crate.
- **The attribute does not import them for you.** A glob import written
  around the impl would shadow the enum module's own names. A glob import
  of the trait's crate in the enum's module, `use trait_crate::*;`,
  brings them in, and the module's own names still win over it. To keep
  the glob out of the enum's file, put it in a module that writes one
  empty [partial impl block](partial-impl-blocks.md) per trait,
  `#[whichever::dispatch] impl Client for ClientWrapper {}`, with the
  payload types imported there by name.
- **A private glob import must not bring the trait's own name back into
  the trait's module.** An example is `use crate::prelude::*;` at a crate
  root whose prelude re-exports a trait declared there. It makes the
  carrier macro's re-export ambiguous to rustc
  (`ambiguous_import_visibilities`, an error under
  `#![deny(future_incompatible)]`). Declare the trait in a module of its
  own and re-export it, or import the prelude's items by name there.
- **Marking a published `pub` trait adds a macro of the trait's name to
  the crate's public macro namespace.** The carrier macro is re-exported
  beside the trait under the trait's name, so `pub use traits::Shape;`
  exports the macro with the trait, and a glob import brings in both. A
  crate that uses the trait and also imports another macro called
  `Shape`, such as a derive, stops compiling once the trait is marked,
  with no change on its side:
  - two named imports, `use shape_derive::Shape;` and
    `use shapes::Shape;`, give
    ``error[E0252]: the name `Shape` is defined multiple times``, with the
    note that `Shape` "must be defined only once in the macro namespace
    of this module";
  - two glob imports, `use shape_derive::*;` and `use shapes::*;`, give
    ``error[E0659]: `Shape` is ambiguous`` where the name is used, "ambiguous
    because of multiple glob imports of a name in the same module".

  In the crate that uses the trait, name the other macro by its path,
  `#[derive(shape_derive::Shape)]`, and drop its `use`. Beside two globs,
  importing the other macro by name, `use shape_derive::Shape;`, also
  works, because a named import wins over a glob. A library that
  dispatches the trait only in its own crate can leave the trait
  unmarked and restate it crate-privately instead; see
  [Keep a `pub` trait's carrier macro in its crate](restatements.md#keep-a-pub-traits-carrier-macro-in-its-crate),
  which also says what that costs a struct that forwards everything.

## Lints

- **A lint attribute on the enum does not reach the impls written next to
  it**, just as it would not reach a hand-written impl. Put `#[allow]` on
  the trait method, on a partial impl block, or on the module.

## The carrier macro

The [carrier macro](glossary.md#carrier-macro) is the hidden macro
`#[dispatchable]` leaves next to the trait, holding its signatures.

- **A macro invocation inside a `#[dispatchable]` trait is not read.**
  The carrier macro holds the trait's items as they are written, and the
  items a macro would write are not among them, so they cannot be
  forwarded. The error names the trait and the macro, "`Shape` invokes
  `more!` among its items". Write the items out in the trait. A mark or
  a `forward(..)` entry in a partial impl block that names no method the
  trait writes out is then passed over, since the macro may declare that
  method, so this error is the only one.
- **One `macro_rules!` may emit a `#[dispatchable]` trait in several
  modules only when at least one token of the trait comes from the
  invocation**, such as its name or a method's name. A trait written out
  in full in the macro's body gets the same carrier macro name at every
  invocation, and rustc says the name is defined multiple times. Give
  each invocation its own name with `#[dispatchable(name = ..)]`, for
  example `#[dispatchable(name = tokio)]`.

## When and where you see the error

Everything the attribute cannot forward gets a one-sentence error on the
offending trait item or variant; [`tests/ui`](../tests/ui) has all of
them. These rules decide where and when you see it:

- **An error about one variant follows that variant's `#[cfg]`.** That
  covers both the variant's form and the way a method reaches it. A
  variant that is compiled out is no error, as a hand-written arm for it
  would not exist either.
- **Each variant a method cannot reach gets an error of its own.** So you
  see every variant to fix at once, each by name.
- **An error about a method of an inherent `#[dispatch]` block follows
  that method's own `#[cfg]`.** That covers a method without a receiver,
  a mark that cannot be read, and a method without a body and without a
  mark. A method that is compiled out is no error, as a hand-written
  method under that `cfg` would be absent.
- **Tokens in an inherent block that are not a method give an error in
  every build**, since there is no method whose `cfg` they could follow.
- **An item of a partial impl block that cannot be read also follows its
  own `#[cfg]`.** That covers a method without a body and without a
  mark; a mark that does not parse, carries an inherent method's option,
  or stands next to a second mark; `#[dispatch(default)]` on a method
  with a body; a mark on a name the trait does not have; a mark beside a
  method of its name written in full, which follows the mark's `#[cfg]`;
  and a macro invocation. Where the `cfg` is off, the block is read without the item
  and forwards as usual.
- **The errors of a block's `forward(..)` are on the list, in every
  build.** A method the block does not write, mark or list is one error
  on `forward`, naming every such method; an entry that names no method,
  is listed twice, or names a method the block writes or marks without a
  `#[cfg]` is an error on that entry. A method written or marked under a
  `#[cfg]` of the block's own accounts for its name in every build, since
  features are unified across a build and counting per build could make
  a method missing with no edit to the block. A listed method that
  cannot be forwarded gets its error on its name in the list. The impl is
  still written: a provided method the block leaves out stays at the
  trait's default, and a required one is forwarded so that the impl is
  whole. So each error is the only one.
- **Under `forward(..)`, a required method the block holds under a
  `#[cfg]` only, and does not list, is an error where that `#[cfg]` is
  off**, on the item. It follows the item's `#[cfg]` the other way round:
  it is in the builds that leave the item out.
- **A rejected enum is still emitted**, so the derives, `use`s and impl
  blocks around it still compile.
- **A trait method that cannot be forwarded is still written, with the
  error as its body.** So the impl is complete and the calls to it
  resolve.
- **An associated type or const that no variant can supply is still
  written, holding the error.** Again, the impl is complete. Together
  with the two bullets above, this means you get no follow-on errors.

## Errors that are not limits

Most of these errors come from rustc, about the code the attribute
wrote. They read as they would on a hand-written impl.
[troubleshooting.md](troubleshooting.md) has a full entry for each:

- **E0061, E0308 or E0382 on an argument inside `call = name(..)`**: the
  call the mark writes in full hands the payloads' method too many or
  too few arguments, one of the wrong type, or one value that is not
  `Copy` twice (a `Copy` value or a shared reference may be named
  twice). rustc
  judges it as it would the same arm written by hand. A parameter the
  call leaves out and nothing reads gets rustc's `unused_variables`
  warning, also as by hand.

- **"cannot find macro `Shape` in this scope"** at the enum: the trait is
  not marked `#[dispatchable]`, or the trait (which carries the macro) is
  not imported where the enum is.
- **A `std::`, `core::` or `alloc::` path in `#[dispatch]`** gets an
  error of its own, naming the `whichever::foreign` restatement or the
  `remote` restatement to write instead.
- **"cannot find `Trait` in `other`"** on `#[dispatch(other::Trait)]`
  (older Rust, such as 1.88, words it "could not find `Trait` in
  `other`") means the same for a trait of another crate: restate it with
  `remote`.
- **The same words on a partial impl block over another crate's enum**,
  `#[whichever::dispatch] impl Local for other::Enum {}`, mean one of two
  things:
  - the enum has no `#[whichever::dispatch]`, and only its own crate can
    add it;
  - or the enum is another crate's, and you restate it with `remote`
    ([Enums from other crates](restatements.md#enums-from-other-crates)).
- **A carrier macro "defined multiple times"**: one `macro_rules!` emits
  the same `pub` trait, written out in full, in two places, so both get
  the same carrier macro name. `#[dispatchable(name = tokio)]` names the
  macro explicitly and tells the two apart. See
  [The carrier macro](#the-carrier-macro).
