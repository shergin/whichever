# Troubleshooting

You have a compiler error and want to know what it means and what to do.
Find the message below; each entry gives the cause and the fix.

How errors work in this crate:

- When you ask for something `whichever` cannot forward (a
  [limit][limits]), you get a one-sentence error on the item at fault,
  usually saying what to do instead.
- Everything else is rustc reporting on the generated impl, exactly as it
  would on the same impl written by hand.
- The rest of the enum still compiles, so you see the error for the
  thing to fix, and no wall of follow-on errors.

In the messages below, `Shape`, `Any`, `Circle` and the like are the
names from the failing example; your error shows your own names.

On this page:

- [At the enum's `#[dispatch(..)]`](#at-the-enums-dispatch)
- [Inside the generated impl](#inside-the-generated-impl)
- [On a variant](#on-a-variant)
- [On a struct](#on-a-struct)
- [On a trait method](#on-a-trait-method)
- [Conversions](#conversions)
- [At the trait](#at-the-trait)
- [In `Cargo.toml`](#in-cargotoml)
- [It compiles, but does something else](#it-compiles-but-does-something-else)
- [Still stuck?](#still-stuck)

## At the enum's `#[dispatch(..)]`

### "cannot find macro `Shape` in this scope"

```text
error: cannot find macro `Shape` in this scope
```

**What it means.** `#[dispatch(Shape)]` reads the trait's signatures from
its [carrier macro][glossary-carrier-macro], a hidden macro with the
trait's name. rustc cannot find that macro where the enum is, for one of
two reasons:

- The trait is not marked `#[whichever::dispatchable]`. rustc then adds a
  note: ``= note: `Shape` is in scope, but it is a trait, not a macro``.
- The trait is not imported where the enum is. The trait carries the
  macro, so importing one imports both. rustc then usually suggests the
  `use` line.

**The fix.** Put `#[whichever::dispatchable]` on the trait, or import the
trait in the enum's module, as in `use crate::shapes::Shape;`.

If the trait is not yours, see the entries after the next.

### "cannot find macro `Wrapper` in this scope" on a partial impl block

```text
error: cannot find macro `Wrapper` in this scope
   = note: `Wrapper` is in scope, but it is a struct, not a macro
```

For an enum, the note ends "it is an enum, not a macro". The error points
at the type in the block's header, `impl Shape for Wrapper {}`, and is
often followed by "no method named `area` found".

**What it means.** The name in the error is the struct's or the enum's,
not the trait's. A [partial impl block][partial-impl-blocks] reads the
struct's or the enum's definition from a hidden macro with the type's
name, which `#[whichever::dispatch]` on the type leaves next to it. The
type has no `#[whichever::dispatch]`, so there is no such macro. (When
the trait is the one without `#[whichever::dispatchable]`, the error
names the trait instead; see the entry above.)

**The fix.** Put `#[whichever::dispatch]` on the struct or the enum the
block implements the trait for:

```rust
#[whichever::dispatch]
pub struct Wrapper {
    inner: Square,
}

#[whichever::dispatch]
impl Shape for Wrapper {}
```

If the type is another crate's, see "cannot find `Trait` in `other`"
below.

### "an attribute names one trait"

```text
error: an attribute names one trait, and the options after it are that trait's; give `Drawable` an attribute of its own, `#[whichever::dispatch(Drawable)]`
```

It points at the traits after the first, as in
`#[whichever::dispatch(Shape, Drawable)]`. With more than one, it says
"give `Drawable` and each trait after it an attribute of its own".

**What it means.** An attribute dispatches one trait, and the options
written after it are that trait's. A list of traits, as `enum_dispatch`
and other crates write it, would leave unclear which trait an option is
for. Each listed trait still gets its impl, so this error is the only
one, and the uses of the traits compile.

**The fix.** Give each trait an attribute of its own, on the enum or on
the struct:

```rust
#[whichever::dispatch(Shape)]
#[whichever::dispatch(Drawable)]
pub enum AnyShape { /* .. */ }
```

### "`std::fmt::Display` is not `#[dispatchable]`"

```text
error: `std::fmt::Display` is not `#[dispatchable]`; dispatch `whichever::foreign::Display` if it is one of the traits `whichever` declares, or restate the trait with `#[whichever::dispatchable(remote = std::fmt::Display)]`
```

**What it means.** You wrote a `std::`, `core::` or `alloc::` path in
`#[dispatch]`. Traits from the standard library carry no carrier macro,
so `whichever` tells you directly instead of letting rustc fail to find
one.

**The fix.** Use the restatement that ships in `whichever::foreign`, such
as `#[whichever::dispatch(whichever::foreign::Display)]`, or restate the
trait yourself with `remote`. See
[Traits, enums and structs from other crates][restatements].

### "cannot find `Trait` in `other`"

```text
error[E0433]: cannot find `Plain` in `otherlib`
  |                                 ^^^^^ could not find `Plain` in `otherlib`
```

Older Rust versions, such as 1.88, word the first line differently:

```text
error[E0433]: failed to resolve: could not find `Plain` in `otherlib`
```

**What it means.** On `#[dispatch(other::Trait)]`: the trait belongs to
another crate and has no `#[dispatchable]`, so there is no carrier macro
at that path. This is the same problem as "cannot find macro" above, for
a trait of another crate.

**The fix.** Restate the trait with `remote`:
`#[whichever::dispatchable(remote = other::Trait)]`. See
[Restate any other trait][restatements-any-trait].

The same words on a [partial impl block][partial-impl-blocks] over
another crate's enum, `#[whichever::dispatch] impl Local for other::Enum
{}`, mean one of two things:

- the enum has no `#[whichever::dispatch]`, and only its own crate can
  add it;
- or the enum is another crate's, and you restate it with `remote`
  ([Enums from other crates][restatements-enums]).

### "written by a newer `whichever` than the one dispatching it"

```text
error: this trait's carrier macro was written by a newer `whichever` than the one dispatching it; update `whichever` in this crate
```

```text
error: this trait's carrier macro was written by an older `whichever` than the one dispatching it; update the trait's crate, or build both crates with the same `whichever` minor
```

Releases up to 0.6 say ``unsupported `whichever` protocol version``
instead.

**What it means.** The trait's crate and the enum's crate build with
different minor versions of `whichever`. The carrier macro is written by
the trait crate's `whichever` and read by the enum crate's. Before 1.0,
Cargo treats two minor versions as two different crates, so one graph
can hold both. A newer `whichever` reads every older carrier macro; an
older one cannot read a newer one, and gives the first message. The
second message is the guard for the other direction: a request from a
newer `whichever` that the older carrier macro does not match.

**The fix.** Build both crates with the same minor version of
`whichever`, as the error says. See
[Versions across crates][compatibility-versions].

## Inside the generated impl

These errors point into the trait's signatures or at the enum, with a
note that they come from the expansion of the trait's macro.

### "cannot find type `Meters` in this scope"

```text
error[E0425]: cannot find type `Meters` in this scope
   = note: this error originates in the macro `Shape` (in Nightly builds, run with -Z macro-backtrace for more info)
```

On Rust 1.88, the minimum supported version, the code is `E0412`.

**What it means.** A type in the trait's signatures is not in scope where
the enum is. The impl is written into the enum's module, so every type
the trait's signatures name must be in scope there, exactly as for a
hand-written impl. This is the most common new error when you move from
`enum_dispatch`, which sometimes wrote the impl next to the trait.

Some details:

- Paths that start with `crate::` are rewritten to the trait's crate, so
  they work anywhere.
- `super::` and `self::` paths are not rewritten. Do not write them in a
  `#[dispatchable]` trait's signatures. The errors they give are
  [below](#a-super-path-in-the-trait-too-many-leading-super-keywords).
- A private type or alias in a signature cannot be named from another
  module or crate. It limits the trait to its own crate.
- The attribute does not add the imports for you, because a glob import
  written around the impl would shadow your module's own names.

**The fix.** Import the type where the enum is; rustc usually suggests
the `use` line. Or import the whole trait crate with a glob,
`use trait_crate::*;`. Your module's own names still win over a glob.

To keep the glob out of the enum's file, write one empty partial impl
block per trait in a module of its own. Put the glob there, and import
the payload types there by name:

```rust
#[whichever::dispatch]
impl Client for ClientWrapper {}
```

See [Which names must be in scope][partial-impl-blocks-names].

#### A `super::` path in the trait: "too many leading `super` keywords"

A `super::` path in the trait's signatures gives one of these errors
where the enum or the block is in another crate or another module:

```text
error[E0433]: too many leading `super` keywords within `crate`
   |      ^^^^^ this `super` would go above the crate root
```

Older Rust versions, such as 1.92, word it differently:

```text
error[E0433]: failed to resolve: there are too many leading `super` keywords
```

Or, when the enum or the block is one module below a crate root:

```text
error[E0425]: cannot find type `Policy` in module `super`
```

On Rust 1.88 the code is `E0412`, as above.

**What it means.** The trait writes `super::Policy` in a signature, such
as `fn set_policy(&mut self, policy: super::Policy);`. The path is not
rewritten, so it is read where the impl is written: in the enum's or the
block's module, not the trait's. At a crate root, `super` goes above the
root. One module down, it is that crate's root, which has no `Policy`.
The trait compiles, and an enum or a block in a sibling module of the
trait works, because there `super::` means the same thing. So the
trait's own crate may never see the error.

**The fix.** It is in the trait. Write `crate::Policy` for
`super::Policy`, and the full `crate::` path for a `self::` path: a `crate::`
path is rewritten to the trait's crate, so it works anywhere.

If the trait is not yours, put the enum or the block in a module whose
parent module imports `Policy`, so that `super::Policy` names it there,
and tell the trait's author.

### "the trait bound `B: Value` is not satisfied"

```text
error[E0277]: the trait bound `B: Value` is not satisfied
```

It points at the variant's payload.

**What it means.** A payload does not implement the trait. Every
[target][glossary-target] must implement it, since the arm calls the
trait method on it.

**The fix.** Implement the trait for that payload. If the variant should
not take part, leave it to a fallback in a
[partial impl block][partial-impl-blocks], or reach a target that does
implement the trait with a [route][routes].

When the bound is on a type parameter, as in "the trait bound `T: Shape`
is not satisfied" at a payload `Boxed<T>`, the payload's own impl needs a
bound the impl does not have. The impl gets `T: Trait` only for a payload
that is `T` itself. List no trait on the enum, and write the header in an
empty partial impl block, `impl<T: Shape> Shape for AnyShape<T> {}`. See
[The impl header][partial-impl-blocks-header].

### Two variants disagree on an associated type

```text
error[E0308]: `match` arms have incompatible types
error[E0271]: type mismatch resolving `<Wide as Store>::Item == u32`
```

**What it means.** The enum takes each associated type from its first
variant, and checks that every other variant has the same one (the
[agreement check][glossary-agreement-check]). Here one payload says
`type Item = u32;` and another says `type Item = u64;`.

**The fix.** Give the enum its own type with an
[override][options-name-type], as in
`#[whichever::dispatch(Store, Item = u64)]`. The forwarded methods
convert each payload's result into it (here, a `u32` into a `u64`).

### Two variants disagree on an associated const

```text
error[E0080]: evaluation panicked: `KIND` of variant `Ordering` differs from the first variant's; set it on the enum with `KIND = value`
```

**What it means.** The same check, for an associated const: one variant
has a different value from the first.

**The fix.** Set the value on the enum, as in
`#[whichever::dispatch(Proof, KIND = "any")]`. See
[`Name = value`][options-name-value].

### "private type `Inner` in public interface"

```text
error[E0446]: private type `Inner` in public interface
   |
   | pub(crate) enum Inner {
   | --------------------- `Inner` declared as private
...
   | #[whichever::dispatch(Store)]
   |                       ----- in this macro invocation
   | pub struct Handle {
   |            ^^^^^^ can't leak private type
```

For a `pub(crate)` type declared in a module, rustc says "crate-private
type" and "can't leak crate-private type". On an enum, the error points
at the enum and names its first variant's payload.

**What it means.** The trait has an associated type, and the impl takes
it from a private type. A struct takes each associated type from its
field's type, and an enum from its first variant's payload, so the
attribute writes `type Item = <Inner as Store>::Item;`. An associated
type is part of the impl's public face: any crate could name it as
`<Handle as Store>::Item`. So where the impl is public, rustc refuses a
private type in it, as it would in a hand-written impl.

The impl is public when the struct or enum is `pub` and so is the trait.
Two cases are easy to miss:

- A `pub` struct inside a private module still counts. rustc goes by the
  word `pub`, not by who can reach the struct.
- For a [restatement][glossary-restatement], the trait is the one it
  restates. A `pub(crate) trait Future` restating `core::future::Future`
  makes a public impl, because the impl is of `core::future::Future`.

The attribute cannot avoid this on its own. A hand writes the type
itself, such as `type Item = u32;`, and the attribute does not know the
type that `<Inner as Store>::Item` stands for. Nor can a macro see that a
type is private. So the error is rustc's, not a sentence of the crate's.

**The fix.** Write the type yourself, as a hand-written impl would. On
the attribute, with an [override][options-name-type]:

```rust
#[whichever::dispatch(Store, Item = u32)]
pub struct Handle {
    inner: Inner,
}
```

Or in a [partial impl block][partial-impl-blocks], which a generic
associated type needs, since an override cannot give one:

```rust
#[whichever::dispatch]
pub struct Handle {
    inner: Inner,
}

#[whichever::dispatch]
impl Store for Handle {
    type Item = u32;
}
```

The methods are forwarded around it as usual. The same two ways work on
an enum.

A third way is to declare `Inner` itself `pub`, inside a private module.
rustc accepts it then, and the module still keeps `Inner` out of other
crates' reach.

## On a variant

### "holds no payload" or "has named fields, not one payload"

```text
error: `Nothing` holds no payload, so no trait method can be forwarded to it; write it as `Nothing(Payload)`, or forward inherent methods instead, whose body handles it
error: `A` holds 2 fields, not one payload, so no trait method can be forwarded to it; write it as `A(Payload)`, mark the field to forward to with `#[dispatch]`, or forward inherent methods instead, whose body handles it
error: `A` has named fields, not one payload, so no trait method can be forwarded to it; write it as `A(Payload)`, mark the field to forward to with `#[dispatch]`, or forward inherent methods instead, whose body handles it
```

**What it means.** A variant a trait is forwarded to must hold exactly
one unnamed field, `Name(Payload)`, so the arm has one value to call the
method on. A unit variant, or a variant with several fields, has no such
value.

**The fix.** Pick the one that fits:

- write the variant as `Name(Payload)`;
- mark the field to forward to with `#[dispatch]`, as in
  `Node { id: u32, #[dispatch] data: Data }`;
- or forward [inherent methods][inherent-methods] instead, where the
  method's body handles such variants.

The error follows the variant's `#[cfg]`, so a test-only mock that is
compiled out is no error. See [Limits][limits].

### "requires `Self: Sized`, and `Boxed` holds a trait object"

```text
error: `doubled` requires `Self: Sized`, and `Boxed` holds a trait object, which is not; leave it to the trait's default with `#[dispatch(default)] fn doubled(..);` in a `#[whichever::dispatch] impl Shape for Any` block, hold `Box<dyn Shape>` without `deref` where it implements the trait itself, or implement the method by hand
```

**What it means.** A `deref` variant holds a trait object, such as
`Box<dyn Shape>`. A method declared `where Self: Sized` cannot be called
on a trait object, so it cannot be forwarded to that variant.

**The fix.** The error names three: the two below, or implementing the
method by hand.

- Leave the method to the trait's default in a
  [partial impl block][partial-impl-blocks]. The other methods are
  still forwarded.

  ```rust
  #[whichever::dispatch]
  impl Shape for Any {
      #[dispatch(default)]
      fn doubled(&self) -> u32;
  }
  ```

- If the pointer implements the trait itself, hold it as a plain
  payload, without `deref`. `Box<dyn Iterator>` is an `Iterator`, so
  every method is forwarded to the box, with no partial impl block. See
  [`Self: Sized` and boxed iterators][restatements-boxed-iterators].

### "a `dispatch` under `cfg_attr` is not read"

```text
error: a `dispatch` under `cfg_attr` is not read, since an attribute macro is handed its item before a `cfg_attr` inside it is decided; mark the field in every build, with a bare `#[whichever::dispatch]` on the struct where its own attributes are under `cfg_attr`
```

On a variant, a variant's field or a method of a block, the end of the
error reads:

```text
write the variant twice, under `#[cfg(..)]` with the mark and under `#[cfg(not(..))]` without it
```

```text
write the method twice, under `#[cfg(..)]` with the mark and under `#[cfg(not(..))]` without it
```

**What it means.** You wrote a mark under `cfg_attr`, such as
`#[cfg_attr(feature = "x", dispatch)]`. The attribute is handed its item
before rustc decides the `cfg_attr` inside it, and it cannot decide the
predicate itself, so the mark would be read in no build. The item is
read as if the mark were plain, so this is the only error.

**The fix.** As the error says. For a struct, mark the field plainly
and add a bare attribute beside the trait's, as in
[A trait in some builds only][structs-some-builds].
For a variant or a method, write it twice:

```rust
#[whichever::dispatch(Shape)]
pub enum Any {
    #[cfg(feature = "x")]
    #[dispatch(deref)]
    Boxed(Box<Square>),
    #[cfg(not(feature = "x"))]
    Boxed(Square),
}
```

## On a struct

### "has several fields; mark the one to forward `Shape` to"

```text
error: `Labelled` has several fields; mark the one to forward `Shape` to with `#[dispatch]`, or name the trait on it, `#[dispatch(Trait)]`
```

When a field is a `Box`, an `Rc`, an `Arc` or a reference to the
target, the error names one more mark:

```text
error: `Labelled` has several fields; mark the one to forward `Shape` to with `#[dispatch]`, or with `#[dispatch(deref)]` to forward to what a pointer such as `inner` points at, or name the trait on it, `#[dispatch(Trait)]`
```

A field that points at a string or a slice, such as `&'static str`,
does not count: it holds a label or a buffer, not something to forward
to.

On an inherent method marked `#[dispatch(*)]`, the error names no trait:
"mark the one to forward with `#[dispatch]`".

**What it means.** A [dispatch struct][structs] forwards a trait to one
field. Your struct has several, and none is marked, so the attribute
cannot tell which one is meant. The impl is still written, so this error
is the only one, and the uses of the trait compile.

**The fix.** Mark the field to forward to. Pick the mark that fits:

- `#[dispatch]` when the field implements the trait, as in
  `#[dispatch] shape: Square`;
- `#[dispatch(deref)]` when the field is a pointer and what it points at
  implements the trait, as in `#[dispatch(deref)] inner: Box<dyn Shape>`.
  A bare `#[dispatch]` there forwards to the `Box` itself, and rustc
  says "the trait bound `Box<dyn Shape>: Shape` is not satisfied";
- `#[dispatch(Trait)]` when the struct forwards several traits to
  several fields, as in `#[dispatch(Shape)] inner: Square`.

A bare `#[dispatch]` on a pointer is right where the pointer implements
the trait itself, as `Box<dyn Iterator>` does, so it is not refused. See
[Limits][limits-structs].

### "is not a trait the struct's attribute names [..] did you mean"

```text
error: `YoutubeUrAlg` on `youtube` is not a trait the struct's attribute names, and `YoutubeUrlAlg`, which it names, is on no field; did you mean `YoutubeUrlAlg`? If `YoutubeUrAlg` is a partial impl block's trait, write it with a path, `self::YoutubeUrAlg`, on the field and in the block's header
```

It points at the trait on the field. On a field whose trait is a partial
impl block's, it says "which a partial impl block implements".

**What it means.** A field lists the traits it is the target of. No
field lists `YoutubeUrlAlg`, and this field lists a name one edit away
from it that the struct's attribute does not name. So it looks like a
typo, and without it `YoutubeUrlAlg` would quietly go to the bare field.
The impl is still written for this field, so this error is the only one.

**The fix.** If it is a typo, correct it: `#[dispatch(YoutubeUrlAlg)]`.
If the field's trait really is another trait, implemented by a partial
impl block, the struct cannot tell it from a typo, since it does not see
its blocks. Write that trait with a path in front, on the field and in
the block's header: `#[dispatch(self::Decoder)]` and
`impl self::Decoder for Env {}`. See
[Structs][limits-structs].

### "the trait bound `Syntax: Sorts` is not satisfied" at the struct

```text
error[E0277]: the trait bound `Syntax: Sorts` is not satisfied
help: consider restricting type parameter `Syntax` with trait `Sorts`
   |
18 | pub struct Env<Syntax: Sorts, Books> {
   |                      +++++++
```

It points at the struct's name. A note says that `Sorts` is required by
a bound in another trait, here `Catalog`, whose supertrait it is.

**What it means.** The struct forwards `Catalog` to one field and
`Sorts`, its supertrait, to another. The impl of `Catalog` gets the bound
`Books: Catalog` for the field it forwards to, and nothing about the
other field. But `Catalog` needs the struct to implement `Sorts`, which
needs `Syntax: Sorts`, a bound on a field the impl does not forward to.

**The fix.** Do what rustc's help says: give the parameter the bound
where the struct declares it, `pub struct Env<Syntax: Sorts, Books>`, or
in the struct's own `where` clause. Every impl the attribute writes
copies the struct's bounds, so this fixes them all. To keep the bound off
the struct, leave `Catalog` off the struct's attribute and write the
impl's header in an empty partial impl block instead:
`impl<Syntax: Sorts, Books: Catalog> Catalog for Env<Syntax, Books> {}`.
See [When the impl needs its own header][structs-own-header].

## On a trait method

### "takes `Self` arguments": a missing `mismatch`

```text
error: `same` takes `Self` arguments; give the result for two different variants with `#[dispatch(mismatch = <expr>)]` on the trait method or `mismatch(same = <expr>)` on the enum
```

**What it means.** A method like `fn same(&self, other: &Self) -> bool`
is forwarded only when `self` and `other` hold the same variant. When
they hold different variants, there is no payload method to call, so
`whichever` needs the value to return.

**The fix.** Give that value, on the trait method or on the enum:

```rust
#[whichever::dispatchable]
pub trait Same {
    #[dispatch(mismatch = false)]
    fn same(&self, other: &Self) -> bool;
}
```

```rust
#[whichever::dispatch(Same, mismatch(same = false))]
pub enum Any {
    A(A),
    B(B),
}
```

When the trait gives the method a body, the error names a third way:

```text
error: `same` takes `Self` arguments; give the result for two different variants with `#[dispatch(mismatch = <expr>)]` on the trait method or `mismatch(same = <expr>)` on the enum, or leave the method to the trait's default with `#[dispatch(default)] fn same(..);` in a `#[whichever::dispatch] impl Same for Kind` block
```

The default calls the forwarded methods on both values, so it looks at
them, where a `mismatch` expression cannot. That is often the right
answer when every variant reaches a target of one type.

For a trait implemented by a [partial impl block][partial-impl-blocks],
the error says `mismatch(same = <expr>)` "on this block's attribute"
instead (and, for a provided method, "in this block"), and the option
goes there:

```rust
#[whichever::dispatch(mismatch(same = false))]
impl Same for Any {}
```

See [`mismatch`][options-mismatch].

### "is an option of a trait's impl, and this attribute names no trait"

```text
error: `mismatch(..)` is an option of a trait's impl, and this attribute names no trait; write it after the trait, `#[whichever::dispatch(Trait, mismatch(..))]`, or on the `#[whichever::dispatch] impl` block that implements the trait
```

The same error names `SIDES = ..`, `via(..)` or `via_mut(..)` for those
options. A name close to one of the enum's own options gets this
instead:

```text
error: unknown option `form`; did you mean `from = ..`?
```

**What it means.** An override, a `mismatch` or a route belongs to the
trait it follows. You wrote it on an attribute that lists no trait, such
as a bare `#[whichever::dispatch(mismatch(same = false))]` on the enum,
so no impl would read it there. When the enum lists exactly one trait on
its own attributes, the option is still read beside that trait, so this
is the only error you see.

**The fix.** Move the option after the trait,
`#[whichever::dispatch(Same, mismatch(same = false))]`. If the trait is
implemented by a partial impl block, put it on the block's attribute.

### "has no receiver, so there is no variant to forward to"

```text
error: `presets` has no receiver, so there is no variant to forward to; give it a default body, or write it in a `#[whichever::dispatch] impl Factory for Kind` block
```

**What it means.** A method without `self`, such as `fn new() -> Self`,
has no value to `match` on, so no variant to forward to.

**The fix.** Give the method a default body in the trait, which the enum
uses, or write it yourself in a
[partial impl block][partial-impl-blocks].

### "has no receiver, and the field of `Wrapper` is reached through a field or a method"

On a struct, a method without a receiver is forwarded to the field's
type. You get one of these where that type cannot be asked:

```text
error: `kind` has no receiver, and the field of `Wrapper` is reached through a field or a method, so its type cannot be named to call `kind` on; give it a default body, or write it in a `#[whichever::dispatch] impl Shape for Wrapper` block
```

```text
error: `kind` has no receiver, and `Wrapper` holds a trait object, which has no function to call without a value; give it a default body, or write it in a `#[whichever::dispatch] impl Shape for Wrapper` block
```

```text
error: `merged` has no receiver and takes `Self` arguments, which are forwarded beside a receiver only; give it a default body, or write it in a `#[whichever::dispatch] impl Merge for Wrapper` block
```

For an inherent method, the end reads "give it a body" instead. And a
generic associated type over a routed field:

```text
error: `Item` is a generic associated type, and the field of `Wrapper` is reached through a field or a method, so its type cannot be named to supply `Item`; write `type Item<'a> = ..;` in a `#[whichever::dispatch] impl Lend for Wrapper` block
```

**What it means.** The struct forwards what needs no value to its field's
type, and here it cannot: the field is reached through a route, whose
type the struct does not say; or it holds a trait object; or the method
takes a `Self` argument, which is unwrapped only beside a receiver.

**The fix.** As the error says. See
[What the field's type cannot be asked][structs-cannot-be-asked].

### "has no receiver, so there is no field of a value to read"

```text
error: `zero` has no receiver, so there is no field of a value to read; `field` and `value` hand over what a receiver holds
```

**What it means.** `field` and `value` hand over part of the value the
method is called on, and a method without a receiver has none.

**The fix.** Drop `field` or `value`, so the method calls the field
type's function, or give the method a body.

### "a return-position `impl Trait` is not forwarded by a `match`"

```text
error: `external_dims_iter` returns `impl Iterator<Item = usize>`, and a return-position `impl Trait` is not forwarded by a `match`: the arms of a `match` must return one type, and the attribute cannot tell that the variants' opaque types are one; return a concrete type or a boxed trait object, or `impl Future<Output = T>`, which is awaited like an `async fn`, or implement the method by hand where every variant reaches one type
```

The error begins with the method and its return type. When the trait is
in another crate, the error cannot point at the method, which is written
there, and lands on your attribute instead, so the name is how you find
it. Before this version, it began "a return-position `impl Trait`".

**What it means.** A `match` must return one type, and each payload's
`impl Trait` is usually a different hidden type. Where the variants do
reach one type, say a `structure` field of the same type in each, the
attribute still cannot tell, so it refuses all the same.

**The fix.** Return a concrete type or a boxed trait object.
`impl Future<Output = T>` is fine: it is awaited like an `async fn`. If
every variant reaches one type, write the method yourself in a
[partial impl block][partial-impl-blocks], through a method of the
enum that lends that one target:

```rust
#[whichever::dispatch]
impl<S: TensorStructure> TensorStructure for DataTensor<S> {
    fn external_dims_iter(&self) -> impl Iterator<Item = usize> {
        self.structure().external_dims_iter()
    }
}
```

### "a receiver that is not forwarded"

```text
error: `pinned` takes `self: Pin<Box<Self>>`, a receiver that is not forwarded; the receivers are `self`, `&self`, `&mut self`, `self: Box<Self>`, `self: Pin<&Self>` and `self: Pin<&mut Self>`, and `self: Rc<Self>` or `self: Arc<Self>` over a pointer marked `clone`; leave it to the trait's default with `#[dispatch(default)] fn pinned(..);` in a `#[whichever::dispatch] impl Service for Wrapper` block, or write it there
```

That is the error for a provided method, one with a default body. For a
required method, the end names the block to write by its header, "write
the method in a `#[whichever::dispatch] impl Service for Wrapper`
block". For a marked method with a body in a partial impl block, the
end is "drop its `#[dispatch(..)]`, and the body handles every
variant", even where the trait gives the method a default. For an
inherent method, it names the method's own way out, such as its body.

Before this version, the error read "this receiver type is not
supported; a receiver is ..", and did not name the method. When
the trait is in another crate, the error cannot point at the method,
which is written there. It lands on your code instead, such as a
partial impl block's header, so the method's name in the sentence is
how you find it.

**What it means.** The method takes `self` in a type the attribute does
not forward through, such as `self: Pin<Box<Self>>`, `self: &Arc<Self>`
or a receiver type of your own. `self: Pin<Box<Self>>` would need the
payload boxed again, which allocates on every call, and the attribute
writes no arm for the others.

**The fix.** As the error says:

- leave a provided method to the trait's default in a
  [partial impl block][partial-impl-blocks], as you would by hand:

  ```rust
  #[whichever::dispatch]
  impl Service for Wrapper {
      #[dispatch(default)]
      fn pinned(self: Pin<Box<Self>>) -> u32;
  }
  ```

- or write the method yourself in that block.

A method that takes `self: Rc<Self>` or `self: Arc<Self>` is
forwarded through a pointer marked `clone`. Where it cannot be, the
error is the next entry. See [Receivers][limits-receivers].

### "takes `self: Arc<Self>`" on a payload

You get one of these on the payload of each variant, or on the field,
that a method taking `self: Arc<Self>` or `self: Rc<Self>` cannot reach:

```text
error: `spawn` takes `self: Arc<Self>`, and `Wrapper` dereferences an `Arc<Base>`, which is handed over only as a clone, one more reference count a call; say so with `#[dispatch(deref, clone)]` on the field, or implement the method by hand
error: `spawn` takes `self: Arc<Self>`, and `Held` holds a plain `Arc<Base>`; add `#[dispatch(deref, clone)]` to `Held`, or implement the method by hand
error: `spawn` takes `self: Arc<Self>`, and `Plain` holds a plain `Base`; hold `Arc<Base>` in a `#[dispatch(deref, clone)]` variant, or implement the method by hand
error: `spawn` takes `self: Arc<Self>`, and `Boxed` dereferences a `Box<Base>`, which is no `Arc` to hand a clone of over; hold `Arc<..>` in a `#[dispatch(deref, clone)]` variant, or implement the method by hand
error: `spawn` takes `self: Arc<Self>`, and the route `*.inner` of `Through` goes on past its `Arc<Holder>`, the pointer that would be handed over; reach the target with `deref` alone, `#[dispatch(deref, clone)]`, or implement the method by hand
```

On a variant, the first reads "on `Held`" where a struct's reads "on the
field". On a struct, the others say "field" where a variant's say
"variant". The end, "implement the method by hand", is the way out the
method's path offers: for an inherent method with a body, it names the
body instead.

**What it means.** To forward the method, the payload has to be handed
a pointer of its own, of the receiver's kind. Only a variant or a field
that holds such a pointer under `deref` has one, and handing it over
means cloning it: one reference count a call, which the signature does
not ask for. So it is done only where `clone` says so. See
[Hand the pointer on: `clone`][routes-clone].

**The fix**, by what the variant or the field holds:

- **The pointer, under `deref` alone** (the first): add `clone` beside
  `deref`.

  ```rust
  #[whichever::dispatch(Service)]
  pub struct Wrapper {
      #[dispatch(deref, clone)]
      inner: Arc<Base>,
  }
  ```

- **The pointer, without `deref`** (the second): mark it
  `#[dispatch(deref, clone)]`.
- **A plain payload** (the third): there is no pointer to clone, and a
  new one would allocate on every call. Hold the payload in an `Arc`
  marked `#[dispatch(deref, clone)]`, or implement the method by hand.
- **A `Box` or another pointer** (the fourth), or an `Rc` where the
  method takes `self: Arc<Self>`: there is no pointer of that kind to
  clone. Hold the receiver's pointer, or implement the method by hand.
- **The pointer, with a route that goes on past it** (the fifth), as
  `#[dispatch(via = *.inner)] Through(Arc<Holder>)`: the method would be
  called on `inner`, and the pointer to hand over wraps `Holder`. Reach
  the target with `deref` alone, `#[dispatch(deref, clone)]`, or
  implement the method by hand.

Through the wrapper, the method sees one more owner of its pointer, so
`Arc::try_unwrap(self)` in it does not succeed. An `async` method
returning a boxed future keeps your value's pointer, and the wrapper,
until the forwarded call completes; see
[Receivers][limits-receivers].

A neighbouring error is on `clone` itself:

```text
error: `clone` goes with `deref`: a method that takes `self: Rc<Self>` or `self: Arc<Self>` is handed a clone of the pointer `deref` reaches the target through; write `#[dispatch(deref, clone)]`
```

`clone` names the pointer `deref` reaches the target through, so write
the two together, in one `#[dispatch(..)]`.

So is `clone` on a type that is not spelled `Rc<..>` or `Arc<..>`:

```text
error: `clone` hands a method that takes `self: Rc<Self>` or `self: Arc<Self>` a clone of the pointer it is written on, which is read by the name its type ends in, and `Box<Base>` ends in neither; drop `clone`, or spell the pointer `Rc<..>` or `Arc<..>`
```

A macro sees the type as it is spelled and cannot resolve a name, so a
type alias, such as `type Shared<T> = Arc<T>;`, gets this error too.
Spell the field `Arc<..>`; a full path, `std::sync::Arc<..>`, is fine.

### "ends in a method call, which may not lend mutably"

```text
error: `grow` takes `&mut self`, and the route `.base()` of `Module` ends in a method call, which may not lend mutably; give the route a mutable borrow takes, `via_mut = ..`, or implement the method by hand
```

**What it means.** The variant's route ends in a method call, here
`.base()`, and the trait method borrows mutably. The route's method
returns a value that is handed over as it is, and nothing says that it
lends mutably. Usually it does not: `fn base(&self) -> &Square` lends
shared.

**The fix.** If the payload has a getter that lends mutably, give it as
the route for a mutable borrow:

```rust
#[dispatch(via = .base(), via_mut = .base_mut())]
Module(Account),
```

See [A route for a mutable borrow][routes-mutable-borrow].
The neighbouring errors about where `via_mut` goes:

```text
error: `via_mut = route` goes on a variant or on a field; after a trait a route is keyed by what it goes through, `via_mut(name = route)`
```

```text
error: `Tagged` and its field both give a route for a mutable borrow; give one
```

```text
error: a method's own route is `via = route`, which the method follows whatever it borrows; `via_mut` goes on a variant or a field, or beside a trait as `via_mut(name = route)`
```

### "expected `&_`, found `Parsed`" on a route

```text
error[E0308]: mismatched types
  --> src/lib.rs:30:23
   |
30 |     #[dispatch(via = .parsed())]
   |                       ^^^^^^ expected `&_`, found `Parsed`
```

**What it means.** The route ends in a method that returns its target
by value, and the trait method takes `&self` (or `&mut self`). The arm
hands the method's result over as it is, where a reference is asked for.
rustc puts the error on the method's name in the route.

**The fix.** Route through a method that lends the target,
`fn parsed(&self) -> &Parsed`, or write the method by hand, borrowing
the temporary, `&self.raw.parsed()`; for a trait, do it in a
[partial impl block][partial-impl-blocks].

### "its body is one `match self` holding the arms of the variants the enum handles itself and nothing else"

```text
error: `describe` is forwarded to every variant, so its body is one `match self` holding the arms of the variants the enum handles itself and nothing else; move this body's `match self` into an inherent method marked `#[dispatch(*, call = describe)]`, and call that method from `describe`, written without a mark
```

You get this on an inherent method or a method of a partial impl block.

**What it means.** The method is marked `#[dispatch(*)]` and its body
has code around its `match self`, such as a check before it. Under `*`
the attribute writes the whole body: one `match` with an arm for each
forwarded variant and then your arms. So the body may be the
`match self` and nothing else, and there is no place for the code
around it.

**The fix.** Split the method in two. Keep the code in a method without
a mark, and have it call a private inherent method marked
`#[dispatch(*, call = describe)]` whose body is the `match self` with
your arms. The error names the payloads' method for you, `describe`
here. When the mark writes its call in full, the error spells it with its
list, `#[dispatch(*, call = describe(verbose))]`, and the method you
move the `match` into takes the parameters that list names. For a trait method, write the method in full in a
[partial impl block][partial-impl-blocks-call] and call the inherent
method from it. See [Code around the `match`][inherent-methods-around-the-match].

A body with no `match self` at all gets "its body would never run"
instead. Make the body one `match self`, or end the signature with `;`.

### "is not a parameter of `describe`, and `call = describe(..)` hands on the method's parameters by name"

```text
error: `verbos` is not a parameter of `describe`, and `call = describe(..)` hands on the method's parameters by name; did you mean `verbose`?
```

It points at an argument inside `call = name(..)` on an inherent
method's mark. Where no parameter's name is close, the sentence ends
another way:

- "`describe` takes `verbose` and `placeholder`", listing the method's
  parameters;
- "`scale` is part of one written as a pattern, which has no name of its
  own", when the name is bound inside a parameter such as
  `(scale, bias): (f32, f32)`;
- "`describe` has none to hand on", when no parameter of the method is a
  plain name.

Two more sentences are about the same list:

```text
error: `self` is the receiver, which every arm makes the call on; `call = describe(..)` lists what the method is handed after it
```

```text
error: `!quiet` is not a parameter's name, and `call = describe(..)` hands on the method's parameters by name; a method written without a mark can compute any other value and pass it to this one as a parameter
```

**What it means.** `call = name(a, b)` writes the call of every
forwarding arm in full, and each argument is one of the marked method's
parameters, by its name. One list serves every arm, so it can hold no
value an arm would compute. The receiver is what each arm makes the
call on, so it is not listed.

**The fix.**

- **A misspelt name:** write the parameter's name as the signature has
  it.
- **A name inside a pattern:** take the value as one named parameter,
  `scale: f32`, or the whole tuple as one, and name that.
- **`self`:** drop it from the list.
- **An expression:** compute the value in a method written without a
  mark, and pass it to the marked method as a parameter that the list
  names. That is one more call and no second `match`.
  See [`call = name(a, b)`][inherent-methods-call-in-full].

### E0061, E0308 or E0382 on an argument inside `call = name(..)`

```text
error[E0061]: this method takes 1 argument but 2 arguments were supplied
```

**What it means.** The call that `call = name(a, b)` writes in full
hands the payloads' method too many or too few arguments (E0061), one of
the wrong type (E0308), or one value that is not `Copy` twice, so that it is moved twice
(E0382). A `Copy` value or a shared reference may be named twice.
The attribute writes the call as you listed it, and rustc reads it as it
would the same arm written by hand. It reports the error on the
argument inside the mark.

**The fix.** List the parameters the payloads' method takes, in its
order. To hand on one value twice, take it by reference or make it
`Copy`, as you would in a hand-written arm. A parameter you leave out is
the method's own; one that nothing reads gets rustc's
`unused_variables` warning, which a `_` in front of its name silences.

### "has no method `purge`, so this mark applies to nothing"

```text
error: `Store` has no method `purge`, so this mark applies to nothing; name a method of the trait, or drop the mark
```

It points at the name of a marked method in a
[partial impl block][partial-impl-blocks]. Where a method of the trait
is a typo away, the sentence ends "did you mean `purge_all`?" instead.
Over a [restatement][glossary-restatement], it begins "the restatement
of `Store` lists no method `purge`". When the trait's crate was built
with an older `whichever`, it ends:

```text
a method under a `#[cfg]` that does not hold in this build takes its mark under the same `#[cfg]`, until the trait's crate is built with this `whichever`
```

**What it means.** The method has a mark, such as
`#[dispatch(default)]`, `#[dispatch(*)]` or a list of variants, and the
trait has no method of that name in any build. A marked method is not
written into the impl as it stands, so rustc would never see the name.
Without this error, the mark would apply to nothing: its body would be
lost, and the method you meant would be forwarded. The usual causes are
a trait that renamed or removed the method, and a typo. The impl is
still written, without the mark, so this error is the only one.

A trait method under a `#[cfg]` that is off in this build is not a
cause. The [carrier macro][glossary-carrier-macro] names the methods
each build of the trait leaves out, and a mark for one of them is passed
over. The exception is a carrier macro written by an older `whichever`:
it does not name them, so such a mark cannot be told from a misspelt one
there, and you get the error with the second ending.

A trait that invokes a macro among its items is not a cause either. The
macro may declare the method, and what it declares is not read, so the
mark is passed over. The trait gets its own error, "`Store` invokes
`more!` among its items, and a macro invocation inside the trait is not
read", and that is the one to fix: write the items out in the trait.

**The fix.**

- **A rename or a typo:** write the method's name as the trait has it.
- **A removed method:** drop the mark.
- **The second ending, behind an older carrier macro:** build the
  trait's crate with this version of `whichever`, or put the mark under
  the trait method's `#[cfg]`. When that is a feature of the trait's
  crate, give your crate a feature that turns it on,
  `purge = ["service/purge"]`, and put the mark under yours. See
  [A trait method under `#[cfg]`][partial-impl-blocks-cfg].
- **Over a restatement:** a method the restatement does not list is left
  to the trait's default already, so drop a `#[dispatch(default)]`. For a
  mark that forwards, list the method in the restatement. See
  [Marks in a block over a restatement][restatements-marks].

### "is written in full in this block, so this mark applies to nothing"

```text
error: `purge_all` is written in full in this block, so this mark applies to nothing; drop the mark or the method, or put the method under a `#[cfg]` the mark is not under
```

It points at the name of a marked method in a
[partial impl block][partial-impl-blocks]. When the written method and
a `#[dispatch(default)]` are under the same `#[cfg]`, the sentence reads
"is written in full in this block under the same `#[cfg]`" and ends
"drop the mark or the method".

**What it means.** The block holds a method written in full and a mark,
such as `#[dispatch(default)]`, `#[dispatch(*)]` or a list of variants,
on a method of the same name. In any one build, a method is written in
full or marked, not both. A method written without a `#[cfg]` is the
block's in every build, so the mark has no build left to apply to.
Without this error, your method would stand and the mark would be
ignored without a word; written by hand, the two would be rustc's E0201,
"duplicate definitions". The impl is still written with your method, so
this error is the only one.

**The fix.**

- **You meant the written method:** drop the mark.
- **You meant the mark:** drop the written method.
- **You meant one in some builds and the other in the rest:** put the
  written method under a `#[cfg]` and the mark under one that cannot
  hold at the same time, `#[cfg(unix)]` and `#[cfg(not(unix))]`, or
  leave the mark without a `#[cfg]`. The mark then applies in the builds
  the written method leaves. See
  [A written method and a mark under `#[cfg]`][partial-impl-blocks-written-and-marked].

A mark that forwards, beside a method written under a `#[cfg]` that
overlaps its own, gets rustc's E0201, "duplicate definitions with name
`purge_all`", instead, on both methods.

### "is a method of `Store` that this block does not write, mark or list"

```text
error: `audit` is a method of `Store` that this block does not write, mark or list, and `forward(..)` has the block account for every method; list it to forward it as it is, write it in the block, or leave a provided method to the trait's default with `#[dispatch(default)]`
```

It points at `forward` in the attribute of a
[partial impl block][partial-impl-blocks]. When several methods are
missing, one error names them all: "`audit` and `rotate` are methods of
`Store` that ..", ending "list each to forward it as it is".

**What it means.** The block's attribute has `forward(..)`, which lists
the methods the block forwards as they are. With it, every method of the
trait, required or provided, has to be written in the block, marked in
it or named in the list. This one is none of these, usually because the
trait gained it since the block was written. Without the option, it
would be forwarded as it is, and a wrapper that retries or checks its
other methods would pass it on unwrapped without a word. The impl is
still written, so this error is the only one. Until you decide, a
provided method stays at the trait's default, since under the list
nothing is forwarded that nobody named, and a required one is
forwarded, so that the impl is whole.

**The fix.** Decide what the block does with the method:

- **Forward it as it is:** add its name to `forward(..)`.
- **Wrap it, or give it a body of the block's own:** write it in the
  block.
- **Keep the trait's default**, for a provided method: mark it
  `#[dispatch(default)]` in the block, with no body.

If the block should forward every new method without asking, take
`forward(..)` off. See
[Account for every method with `forward(..)`][partial-impl-blocks-forward].

### "so `forward(..)` has nothing to forward by that name", "is listed twice in `forward(..)`" or "is written in this block without a `#[cfg]`"

```text
error: `Store` has no method `adit`, so `forward(..)` has nothing to forward by that name; did you mean `audit`?
error: `name` is listed twice in `forward(..)`; list it once
error: `get` is written in this block without a `#[cfg]`, so it is the block's in every build and `forward(..)` has none to forward it in; drop it from the list
```

Each points at one entry of `forward(..)` on a
[partial impl block][partial-impl-blocks].

**What it means.**

- **"has nothing to forward by that name":** the trait has no method of
  that name, often after a rename or a typo. With no close name, the
  error ends "name a method of the trait, or drop the entry". Over a
  [restatement][glossary-restatement], it begins "the restatement of
  `Store` lists no method" and ends "list `adit` there to forward it",
  because the trait the block reads is the restatement's list. Behind a
  [carrier macro][glossary-carrier-macro] written by an older
  `whichever`, a method the trait has under a `#[cfg]` that is off in
  this build gets this error too, ending "a method under a `#[cfg]` that
  does not hold in this build is marked in the block under that
  `#[cfg]`, until the trait's crate is built with this `whichever`".
  A trait that invokes a macro among its items never gets this error:
  the macro may declare the method, so the entry is passed over, and the
  trait's own error, "`Store` invokes `more!` among its items", is the
  one you see.
- **"is listed twice":** the name is in the list more than once.
- **"is written in this block without a `#[cfg]`"**, or "is marked in
  this block without a `#[cfg]`": the block holds the method in every
  build, so the entry has no build to forward it in. A method the block
  writes or marks under a `#[cfg]` may be listed: that means "forward it
  in the builds where the `#[cfg]` is off".

**The fix.**

- **A rename or a typo:** write the name as the trait has it.
- **A removed method, or a name listed twice:** drop the entry.
- **Over a restatement:** list the method in the restatement, or drop
  the entry.
- **Behind an older carrier macro:** drop the entry and mark the method
  in the block under the trait method's `#[cfg]`, or build the trait's
  crate with this version of `whichever`. See
  [`forward(..)` and `#[cfg]`][partial-impl-blocks-forward-cfg].
- **Written or marked without a `#[cfg]`:** keep the one you mean. Drop
  the entry to keep the block's method, or drop the method to forward it
  as it is.

A listed method that cannot be forwarded, such as one that takes
`self: Pin<Box<Self>>`, gets its usual error, such as "`pinned` takes
`self: Pin<Box<Self>>`, a receiver that is not forwarded", on its name
in the list.

### "has no default body in `Store`, and this block holds it under a `#[cfg]` only"

```text
error: `get` has no default body in `Store`, and this block holds it under a `#[cfg]` only, so the other builds have nothing for it; list it in `forward(..)` to forward it there, or write it for them too
```

It points at a method of a [partial impl block][partial-impl-blocks]
whose attribute has `forward(..)`, in the builds where the method's
`#[cfg]` is off.

**What it means.** With `forward(..)`, the block forwards what the list
names and what it marks, and nothing else, so that nothing is forwarded
that nobody named. The block writes or marks `get` under a `#[cfg]`, and
the list does not name it. So where that `#[cfg]` is off, the block has
nothing for `get`, and the trait gives it no default to fall back on. A
hand-written impl gets rustc's E0046, "not all trait items implemented",
in the same builds. A provided method in the same place gets no error:
it runs the trait's default there.

**The fix.**

- **Forward it in the other builds:** add its name to `forward(..)`.
  Listing a method the block writes under a `#[cfg]` is right, and means
  "forward it where the `#[cfg]` is off".
- **Give the other builds their own:** write the method a second time,
  under the opposite `#[cfg]`.

See [`forward(..)` and `#[cfg]`][partial-impl-blocks-forward-cfg].

### "`forward(..)` lists the methods a partial impl block forwards as they are, and goes on the block's attribute"

```text
error: `forward(..)` lists the methods a partial impl block forwards as they are, and goes on the block's attribute; the struct's own attribute forwards every method of the trait
```

On an enum, it reads "the enum's own attribute".

**What it means.** `forward(..)` is on the struct's or the enum's own
attribute. That attribute forwards every method of the trait, so there
is no block for the list to speak of. The impl is still written,
without the option, so this error is the only one.

**The fix.** To wrap some methods and be stopped when the trait gains
one, take the trait off the struct's attribute, and write a partial impl
block with `forward(..)` on its attribute. Otherwise, drop the option.
See [Account for every method with `forward(..)`][partial-impl-blocks-forward].

### Other errors on a trait method

The other one-sentence errors on a method, about `Self` in a return
type or nested in an argument, a projection through a parameter with
several bounds, routes, `deref` variants and the arms the enum handles
itself, are each in [Limits][limits], grouped by topic, with the fix.
Each begins with the method it is about, such as "`merge` takes
`other: Option<&Self>`" or "`encode` names `F::Value`", because when the
trait is in another crate the error lands on your attribute or a partial
impl block's header, not on the method. One that tells you to write the
method in a partial impl block names the block by its header, such as
`impl Merge for Kind`.

## Conversions

### "conflicting implementations of trait `From<Circle>`"

```text
error[E0119]: conflicting implementations of trait `From<Circle>` for type `Any`
```

**What it means.** The enum gets `From<Payload>` for each payload type.
You also have a `From` for the same type: written by hand, or supplied by
a derive.

**The fix.** Keep that variant out of the generated `From` with
`#[dispatch(from = false)]`:

```rust
#[whichever::dispatch(Shape)]
enum Any {
    #[dispatch(from = false)]
    Circle(Circle),
    Square(Square),
}

impl From<Circle> for Any {
    fn from(circle: Circle) -> Self {
        Any::Circle(circle)
    }
}
```

Or turn all of them off with `from = false` on the enum. See
[`from = false`][options-from-false].

### "the trait bound `Any: From<Circle>` is not satisfied"

```text
error[E0277]: the trait bound `Any: From<Circle>` is not satisfied
```

**What it means.** Two variants hold the same payload type, as in
`Small(Circle)` and `Large(Circle)`. A `From<Circle>` could not know
which variant to build, so that payload type gets no `From` impl at all.

**The fix.** Build the variant you mean by name: `Any::Large(circle)`.

The same error appears when `Circle` is a payload of an enum that a
variant of `Any` holds, as in `Round(Round)` with `enum Round {
Circle(Circle) }`. The `From` impls reach one level. See
[An enum inside an enum][options-enum-inside-enum] for the one
blanket impl that converts every leaf.

### A payload that is a type parameter: "`From<I>` would overlap"

```text
error: `I` is a type parameter of `Adapter`, so `From<I>` would overlap the other variants' `From` impls; add `from = false` on the enum, or `#[dispatch(from = false)]` on this variant
```

**What it means.** A payload that is a type parameter would get
`From<T>`, which overlaps the `From` impls of the other variants.

**The fix.** As the error says: `from = false` on the enum, or
`#[dispatch(from = false)]` on that variant. See
[the limits on conversions][limits-conversions].

### An associated type of a type parameter: "may be `Plain` itself"

```text
error: `S::Out` is an associated type of `S`, a type parameter of `Plain`, and may be `Plain` itself, so `From<S::Out>` would overlap `From<T> for T`; add `from = false` on the enum, or `#[dispatch(from = false)]` on this variant
```

and, under `try_from`:

```text
error: `S::Out` is an associated type of `S`, a type parameter of `Plain`, and may be any type, so `TryFrom<Plain> for S::Out` would overlap the `TryFrom` that `core` implements for every type; add `#[dispatch(try_from = false)]` on this variant
```

**What it means.** The payload is `S::Out` or `<S as Source>::Out`, where
`S` is a type parameter of the enum. rustc cannot tell what that type is:
it may be the enum itself, or any other type. So a `From` or a `TryFrom`
for it would overlap the impls `core` writes for every type. You get the
error even when this is the enum's only variant.

**The fix.** As the error says: leave the variant out of the conversions.
A projection from a concrete type, `<Fixed as Source>::Out`, gets its
conversions as usual.

### "`Any` doesn't implement `Debug`" on `.unwrap()`

```text
error[E0277]: `Any` doesn't implement `Debug`
```

**What it means.** With `try_from = true`, `Circle::try_from(any)`
returns the enum itself as the error, so a failed conversion hands the
value back.
`.unwrap()` prints the error when it panics, so it needs the enum to be
`Debug`.

**The fix.** Derive `Debug` on the enum (and its payloads), or match on
the result instead of unwrapping it:

```rust
#[derive(Debug)]
#[whichever::dispatch(Shape, try_from = true)]
enum Any {
    Circle(Circle),
    Square(Square),
}
```

## At the trait

### "`#[async_trait]` rewrites the signatures after `whichever` has read them"

```text
error: `#[async_trait]` rewrites the signatures after `whichever` has read them; put `#[whichever::dispatchable]` below it
```

**What it means.** Attributes run from the top down. With
`#[dispatchable]` on top, `whichever` reads `async fn` signatures that
`#[async_trait]` then rewrites, so the carrier macro would not match the
trait.

**The fix.** Put `#[async_trait]` first and `#[whichever::dispatchable]`
below it.

### "`#[typetag::serde]` has added its per-impl methods to the trait"

```text
error: `#[typetag::serde]` has added its per-impl methods to the trait, and forwarding them would return the payload's tag; put `#[whichever::dispatchable]` above it, and `#[typetag::serde(name = "..")]` on the enum's partial impl block
```

**What it means.** typetag is the other way round. With it on top, it
has already added its hidden methods when `whichever` reads the trait.
Forwarding them would serialise the enum under its payload's tag.

**The fix.** Put `#[whichever::dispatchable]` above `#[typetag::serde]`,
and `#[typetag::serde(name = "..")]` on the enum's
[partial impl block][partial-impl-blocks].

### "invokes `more!` among its items"

```text
error: `Shape` invokes `more!` among its items, and a macro invocation inside the trait is not read, so what it declares cannot be forwarded; write the items out in the trait
```

**What it means.** The [carrier macro][glossary-carrier-macro] holds the
trait's items as they are written, and the items the macro would write
are not among them. So the attribute cannot see them, and cannot
forward them. The error names the trait and the macro, because when the
trait is in another crate it lands on your attribute instead. Before
this version, it read "macro invocations inside the trait are not
supported".

A mark or a `forward(..)` entry in a partial impl block that names a
method the trait does not write out gets no error of its own here,
since the macro may declare that method. So this error is the only one.

**The fix.** Write the items out in the trait. See [the limits][limits].

### "the name `__whichever_Shape_...` is defined multiple times"

```text
error[E0428]: the name `__whichever_Shape_1f42557c6b2393d4_3_9` is defined multiple times
```

**What it means.** One `macro_rules!` emits the same `pub` trait,
written out in full in its body, in two places. The carrier macro's name
comes from the trait's tokens and their positions, so both copies get
the same name. A `pub` trait's carrier macro is exported at the crate
root, where the two collide.

A macro whose invocation supplies at least one token of the trait, its
name or a method's name, does not have this problem.

**The fix.** Give each invocation its own name with
`#[dispatchable(name = ..)]`:

```rust
macro_rules! shape_trait {
    ($name:ident) => {
        #[whichever::dispatchable(name = $name)]
        pub trait Shape {
            fn area(&self) -> f64;
        }
    };
}

pub mod a {
    shape_trait!(shape_a);
}

pub mod b {
    shape_trait!(shape_b);
}
```

### "ambiguous import visibility: pub(crate) or pub"

```text
error: ambiguous import visibility: pub(crate) or pub
   = note: `#[deny(ambiguous_import_visibilities)]` implied by `#[deny(future_incompatible)]`
```

Without `#![deny(future_incompatible)]` this is a warning.

**What it means.** A private glob import brings the trait's own name back
into the trait's module. The typical case is `use crate::prelude::*;` at
a crate root whose prelude re-exports a trait declared there. The
carrier macro is re-exported under the trait's name, so the glob import
and that re-export both bring a macro of that name into the module, and
rustc reports the conflict (lint `ambiguous_import_visibilities`).

**The fix.** Declare the trait in a module of its own and re-export it,
or import the prelude's items by name in that module instead of with a
glob.

### "the name `Shape` is defined multiple times" or "`Shape` is ambiguous" in a crate that uses the trait

```text
error[E0252]: the name `Shape` is defined multiple times
   = note: `Shape` must be defined only once in the macro namespace of this module
```

```text
error[E0659]: `Shape` is ambiguous
   = note: ambiguous because of multiple glob imports of a name in the same module
```

**What it means.** You import a trait from another crate and another
macro of the same name, such as a derive, and the trait's crate has
marked the trait `#[dispatchable]`. Marking a `pub` trait adds a macro
of the trait's name to its crate's public macro namespace: the carrier
macro, re-exported beside the trait. So `use shapes::Shape;` now imports
a macro too. Two named imports of `Shape` give E0252. Two glob imports,
`use shape_derive::*;` and `use shapes::*;`, give E0659 where the name
is used, as in `#[derive(Shape)]`. Your code did not change.

**The fix.** In your crate, name the other macro by its path,
`#[derive(shape_derive::Shape)]`, and drop its `use`. Beside two globs,
importing the other macro by name, `use shape_derive::Shape;`, also
works, because a named import wins over a glob.

If you own the trait and dispatch it only in its own crate, you can
leave it unmarked and restate it crate-privately instead; see
[Traits, enums and structs from other crates][restatements]. The
restatement forwards only what it lists, so it does not suit a struct
that means to forward every method of the trait. See also
[the limits][limits].

### Unused imports next to a restatement

```text
warning: unused imports: `Formatter` and `Result`
```

**What it means.** Only the carrier macro reads a
[restatement][glossary-restatement]; nothing else is emitted for it.
So the imports its signatures use count as unused where the restatement
is, while the enum's module still needs them.

**The fix.** Write the signature types in full in the restatement, such
as `core::fmt::Formatter<'_>`, as `whichever::foreign` does. Or import
them where the enum is, not where the restatement is. See
[Traits, enums and structs from other crates][restatements].

## In `Cargo.toml`

### "cannot find `whichever` in the list of imported crates"

```text
error[E0433]: cannot find `whichever` in the list of imported crates
```

Older Rust versions, such as 1.88, word it differently:

```text
error[E0433]: failed to resolve: could not find `whichever` in the list of imported crates
```

Errors about missing trait methods on the enum follow it.

**What it means.** You renamed the dependency, as in
`wc = { package = "whichever", .. }`, and turned off the default
feature `renamed-dependency`. That feature is what looks the new name up.

**The fix.** Keep the default features on. See
[Compatibility][compatibility-renamed-dependency].

### A dependency cycle through `proc-macro-crate`

**What it means.** The `renamed-dependency` feature depends on
`proc-macro-crate`. A crate that `proc-macro-crate` itself depends on,
such as `toml_edit`, would then depend on itself, and Cargo rejects the
cycle.

**The fix.** That crate takes `whichever` with
`default-features = false`, and does not rename it.

## It compiles, but does something else

### A provided method does not run the payload's override

No error here. The enum compiles, but a provided method (a method with a
default body) returns the trait's default, not what the payload's own
version returns.

(On a struct, a provided method without a receiver over a field reached
through a route is left to the default too, because the field's type
cannot be named. See
[What the field's type cannot be asked][structs-cannot-be-asked].)

**What it means.** The trait is a [restatement][restatements], and
the restatement does not list that method. A restatement forwards
exactly the methods it lists. A method left out falls back to the
trait's default on the enum, whatever the payload would do.

The common case is tokio's `AsyncWrite`. Its streams return `true` from
`is_write_vectored`, but a restatement of the three required methods
alone makes the enum return `false`. A caller such as hyper then copies
every buffer into one.

**The fix.** List the provided methods a payload overrides in the
restatement. See
[List the provided methods a payload overrides][restatements-provided-methods].

## Still stuck?

Look at what was generated. `cargo expand` (from the `cargo-expand`
crate) prints your code with the macros expanded, so you can read the
impl that rustc is complaining about:

```bash
cargo expand --lib path::to::module
```

[What is generated][what-is-generated] explains what to expect in
it.

If the error still makes no sense, or `whichever` gives an error for code
you think it should accept, open an issue at
<https://github.com/shergin/whichever/issues>. A small example that
reproduces the error helps most.

<!-- The links are reference-style because src/docs.rs includes this page in the crate docs and gives each label a target there. -->
[compatibility-renamed-dependency]: compatibility.md#dependencies-and-the-renamed-dependency-feature
[compatibility-versions]: compatibility.md#versions-across-crates
[glossary-agreement-check]: glossary.md#agreement-check
[glossary-carrier-macro]: glossary.md#carrier-macro
[glossary-restatement]: glossary.md#restatement
[glossary-target]: glossary.md#target
[inherent-methods]: inherent-methods.md
[inherent-methods-around-the-match]: inherent-methods.md#code-around-the-match
[inherent-methods-call-in-full]: inherent-methods.md#call--namea-b-hand-on-the-parameters-you-name
[limits]: limits.md
[limits-conversions]: limits.md#conversions
[limits-receivers]: limits.md#receivers
[limits-structs]: limits.md#structs
[options-enum-inside-enum]: options.md#an-enum-inside-an-enum
[options-from-false]: options.md#from--false-no-from-impls
[options-mismatch]: options.md#mismatch-what-to-return-when-two-variants-differ
[options-name-type]: options.md#name--type-override-an-associated-type
[options-name-value]: options.md#name--value-override-an-associated-const
[partial-impl-blocks]: partial-impl-blocks.md
[partial-impl-blocks-call]: partial-impl-blocks.md#call-the-payloads-from-a-method-you-wrote
[partial-impl-blocks-cfg]: partial-impl-blocks.md#a-trait-method-under-cfg
[partial-impl-blocks-forward]: partial-impl-blocks.md#account-for-every-method-with-forward
[partial-impl-blocks-forward-cfg]: partial-impl-blocks.md#forward-and-cfg
[partial-impl-blocks-header]: partial-impl-blocks.md#the-impl-header
[partial-impl-blocks-names]: partial-impl-blocks.md#which-names-must-be-in-scope
[partial-impl-blocks-written-and-marked]: partial-impl-blocks.md#a-written-method-and-a-mark-under-cfg
[restatements]: restatements.md
[restatements-any-trait]: restatements.md#restate-any-other-trait
[restatements-boxed-iterators]: restatements.md#self-sized-and-boxed-iterators
[restatements-enums]: restatements.md#enums-from-other-crates
[restatements-marks]: restatements.md#marks-in-a-block-over-a-restatement
[restatements-provided-methods]: restatements.md#list-the-provided-methods-a-payload-overrides
[routes]: routes.md
[routes-clone]: routes.md#hand-the-pointer-on-clone
[structs]: structs.md
[structs-cannot-be-asked]: structs.md#what-the-fields-type-cannot-be-asked
[structs-own-header]: structs.md#when-the-impl-needs-its-own-header
[structs-some-builds]: structs.md#a-trait-in-some-builds-only
[routes-mutable-borrow]: routes.md#a-route-for-a-mutable-borrow
[what-is-generated]: what-is-generated.md
