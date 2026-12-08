# Partial impl blocks: write some methods yourself

Forwarding does not fit every trait method. On an enum, a method without
a receiver, such as a constructor, has no variant to forward to. And
sometimes the enum should return something different from every payload.
(A struct forwards a method without a receiver to its field's type; see
[Forwarding from a struct field](structs.md#functions-and-generic-associated-types).)

For these, write a
[partial impl block](glossary.md#partial-impl-block): a trait impl block
with `#[dispatch]` on it. You write the items the enum handles itself,
and the rest of the trait is [forwarded](glossary.md#forwarding) around
them:

```rust
#[whichever::dispatch]
pub enum Handler {
    Text(TextHandler),
    Map(MapHandler),
}

#[whichever::dispatch]
impl HandlerTrait for Handler {
    fn from_handler(handler: Handler) -> Option<Self> {
        Some(handler)
    }
}
```

`from_handler` is yours. Every other method of `HandlerTrait` is
forwarded to `TextHandler` or `MapHandler`, as if the enum had
`#[dispatch(HandlerTrait)]`.

On this page:

- [The basics](#the-basics)
- [Write a method in full](#write-a-method-in-full),
  or [mark it instead](#mark-a-method-instead-of-writing-it)
- [Forward to every variant but a few](#forward-to-every-variant-but-a-few)
- [Reach unit variants and variants without an impl](#reach-unit-variants-and-variants-without-an-impl)
- [Marks under `#[cfg]`](#marks-under-cfg)
- [Attributes on the methods](#attributes-on-the-methods)
- [The impl header](#the-impl-header)
- [Which names must be in scope](#which-names-must-be-in-scope),
  [attributes on the block](#attributes-on-the-block),
  [what the block cannot hold](#what-the-block-cannot-hold)
- [Call the payloads from a method you wrote](#call-the-payloads-from-a-method-you-wrote)
- [On a struct](#on-a-struct)

## The basics

- **The enum does not list the trait in its own attribute.** The block
  is the impl. If you list the trait in both places, you get an error on
  the block.
- **The trait's options go on the block's attribute**:
  [overrides](glossary.md#override) such as `Name = Type`, and
  [`mismatch`](options.md), as in
  `#[whichever::dispatch(mismatch(same = false))] impl Same for Any {}`.
  On the enum's own attribute, which lists no trait, they are an error:
  no impl would read them there.
- **An associated type written in the block is an override too**, as if
  you had written `Name = Type` on the attribute.
- **An enum's generic associated type is declared here**, and so is a
  struct's whose field is reached through a route. No first variant can
  supply one, so you declare it in the block, and each payload's own type
  converts into it through `Into`, as for any override:

  ```rust
  type Item<'a> = AnyItem<'a> where Self: 'a;
  ```
- **A public impl over a private type writes its associated types
  here**, or with an override, when the type would come from a private
  payload or field type. rustc refuses a private type in a public impl's
  associated type; see
  [the limit](limits.md#associated-types-and-consts).
- **The block has to be in the enum's crate**, as an
  [inherent block](inherent-methods.md) does.

## Write a method in full

A method you write in the block replaces the forwarding for every
variant. This includes provided methods, so it is also the way to leave
out a payload's version of a method on purpose.

A method written under `#[cfg]` replaces the forwarding where the `cfg`
is on, and is forwarded where it is off. That is what you would write by
hand: two versions of the method under opposite `cfg`s.

In any one build, a method is either written in full or marked, never
both. See
[A method is written in full or marked, not both](#a-method-is-written-in-full-or-marked-not-both).

## Mark a method instead of writing it

A method in the block may list the variants it is forwarded to, as an
[inherent method](inherent-methods.md) does. A [mark](glossary.md#mark)
is `#[dispatch(..)]` on a method of the block, and a method with one is
marked. Its body is then the arm for every other variant:

```rust
#[whichever::dispatch]
impl whichever::foreign::Display for Category {
    /// Every other kind of category prints its own name.
    #[dispatch(Wep, Wpa, Wpa2)]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("Others")
    }
}
```

`Wep`, `Wpa` and `Wpa2` are forwarded; every other variant prints
`Others`.

The body also runs when `self` and a `Self` argument hold two different
variants.

There are three other marks:

- **`#[dispatch(*)]` on a method without a body** is the plain
  forwarding's arms, written out.
- **`#[dispatch(*)]` on a method with a body** holds the arms the enum
  handles itself. See the next section.
- **`#[dispatch(default)]` on a method without a body** leaves the method
  to the trait's default. It is neither forwarded nor written. Over a
  [restatement](restatements.md), that is the real trait's default,
  which the restatement cannot see.

### A mark names a method the trait has

Every mark names a method of the trait: `default`, `*` or a list of
variants, with a body or without one. A mark on a name the trait has in
no build is an error on the method's name:

```text
error: `Store` has no method `purge_al`, so this mark applies to nothing; did you mean `purge_all`?
```

The reason is that a marked method is not written into the impl as it
stands. The attribute writes the impl from the trait's methods, and looks
each one up in the block. So rustc never sees the name on a mark, and
cannot tell you that it is stale. Without the error, a mark on a name the
trait does not have would apply to nothing. Its body would be lost, and
the method you meant would be forwarded as if the block did not mention
it. The same method written in full gets rustc's E0407, "method `purge`
is not a member of trait `Store`".

The impl is still written, without the mark, so this error is the only
one you see.

The fine print:

- **"Did you mean"** comes when a method of the trait is one edit away
  from the name, or two edits between names of five letters or more.
- **With no close name**, the error ends "name a method of the trait,
  or drop the mark".
- **A trait method under a `#[cfg]` that is off in this build** is not
  an error. The [carrier macro](glossary.md#carrier-macro) names the
  methods each build of the trait leaves out, so a mark for one of them
  is passed over in that build without a word. See
  [A trait method under `#[cfg]`](#a-trait-method-under-cfg).
- **Behind a carrier macro written by an older `whichever`**, a mark for
  a method that is compiled out is the error, with its own ending. See
  [Behind an older carrier macro](#behind-an-older-carrier-macro).
- **Over a restatement**, the trait is the list the restatement gives,
  and the error speaks of that list. See
  [Marks in a block over a restatement](restatements.md#marks-in-a-block-over-a-restatement).
- **A mark under `#[cfg]`** gives the error only where its `cfg` is on.
  Where it is off, the mark is not in the block.

### A method is written in full or marked, not both

In any one build, a method of the block is either written in full or
marked. A mark beside a method of the same name written in full is an
error on the mark's method name:

```rust
#[whichever::dispatch]
impl Store for ReadOnly {
    fn purge_all(&self) -> &'static str {
        "written"
    }

    #[dispatch(default)]
    fn purge_all(&self) -> &'static str;
}
```

```text
error: `purge_all` is written in full in this block, so this mark applies to nothing; drop the mark or the method, or put the method under a `#[cfg]` the mark is not under
```

The reason is that a method written without a `#[cfg]` is the block's in
every build. So a mark of the same name has no build left to apply to.
Without the error, your method would stand and the mark would be ignored
without a word. Two methods of one name written by hand are rustc's
E0201, "duplicate definitions".

The impl is still written as before, with your method in it, so this
error is the only one you see.

One method per build is still right. A method written under a `#[cfg]`,
beside a mark under another `#[cfg]` or without one, is the form
[Marks under `#[cfg]`](#marks-under-cfg) describes: the mark applies in
the builds the written method leaves.

The fine print:

- **Any mark gets the error**: `default`, `*` or a list of variants, under
  a `#[cfg]` or not, as long as the method beside it is written without a
  `#[cfg]`.
- **The error follows the mark's own `#[cfg]`**, like the other errors
  about an item of the block. Where the mark's `cfg` is off, the mark is
  not in the block, and there is nothing to report.
- **When the written method is under a `#[cfg]` too**, what you see
  depends on the mark. See
  [A written method and a mark under `#[cfg]`](#a-written-method-and-a-mark-under-cfg).

## Forward to every variant but a few

When the enum handles only a few variants itself, `#[dispatch(*)]` with a
body writes the list the other way round. The body is one `match self`
that holds the arms the enum handles itself, and every variant those
arms do not name is forwarded:

```rust
#[whichever::dispatch]
impl Encode for Codec {
    /// An unknown codec is written back as it was read.
    #[dispatch(*)]
    fn encode(&self, buf: &mut Vec<u8>) -> Result<(), Error> {
        match self {
            Self::Unknown(kind, data) => {
                buf.extend_from_slice(kind);
                buf.extend_from_slice(data);
                Ok(())
            }
        }
    }
}
```

The method is the `match` you would write by hand, minus the arms that
only forward.

### The generated `match`

The generated `match` holds a forwarding arm for each other variant, in
the enum's order, then your arms as you wrote them. It has no wildcard
arm:

- A variant you add to the enum later is forwarded, with no second edit.
- A variant that holds no payload, and has no arm of yours, gives an
  error on the method. The error names the arm to write.

### Rules for your arms

- **An arm names its variants by path**, as `Self::Unknown(..)`. It
  may do so through a guard, an or-pattern, a reference or a binding
  `name @ ..`.
- **A variant an arm names is not forwarded**, whether the arm has a
  guard or not.
- **An arm that names no variant gives an error**, such as `_` or a
  plain binding. A wildcard would mean "every other variant", and that
  is what a method with a list of variants and a body already says.
- **The arms are the method's own.** They are written as they stand, in
  the declared return type, and read the fields their pattern binds.
- **The body is the `match self` and nothing else.** A body with code
  before or after its `match` gives an error, since the attribute writes
  the whole body. Write the method in full instead, and have it call an
  inherent method that holds the `match`, as in
  [Call the payloads from a method you wrote](#call-the-payloads-from-a-method-you-wrote).
- **In an `async fn`**, your arms sit where the forwarding arms sit:
  inside the future.
- **An arm under `#[cfg]`** handles its variant where the `cfg` is on.
  Where it is off, the variant is forwarded.

### When you cannot write your own arms

Two kinds of method cannot take arms of the enum's own under `*`:

- A trait method with a `Self` argument, because the argument is matched
  beside `self`, and your arm is written for `self` alone.
- A method over an enum whose every variant is under `#[cfg]`, because
  it is matched as `match *self`.

For both, list the forwarded variants in `#[dispatch(..)]` and give the
method a body for the rest.

## Reach unit variants and variants without an impl

This is how a trait reaches:

- a unit variant,
- a variant whose payload has no impl of the trait,
- a variant the enum handles itself, whether it holds a payload or not.

The method lists the other variants, or, under `*`, its body holds the
arms for these ones.

## Marks under `#[cfg]`

A mark can sit under a `#[cfg]`:

```rust
#[whichever::dispatch]
impl Shape for AnyShape {
    #[cfg(feature = "fancy")]
    #[dispatch(Circle)]
    fn name(&self) -> &'static str {
        "a shape"
    }
}
```

With the feature on, `name` is forwarded to `Circle`, and every other
variant returns `"a shape"`. With it off, `name` is forwarded to every
variant, as if the block did not mention it.

This is the rule of a
[method written under `#[cfg]`](#write-a-method-in-full), and
`#[dispatch(default)]` follows it too:

- Where the `cfg` is on, the mark applies: the method is forwarded as
  marked, or, under `#[dispatch(default)]`, left to the trait's default.
- Where it is off, a mark of the same name without `#[cfg]` applies, if
  there is one. If there is none, the method is forwarded to every
  variant.

A variant that no method can be forwarded to, such as a unit variant,
gives an error in the builds in which some method is forwarded to every
variant. In other builds, it gives none. So a mark under the trait
method's own `#[cfg]` gives no error: in every build that has the
method, the mark is on, and the method is never forwarded to every
variant.

A mark under `cfg_attr`, `#[cfg_attr(feature = "fancy", dispatch(Circle))]`,
is an error. The attribute is handed the block before rustc decides a
`cfg_attr` inside it, so the mark would be read in no build. Write the
method twice instead, under `#[cfg(..)]` with the mark and under
`#[cfg(not(..))]` without it.

### A written method and a mark under `#[cfg]`

To write a method in full in some builds and mark it in the others, put
the two under predicates that cannot both hold:

```rust
#[whichever::dispatch]
impl Store for ReadOnly {
    #[cfg(unix)]
    fn purge_all(&self) -> &'static str {
        "written"
    }

    #[cfg(not(unix))]
    #[dispatch(default)]
    fn purge_all(&self) -> &'static str;
}
```

On unix, your method stands. Everywhere else, `purge_all` is left to the
trait's default. A mark without a `#[cfg]` works too: it applies in the
builds where the written method is compiled out.

A macro cannot evaluate a `cfg` predicate, so the attribute cannot tell
in general whether the two predicates can both hold. When they can, what
you see depends on the mark:

- **`#[dispatch(default)]` under the very same `#[cfg]`** as the written
  method, spelled the same, is an error on the mark:

  ```text
  error: `purge_all` is written in full in this block under the same `#[cfg]`, so this mark applies to nothing; drop the mark or the method
  ```

  The reason: in every build that has the mark, it has your method too,
  so the mark never applies. Such a mark writes nothing, so without the
  error nothing would report it.
- **A mark that forwards, `*` or a list of variants,** under a `#[cfg]`
  that overlaps the written method's gets rustc's own E0201,
  "duplicate definitions with name `purge_all`", pointing at both
  methods. It comes in exactly the builds that have both, because the
  forwarded method is written next to yours. That error is rustc's, not
  one of this crate's.
- **`#[dispatch(default)]` under a `#[cfg]` that overlaps without being
  spelled the same**, such as `#[cfg(unix)]` on the method and
  `#[cfg(not(windows))]` on the mark, is not seen. In the builds that
  have both, your method stands and the mark does nothing. This is a
  [limit](limits.md#cfg): the attribute would have to decide the
  predicates to see it. Write the two under predicates that cannot both
  hold, such as `#[cfg(unix)]` and `#[cfg(not(unix))]`.

### A trait method under `#[cfg]`

When the trait's method is under a `#[cfg]`, write its mark as it is,
without a `#[cfg]`:

```rust
#[whichever::dispatchable]
pub trait Store {
    fn get(&self, key: &str) -> Option<u32>;
    #[cfg(feature = "purge")]
    fn purge(&self) -> Result<(), String> {
        Err(String::from("read-only"))
    }
}

#[whichever::dispatch]
impl Store for ReadOnly {
    #[dispatch(default)]
    fn purge(&self) -> Result<(), String>;
}
```

In a build where the feature is on, the trait has `purge`, and the mark
keeps it at the trait's default. In a build where the feature is off,
the trait has no `purge`, and the mark is passed over without an error.

The reason is that the [carrier macro](glossary.md#carrier-macro) names
the methods each build of the trait leaves out. So the block can tell a
mark for `purge` from a misspelt name, and you do not have to know
whether the feature is on.

A method you write in full is different. It is emitted as you wrote it,
so it needs the trait method's `#[cfg]`, as in any hand-written impl.
Without it, rustc gives E0407, "method `purge` is not a member of trait
`Store`", in the builds without the method:

```rust
#[whichever::dispatch]
impl Store for ReadOnly {
    #[cfg(feature = "purge")]
    fn purge(&self) -> Result<(), String> {
        Ok(())
    }
}
```

The fine print:

- **A mark under a `#[cfg]` of its own still works.** It is in the block
  only where its `#[cfg]` holds, as
  [Marks under `#[cfg]`](#marks-under-cfg) describes. Under the trait
  method's own `#[cfg]`, it is in every build that has the method and in
  no build that lacks it. For a feature of another crate, though, it is
  the wrong tool; see the next section.
- **Only methods are named this way.** The carrier macro does not name
  the associated types and consts a build leaves out.

#### A feature of the trait's crate

When the trait is in another crate, say `service`, its
`#[cfg(feature = "purge")]` is a feature of `service`, and your crate
cannot test it. Write the mark without a `#[cfg]`, as in the example
above. It is right whether the feature is on or off.

Do not put the mark under a feature of your own crate that turns that
one on, such as `purge = ["service/purge"]`. The reason is that Cargo
unifies features across a build. If some other crate in the build turns
on `service/purge` alone, the trait has `purge`, but your feature is
off. Your mark is then compiled out, and `purge` is forwarded instead of
kept at the default. A mark without a `#[cfg]` is right in that build
too.

A method you write in full still needs a `#[cfg]` your crate can test.
There, give your crate a feature that turns on `service/purge`, and put
the method under yours, as you would for a hand-written override.

#### Behind an older carrier macro

This needs the trait's crate to be built with a `whichever` that writes
the names: this version or a later one. A carrier macro written by an
older `whichever` does not hold them. Then a mark for a method that is
compiled out cannot be told from a misspelt one, and it is the error:

```text
error: `Store` has no method `purge`, so this mark applies to nothing; a method under a `#[cfg]` that does not hold in this build takes its mark under the same `#[cfg]`, until the trait's crate is built with this `whichever`
```

There you have two ways around it:

- Put the mark under the trait method's `#[cfg]`. For a feature of
  another crate, that is a feature of your own that turns it on,
  `purge = ["service/purge"]`, with the gap the section above describes.
- Build the trait's crate with this version of `whichever` or a later
  one.

## Attributes on the methods

A method you write or mark in the block is yours, and so are its
attributes:

- It carries what you write on it.
- It carries nothing of the trait method's own attributes, just as a
  hand-written impl inherits nothing from the trait's declaration.

Which of them gets `#[inline]` depends on its kind:

- A method you mark to be forwarded gets `#[inline]` unless you wrote an
  `#[inline(..)]` on it yourself. The attribute writes its `match`, so it
  adds what it adds to every method it writes.
- A method you write in full is emitted as you wrote it, with your
  attributes and nothing added. If you want it `#[inline]`, write that on
  it, as you would in a hand-written impl.
- A method marked `#[dispatch(default)]` is not in the impl at all: the
  trait's default runs.

Only the methods the block leaves to plain forwarding, whose signatures
the attribute writes, carry the trait method's `#[inline(..)]` and
`#[allow]`. That includes an `#[inline(..)]` written on a required trait
method, which `#[dispatchable]` keeps for the forwarding methods and
takes off the trait's own method, since rustc rejects it there. One
written under `cfg_attr` is not carried.

## The impl header

The block's header, generics and bounds included, becomes the impl's
header. It may refer to the enum's parameters however it likes:
`impl<T, Ty> Get<T> for ImmOrNode<Ty>`.
For an `unsafe trait` the block is an `unsafe impl`, as every impl of
the trait is: `unsafe impl Lend for Kind`.

So an empty block is how the impl gets a header that the enum's
attribute cannot write: generics the enum does not have, bounds, or one
instantiation. A trait generic over its own parameter is implemented for
every `F`:

```rust
#[whichever::dispatch]
impl<F: Format> Encoder<F> for AnyEncoder {}
```

The other cases:

- A trait with a lifetime the enum lacks:
  `impl<'r> Renderable<'r> for Node {}`.
- A trait implemented for one instantiation of a generic enum:
  `impl ColNames for Lazy<Raw<'static>, Parsed> {}`.
- A bound on a type parameter that the trait's own `Param: Trait` bound
  does not cover: `impl<T: Shape + Clone> Shape for Wrapper<T> {}`.
- A bound for a payload that only mentions a parameter, such as
  `Wrapped(Boxed<T>)`. The automatic bound is a bare parameter's alone:
  `Raw(T)` gets `T: Trait`, and `Boxed<T>` gets nothing, since what its
  own impl asks of `T` is not written in the enum. Write the header the
  way you would by hand: `impl<T: Shape> Shape for AnyShape<T> {}`, or
  `impl<T> Shape for Labelled<T> where Boxed<T>: Shape {}`. The enum then
  lists no trait in its own attribute.

## Which names must be in scope

The forwarding arms refer to the payload types as the enum spells them.
So a block in another module needs those names in scope there.

It also works the other way round. When the trait's signature types are
not in scope where the enum is, write an empty block in a module where
they are, such as one holding `use trait_crate::*;`. That is the place to
write the impl.

## Attributes on the block

Outer attributes on the block are carried onto the impl. So
`#[typetag::serde(name = "..")]` goes on the block. On the trait, put
`#[whichever::dispatchable]` above `#[typetag::serde]`. Then `typetag`'s
own methods belong to the block and are never forwarded.

## What the block cannot hold

These items give an error in the block:

- **A macro invocation.** The attribute cannot tell the items the macro
  would write from the ones to forward, so write those items out in the
  block instead.
- **A method without a body and without a mark.**
- **A mark that does not parse.**
- **A mark with an inherent method's option**, such as `call`.
- **A second mark on a method that already has one.**
- **`#[dispatch(default)]` on a method with a body.**
- **A mark on a name the trait has in no build**
  (see [A mark names a method the trait has](#a-mark-names-a-method-the-trait-has)).
  A mark for a method the trait has under a `#[cfg]` that is off in this
  build is not on this list: it is passed over (see
  [A trait method under `#[cfg]`](#a-trait-method-under-cfg)).
- **A mark beside a method of its name written in full**, where the
  method has no `#[cfg]`, or has the very same `#[cfg]` as a
  `#[dispatch(default)]`
  (see [A method is written in full or marked, not both](#a-method-is-written-in-full-or-marked-not-both)).

Under `#[cfg]`, each of these gives an error only where the `cfg` is on.
For a mark beside a written method, that is the mark's own `cfg`.
Where it is off, the item is not in the block, as it would not be in a
hand-written one. The block is read without it, so the method a macro
would have written, or the method the item names, is forwarded. For a
mark on a name the trait does not have, there is then nothing to report
and nothing to forward.

## Call the payloads from a method you wrote

A method you write in the block may still need the payloads' result.
Have it call an inherent `#[dispatch(*, call = name)]` method beside it:

```rust
#[whichever::dispatch]
impl AnyShape {
    #[dispatch(*, call = describe)]
    fn payload_describe(&self) -> String;
}

#[whichever::dispatch]
impl Describe for AnyShape {
    fn describe(&self) -> String {
        format!("a shape: {}", self.payload_describe())
    }
}
```

The inherent method may hold arms of the enum's own as well, for a unit
variant beside the payloads. That is the way to have code around a
`match` with your arms, which a body under `*` cannot hold:

```rust
#[whichever::dispatch]
impl AnyShape {
    #[dispatch(*, call = describe)]
    fn payload_describe(&self) -> String {
        match self {
            Self::Empty => String::from("nothing"),
        }
    }
}

#[whichever::dispatch]
impl Describe for AnyShape {
    fn describe(&self) -> String {
        let described = self.payload_describe();
        format!("a shape: {described}")
    }
}
```

See [Code around the `match`](inherent-methods.md#code-around-the-match).

## On a struct

A partial impl block over a [dispatch struct](structs.md) goes to the
field that lists the trait as the block's header spells it:

- `#[dispatch(Catalog)]` on the field, for
  `impl<..> Catalog for Env<..> {}`.
- `#[dispatch(Encoder<F>)]` on the field, for
  `impl<F, ..> Encoder<F> for Env<..> {}`.

If no field lists the trait, the block goes to the field marked with a
bare `#[dispatch]`, or to the only field, as the struct's attribute
does. See [Forwarding from a struct field](structs.md).

### Wrap some methods, forward the rest

A struct often wraps a few of a trait's methods, with a retry or a check
before the call, and forwards the others to its field as they are. You
write that as a dispatch struct with a partial impl block that holds the
wrapped methods:

```rust
#[whichever::dispatch]
pub struct Retrying {
    #[dispatch(deref)]
    inner: Box<dyn Store>,
    attempts: u32,
}

#[whichever::dispatch]
impl Store for Retrying {
    fn get(&self, key: &str) -> Result<u32, String> {
        retry(self.attempts, || self.inner.get(key))
    }
}
```

Every method the block does not hold is forwarded as it is, without the
wrapping. That includes a method added to the trait later. Nothing
reports it: the struct still builds, and its file does not change, so
the new method is not in the diff either. The call reaches the field,
which is right, but it is not retried or checked.

`#[deny(clippy::missing_trait_methods)]` on the block does not catch
this. The lint does not look at an impl a macro writes, and the
generated impl holds every method of the trait anyway, so the lint
would have nothing to report.

So when every new method of the trait has to be looked at before the
struct passes it on, write the impl by hand under
`#[deny(clippy::missing_trait_methods)]`. Then a new provided method
stops `cargo clippy` until you write it into the impl, plain or wrapped,
and a reviewer sees which. (A new required method stops the build
either way.) When the struct should pass every new method on as it is,
the partial impl block is the shorter impl, and it cannot forget one.

### Keep some methods at the default

Some wrappers keep a method at the trait's default on purpose. A
read-only wrapper refuses `purge`, and a wrapper that guards admission
refuses the calls it does not admit. Each marks the method
`#[dispatch(default)]`:

```rust
#[whichever::dispatch]
impl Store for ReadOnly {
    #[dispatch(default)]
    fn purge(&self) -> Result<(), String>;
}
```

That mark is checked against the trait. If the trait renames `purge` to
`purge_all`, or removes it, you get an error on the mark, not a wrapper
that quietly starts passing the call on. See
[A mark names a method the trait has](#a-mark-names-a-method-the-trait-has).
A method the trait adds is still forwarded without a word, as above.
