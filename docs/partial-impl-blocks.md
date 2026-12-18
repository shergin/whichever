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
- [On a struct](#on-a-struct): [wrap some methods](#wrap-some-methods-forward-the-rest)
  and [keep some at the default](#keep-some-methods-at-the-default)
- [Account for every method with `forward(..)`](#account-for-every-method-with-forward)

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
- **A trait that invokes a macro among its items** is an error of its
  own, "`Store` invokes `more!` among its items", since what the macro
  declares is not read. The macro may declare the method a mark names,
  so the mark is passed over, and the trait's error is the only one. See
  [The carrier macro](limits.md#the-carrier-macro).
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
- **A mark with an inherent method's option**, such as `call`, with a
  list or without one. A trait method is called by its own name, and has
  the trait's signature on both sides, so there is no name to change and
  no parameter to leave out. A mark here takes `via` only.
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

With [`forward(..)`](#account-for-every-method-with-forward) on the
block's attribute, the block must also account for every method of the
trait, and no entry of the list may name a method the block writes or
marks without a `#[cfg]`. Those errors are on the list, not on an item.
A method written or marked under a `#[cfg]` accounts for its name in
every build, but the builds where that `#[cfg]` is off do not forward
it unless the list names it too. A required method there is an error on
the item. See
[`forward(..)` and `#[cfg]`](#forward-and-cfg).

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

The inherent method may take a parameter the payloads' method does not,
for an arm of the enum's own to read, and hand on only the others with
[`call = name(a, b)`](inherent-methods.md#call--namea-b-hand-on-the-parameters-you-name).
Your trait method then passes that value in.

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

A wrapper that holds its store in an `Arc` instead, `inner: Arc<Disk>`,
may have to forward methods that take `self: Arc<Self>`, such as a
`spawn` that keeps the store alive in a task. Write
`#[dispatch(deref, clone)]` on the field, and those are forwarded too,
each handed a clone of the field's `Arc`, so the block need not write
them out as `Arc::clone(&self.inner).spawn()`. A clone is one reference
count a call, which is why you have to ask for it. See
[Hand the pointer on: `clone`](routes.md#hand-the-pointer-on-clone).

Every method the block does not hold is forwarded as it is, without the
wrapping. That includes a method added to the trait later. On its own,
the block does not report it: the struct still builds, and its file does
not change, so the new method is not in the diff either. The call
reaches the field, which is right, but it is not retried or checked.

`#[deny(clippy::missing_trait_methods)]` on the block does not catch
this. The lint does not look at an impl a macro writes, and the
generated impl holds every method of the trait anyway, so the lint
would have nothing to report.

So when every new method of the trait has to be looked at before the
struct passes it on, list the methods the block forwards as they are in
`forward(..)` on the block's attribute:

```rust
#[whichever::dispatch(forward(name))]
impl Store for Retrying {
    fn get(&self, key: &str) -> Result<u32, String> {
        retry(self.attempts, || self.inner.get(key))
    }
}
```

Then a new method of the trait, required or provided, stops the build
until you list it, write it or mark it, and a reviewer sees which. See
[Account for every method with `forward(..)`](#account-for-every-method-with-forward).

When the struct should pass every new method on as it is, leave the
option off. The block is then the shorter impl, and it cannot forget a
method.

A hand-written impl under `#[deny(clippy::missing_trait_methods)]` is
the other way to be stopped. It stops `cargo clippy`, not the build, and
only for a new provided method: a new required method stops the build
of any impl.

#### What `forward(..)` checks, and what it leaves to other tools

Under `forward(..)`, `cargo build` checks the block against its trait.
A method the trait gains is an error until you list it, write it or
mark it. A mark or an entry for a method the trait renamed or removed
is an error too.

Two checks stay a job for a tool that reads the whole crate, such as a
CI check or a lint, because the build of one impl sees only that impl:

- **An inventory of every impl of the trait**, to find the wrappers
  that should list what they forward and do not.
- **A method kept at the default going stale.** Where a block marks a
  method `#[dispatch(default)]` because the type it wraps keeps the
  default too, and that type later overrides the method, the mark still
  names a method of the trait, so the block still builds. The wrapper
  goes on running the trait's default, not the wrapped type's override.

#### Reading a block from its source

This part is for you if you write a tool that reads the source, such as
a CI check that audits wrappers, or a lint.

A partial impl block shows only the methods written or marked in it,
but the impl it becomes has every method of the trait. So read a block
by this rule: every method of the trait that the block does not show is
forwarded. Under `forward(..)`, every such method is also named in the
list, since a block that leaves one out does not build. The methods the
block does show are:

- **written in full**: the block's own;
- **marked `#[dispatch(*)]` or with a list of variants**: forwarded,
  with the body, if there is one, as the arm for the other variants;
- **marked `#[dispatch(default)]`**: kept at the trait's default.

The fine print:

- **Over a [restatement](restatements.md)**, the trait is the list the
  restatement gives. A method of the real trait that the restatement
  does not list is kept at the default without a mark.
- **On an enum, a provided method without a receiver** that the block
  does not write is kept at the trait's default, since there is no
  variant to forward it to. A struct forwards it to its field's type.
  Under `forward(..)` it still has to be accounted for, but an entry
  that names it is accepted and the method is still kept at the trait's
  default, not forwarded.
- **Under a `#[cfg]`**, what the block holds can differ from build to
  build; see [Marks under `#[cfg]`](#marks-under-cfg) and
  [`forward(..)` and `#[cfg]`](#forward-and-cfg).
- **A marked method without a body**, such as
  `#[dispatch(default)] fn purge(&self) -> Result<(), String>;`, is not
  an `ImplItem::Fn` to `syn` 2: it parses inside an impl block as
  `ImplItem::Verbatim`. A tool that looks only at `ImplItem::Fn` misses
  every such mark. Parse the verbatim tokens as a `syn::TraitItemFn` to
  read the mark and the signature.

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
A method the trait adds is still forwarded without a word, as above,
unless the block lists what it forwards in `forward(..)`. Then the new
method is an error until you decide, and a mark such as this one is how
the block accounts for a method it keeps at the default.

## Account for every method with `forward(..)`

A partial impl block forwards every method it does not hold. That
includes a method the trait gains later. For a wrapper whose block wraps
its methods, with a retry, a check or a lock, the new method is then
forwarded without the wrapping, and nothing says so.

`forward(..)` on the block's attribute lists the methods the block
forwards as they are. With it, the block accounts for every method of
the trait, so a new method is a build error until someone decides what
the block does with it:

```rust
#[whichever::dispatch(forward(name, audit))]
impl Store for Retrying {
    fn get(&self, key: &str) -> Result<u32, String> {
        retry(self.attempts, || self.inner.get(key))
    }

    /// A retry would repeat the side effect.
    #[dispatch(default)]
    fn rotate(&self) -> Result<u32, String>;
}
```

`get` is retried, `rotate` stays at the trait's default, and `name` and
`audit` are forwarded as they are. Had the block been written before
the trait gained `audit`, with `forward(name)`, the new method would stop
the build with one error on `forward`:

```text
error: `audit` is a method of `Store` that this block does not write, mark or list, and `forward(..)` has the block account for every method; list it to forward it as it is, write it in the block, or leave a provided method to the trait's default with `#[dispatch(default)]`
```

You then make the choice the error names:

- **List it** in `forward(..)` to forward it as it is.
- **Write it** in the block, to wrap it like `get`.
- **Mark it** `#[dispatch(default)]`, for a provided method that should
  stay at the trait's default, like `rotate`.

Leave the option off for a wrapper that only passes calls on. There, a
new method should be forwarded, and the block does that with no edit.

### The rule

Every method of the trait, required or provided, is in one of three
places:

- **written** in the block;
- **marked** in it, with `#[dispatch(*)]`, `#[dispatch(default)]` or a
  list of variants;
- **named** in `forward(..)`.

`forward()` with an empty list is valid. Then every method is written or
marked, so a block that wants a signature for every method can have one.

With the list, the block forwards what the list names and what it marks,
and nothing else. The reason: under the list, nothing should be
forwarded that nobody named. This matters for an item under a `#[cfg]`;
see [`forward(..)` and `#[cfg]`](#forward-and-cfg).

The fine print:

- **Several methods missing are one error**, because an upgrade of the
  trait's crate can add several methods at once, and you see them
  together:

  ```text
  error: `audit` and `rotate` are methods of `Store` that this block does not write, mark or list, and `forward(..)` has the block account for every method; list each to forward it as it is, write it in the block, or leave a provided method to the trait's default with `#[dispatch(default)]`
  ```

- **The impl is still written.** A provided method the block leaves out
  stays at the trait's default, since under the list nothing is
  forwarded that nobody named. A required method it leaves out is
  forwarded, so that the impl is whole. So each error on the list is the
  only one you see: a missing method adds no error of its own, unless it
  is required and cannot be forwarded either.
- **Only methods count.** Associated types and consts need no entry: an
  override or the first variant supplies them as before.
- **An enum's block works the same way** as a struct's.
- **On an enum, an entry may name a provided method without a
  receiver**, and it is accepted, but the method is still kept at the
  trait's default, not forwarded, since there is no variant to forward
  it to. `#[dispatch(default)]` on the method says the same thing
  plainly.

### Errors on an entry

Each of these is an error on the entry's own name in the list:

- **A name the trait does not have.** As with a mark, rustc never sees
  the names in the list, so without the error a method the trait renamed
  would leave an entry that forwards nothing:

  ```text
  error: `Store` has no method `adit`, so `forward(..)` has nothing to forward by that name; did you mean `audit`?
  ```

  "Did you mean" follows the same rule as for a mark (see
  [A mark names a method the trait has](#a-mark-names-a-method-the-trait-has)).
  With no close name, the error ends "name a method of the trait, or
  drop the entry". As with a mark, a trait that invokes a macro among
  its items gets its own error instead, since the macro may declare the
  method the entry names.
- **A name listed twice**, which says nothing the first entry did not:

  ```text
  error: `name` is listed twice in `forward(..)`; list it once
  ```

- **A method the block also writes or marks without a `#[cfg]`.** The
  block holds that method in every build, so the entry has no build to
  forward it in:

  ```text
  error: `get` is written in this block without a `#[cfg]`, so it is the block's in every build and `forward(..)` has none to forward it in; drop it from the list
  ```

  For a marked method, it reads "is marked in this block without a
  `#[cfg]`". A method the block writes or marks under a `#[cfg]` may be
  listed too: that means "forward it in the other builds" (see
  [`forward(..)` and `#[cfg]`](#forward-and-cfg)).

A listed method that cannot be forwarded gets its usual error, on its
name in the list. One that takes `self: Pin<Box<Self>>` gets:

```text
error: `pinned` takes `self: Pin<Box<Self>>`, a receiver that is not forwarded; the receivers are `self`, `&self`, `&mut self`, `self: Box<Self>`, `self: Pin<&Self>` and `self: Pin<&mut Self>`, and `self: Rc<Self>` or `self: Arc<Self>` over a pointer marked `clone`; leave it to the trait's default with `#[dispatch(default)] fn pinned(..);` in a `#[whichever::dispatch] impl Store for Retrying` block, or write it there
```

That helps most when the trait is in another crate. Unlisted, the same
error lands on the block's header, and only the method's name in the
sentence says which method it means. A method that takes
`self: Arc<Self>` may be listed when the field is marked
`#[dispatch(deref, clone)]`; without `clone`, it gets its error on the
field.

### `forward(..)` and `#[cfg]`

**A listed method the trait has under a `#[cfg]` that is off in this
build** is passed over there, and forwarded in the builds that have it.
So the list needs no `#[cfg]`, and it stays right when another crate
turns on a feature of the trait's crate. This works the way a mark does;
see [A trait method under `#[cfg]`](#a-trait-method-under-cfg).

**Behind a carrier macro written by an older `whichever`**, such an
entry cannot be told from a misspelt one, and it is the error:

```text
error: `Store` has no method `purge`, so `forward(..)` has nothing to forward by that name; a method under a `#[cfg]` that does not hold in this build is marked in the block under that `#[cfg]`, until the trait's crate is built with this `whichever`
```

There, take the entry out and mark the method in the block under the
trait method's `#[cfg]`, `#[dispatch(*)]` for a plain forward, or build
the trait's crate with this version of `whichever` or a later one. See
[Behind an older carrier macro](#behind-an-older-carrier-macro).

**A method is accounted for by its name.** A method the block writes or
marks under a `#[cfg]` of the block's own accounts for that method in
every build. The reason: Cargo unifies features across a build. If the
check counted per build, another crate turning a feature on could make
a method "missing" with no edit to the block, where a hand-written impl
builds.

**What runs where that `#[cfg]` is off** depends on the list, since with
the list the block forwards only what it names and marks:

```rust
#[whichever::dispatch(forward(name, audit, rotate))]
impl Store for Retrying {
    #[cfg(feature = "retry")]
    fn get(&self, key: &str) -> Result<u32, String> {
        retry(self.attempts, || self.inner.get(key))
    }

    #[cfg(feature = "retry")]
    fn audit(&self) -> Result<u32, String> {
        retry(self.attempts, || self.inner.audit())
    }
}
```

- **The list names the method too**, as `audit` here: it is forwarded
  in those builds. So listing a method the block writes or marks under a
  `#[cfg]` is right, and means "forward it in the other builds".
- **The list does not name it, and the trait gives it a default**: it is
  left to the trait's default in those builds, as a hand-written impl
  has it.
- **The list does not name it, and it is required**, as `get` here: it
  has no body in those builds, and that is an error there, on the item:

  ```text
  error: `get` has no default body in `Store`, and this block holds it under a `#[cfg]` only, so the other builds have nothing for it; list it in `forward(..)` to forward it there, or write it for them too
  ```

  A hand-written impl gets rustc's E0046 in the same builds.

The reason is the case that showed it. A wrapper writes a method under a
feature of its own crate. Another crate in the build turns on the trait
crate's feature alone, so the trait's method is there and the wrapper's
is compiled out. Forwarded there, the method would run unwrapped, and
nobody named it to be forwarded. It runs the trait's default instead,
as the hand-written impl does.

A block without `forward(..)` is as before: there, a method under a
`#[cfg]` that is off is forwarded (see [Marks under `#[cfg]`](#marks-under-cfg)).

### Where the option goes

- **On a partial impl block's attribute only.** On the enum's or the
  struct's own attribute it is an error, because that attribute forwards
  every method of the trait, and there is no block to account for:

  ```text
  error: `forward(..)` lists the methods a partial impl block forwards as they are, and goes on the block's attribute; the struct's own attribute forwards every method of the trait
  ```

  On an enum, it reads "the enum's own attribute".
- **Beside other attributes.** An attribute such as
  `#[async_trait::async_trait]` on the block may be above or below
  `#[whichever::dispatch(forward(..))]`. The list may run over many
  lines.
- **Over a [restatement](restatements.md)**, the trait is the list the
  restatement gives. So the check covers the methods the restatement
  lists, and cannot see the real trait's other methods. A name the
  restatement does not list is an error:

  ```text
  error: the restatement of `Thing` lists no method `second`, so `forward(..)` has nothing to forward by that name; list `second` there to forward it
  ```
