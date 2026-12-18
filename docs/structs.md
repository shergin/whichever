# Forwarding from a struct field

A [dispatch enum](glossary.md#dispatch-enum) (an enum with `#[dispatch]`
on it) is often private. It sits behind a public struct, and the struct
implements the same trait by hand, passing each call to the enum.

That hand-written half usually forwards only the required methods. So if
a payload overrides a provided method (a method with a default body), the
override never reaches the public type: the struct runs the default.

Put `#[dispatch(Trait)]` on the struct instead. It forwards to the
struct's one field, or to the field marked `#[dispatch]`, and it forwards
every method, provided ones included:

```rust
#[whichever::dispatch(FlowCtrlHooks)]
enum FlowCtrlInner {
    Window(WindowFlowCtrl),
    XonXoff(XonXoffFlowCtrl),
}

#[whichever::dispatch(FlowCtrlHooks)]
pub struct StreamFlowCtrl {
    #[dispatch]
    inner: FlowCtrlInner,
    hooks: Hooks,
}
```

`StreamFlowCtrl` has two fields, so `#[dispatch]` marks the one that every
call goes to. The `hooks` field is left alone.

Without the mark you get an error, because the attribute cannot tell
which field is meant:

```text
error: `StreamFlowCtrl` has several fields; mark the one to forward `FlowCtrlHooks` to with `#[dispatch]`, or name the trait on it, `#[dispatch(Trait)]`
```

When a field is a `Box`, an `Rc`, an `Arc` or a reference to the
target, such as `inner: Box<dyn Shape>`, the error also names
`#[dispatch(deref)]`, the mark that forwards to what the pointer points
at. A pointer to a string or a slice, such as `&'static str`, is not
taken for one, since it holds a label or a buffer. A bare `#[dispatch]`
on the pointer forwards to the pointer itself, which is right only where
the pointer implements the trait. The impl is still written, so this error is the only one you see,
and the uses of the trait compile.

## Any implementor will do

The field does not have to be a dispatch enum. Any type that implements
the trait works, so the same attribute also replaces a field-delegation
derive:

```rust
#[whichever::dispatch(Addresses)]
pub struct Beacon {
    #[dispatch]
    header: ManagementHeader,
    body: Vec<u8>,
}
```

## Several traits, several fields

A field may list the traits it is the [target](glossary.md#target) of.
The field marked with a bare `#[dispatch]` takes every trait that no
other field lists. The struct's attribute names one trait each, as an
enum's does:

```rust
#[whichever::dispatch(Rom)]
#[whichever::dispatch(Interrupt)]
#[whichever::dispatch(Named)]
pub struct Mapper {
    #[dispatch(Rom)]
    rom: Cartridge,
    #[dispatch(Interrupt)]
    signals: Signals,
    #[dispatch]
    label: Label,       // `Named`, and any other trait
}
```

### Where a trait's impl lives

A trait's impl has one home. It is either the struct's attribute, which
lists every trait whose impl it writes, or a
[partial impl block](partial-impl-blocks.md). Whichever home writes the
impl, the trait goes to the field that lists it.

### How a field lists a trait

A field lists a trait exactly as the trait's home spells it: as the
struct's attribute spells it, or as the block's header spells it.

- **Generic arguments are part of the name.** So two instantiations of one
  generic trait, `Encoder<Json>` and `Encoder<Xml>`, can go to two fields.
- **The module path is part of the name.** So two traits of one name from
  two modules can go to two fields.
- **Start from `crate`, `self`, `super` or the root** where the home's
  path starts there, as in `#[dispatch(crate::traits::Catalog)]`.

## When the impl needs its own header

Sometimes the impl needs a header the attribute cannot write, such as a
bound that ties one field's type to another's. Then the trait's home is a
partial impl block, and the field still lists the trait:

```rust
#[whichever::dispatch(Named)]
pub struct Env<S, C, N> {
    pub syntax: S,
    #[dispatch(Catalog)]
    pub catalog: C,
    #[dispatch]
    pub named: N,
}

impl<S: Sorts, C, N> Sorts for Env<S, C, N> {
    type Extractor = S::Extractor;
}

#[whichever::dispatch]
impl<S: Sorts, C: Catalog<Extractor = S::Extractor>, N> Catalog for Env<S, C, N> {}
```

Notice that the struct's attribute lists only `Named`, and leaves
`Catalog` out: the block is the impl of `Catalog`. The `Sorts` impl is
written by hand, because `Catalog` needs it as a supertrait.

When the struct's attribute forwards the supertrait as well, to another
field, the impl of `Catalog` needs that field's bound, `S: Sorts`, which
it does not write: it bounds only the field it forwards to. rustc's help
shows the bound on the struct's declaration, `pub struct Env<S: Sorts, C,
N>`. Write it there: every impl the attribute writes copies the struct's
bounds. Or keep it off the struct with a block whose header writes it.

- **A generic trait.** The block writes the trait's parameter, as in
  `impl<F, E: Encoder<F>, N> Encoder<F> for Env<E, N> {}`, and the field
  lists the trait the way the header spells it: `#[dispatch(Encoder<F>)]`.
- **Methods of the block.** A method marked `#[dispatch(*)]` goes to the
  field that lists the trait. So does a method that names that field, as
  in `#[dispatch(catalog)]`.
- **Naming another field is an error.** A trait goes to one field. To
  send it to another field, list the trait on that field instead. The
  error says:

  ```text
  error: `named` is a field of `Env`, but this trait is forwarded to `catalog`, and a trait is forwarded to one field; name the trait on `named`, `#[dispatch(Trait)]`, to forward it there
  ```

A struct that wraps some of a trait's methods, with a retry or a check
before the call, and forwards the rest is a partial impl block too. A
method added to the trait later is then forwarded without the wrapping.
To be stopped instead, list the methods the block forwards as they are
on its attribute, `#[whichever::dispatch(forward(name, ..))]`. The block
must then account for every method of the trait, and a new one is a
build error until you list it, write it or mark it. See
[Wrap some methods, forward the rest](partial-impl-blocks.md#wrap-some-methods-forward-the-rest)
and
[Account for every method with `forward(..)`](partial-impl-blocks.md#account-for-every-method-with-forward).

A wrapper may also keep a method at the trait's default on purpose, such
as a read-only wrapper that refuses `purge` with
`#[dispatch(default)] fn purge(..);` in its block. That mark is checked
against the trait. If the trait renames or removes `purge`, you get an
error on the mark, and the wrapper does not quietly start passing the call
on. With `forward(..)`, the mark is also how the block accounts for that
method. See
[Keep some methods at the default](partial-impl-blocks.md#keep-some-methods-at-the-default).

## Spelling: one name, two ways

Here the struct's attribute and the field spell one trait two ways:

```rust
#[whichever::dispatch(traits::Catalog)]
struct Env {
    #[dispatch(Catalog)]
    catalog: Books,
    #[dispatch]
    named: Label,
}
```

You get an error:

```text
error: `Catalog` on `catalog` and `traits::Catalog` on the struct spell one trait's name two ways, so `catalog` is not the field `traits::Catalog` is forwarded to; a field names a trait as the struct's attribute spells it
```

The rule: a field lists a trait as the trait's home spells it. When no
field lists the home's trait in that spelling, but a field lists it in
another, you get this error. Another spelling is:

- more or fewer path segments, as in `Catalog` and `traits::Catalog`, or
- with or without its generic arguments, as in `Encoder` and `Encoder<F>`.

Without the error, the home's trait would quietly go to the bare field,
`named`, instead. You get it at either home, the struct's attribute or a
block.

The impl is still written for the field that was meant. So this error is
the only one you see, and the calls of the trait's methods compile.

## Spelling: a typo

Here the field's trait is one letter short of the attribute's:

```rust
#[whichever::dispatch(YoutubeUrlAlg)]
#[whichever::dispatch(Managed)]
struct Env {
    #[dispatch(YoutubeUrAlg)]
    youtube: Youtube,
    #[dispatch]
    manager: Manager,
}
```

You get an error on the field:

```text
error: `YoutubeUrAlg` on `youtube` is not a trait the struct's attribute names, and `YoutubeUrlAlg`, which it names, is on no field; did you mean `YoutubeUrlAlg`? If `YoutubeUrAlg` is a partial impl block's trait, write it with a path, `self::YoutubeUrAlg`, on the field and in the block's header
```

Without it, `YoutubeUrlAlg` would quietly go to the bare field, `manager`.
You get it when the home's trait is on no field, and a field lists a
trait that the struct's attribute does not name, on the same path, one
edit away, or two between names of five letters or more. You get it at
either home: a block whose trait is `Catalog` asks the same of a field
that lists `Catalg`. The impl is still written for the field that was
meant, so this error is the only one you see. A struct of one field is
not asked, since its field takes every trait.

The struct does not see its blocks, so it cannot tell a typo from a
block's trait that happens to be that close. `Decoder` on a field, for a
block, beside an attribute whose `Encoder` goes to the bare field, gets
the error too. Write the block's trait with a path in front, on the field
and in the block's header, and it is told apart:

```rust
#[whichever::dispatch(Encoder)]
pub struct Env<R> {
    #[dispatch(self::Decoder)]
    reading: R,
    #[dispatch]
    writing: Writing,
}

#[whichever::dispatch]
impl<R: Decoder> self::Decoder for Env<R> {}
```

A field's mark that no home claims, and that is no typo of a home's
trait, is not an error. It forwards nothing, and nothing says so, because
the struct does not see its blocks. The first use of the trait then tells
you that the impl is missing.

## Functions and generic associated types

A struct's target has a type the struct names: its one field, or the
marked one, reached directly or through `deref`. So what needs no value
comes from that type, as you would write it by hand:

- **A trait method without a receiver** is the field type's,
  `<Square as Shape>::kind()`. That includes provided methods, so the
  field's override of one is what runs.
- **`-> Self` and `Option<Self>`** are built around the result, where
  the struct has no other field: `Wrapper(<Square as Shape>::unit())`.
- **A generic associated type** is the field type's too:
  `type Side<'a> = <Square as Shape>::Side<'a> where Self: 'a;`. A
  parameter named like one of the struct's is renamed, so on
  `struct Generic<T>(T)` you get
  `type Paired<T2> = <T as Shape>::Paired<T2>;`.
- **An inherent method without a receiver**, marked in an inherent
  block, is a path call on the field's type. It finds an inherent
  function before a trait's, so a constructor is one line:

```rust
#[whichever::dispatch]
pub struct Arith256(U256);

#[whichever::dispatch]
impl Arith256 {
    #[dispatch(*, call = from)]
    pub fn from_u64(v: u64) -> Self; // `Self(<U256>::from(v))`
}
```

`call` and `with` work as on any inherent method. `async fn`,
`unsafe fn` and generic functions are forwarded too. A mark may write the
call in full, `#[dispatch(*, call = from(v))]`, to hand on only the
parameters it names (see
[`call = name(a, b)`](inherent-methods.md#call--namea-b-hand-on-the-parameters-you-name)).
A `Self` parameter it leaves out is the function's own; one it names is
the error below, as without the list.

### What the field's type cannot be asked

Some functions still cannot come from the field's type:

- one that takes a `Self` argument, because a `Self` argument is
  unwrapped beside a receiver only (for an inherent function whose mark
  writes its call in full, a `Self` argument the call hands on);
- one over a field that holds a trait object, which has no function to
  call without a value;
- one over a field reached through a field or a method, whose type the
  struct does not say.

There, a provided method is left to the trait's default, and a required
one gets an error: give it a default body, or write it in a
[partial impl block](partial-impl-blocks.md). An inherent one gets an
error that asks for a body. A generic associated type over such a field
is declared in a partial impl block. `field` and `value` on an inherent
method without a receiver are an error: there is no value to read.

## A public struct over a private enum

A public struct over a private enum is what the attribute on a struct is
for. Its methods, consts and functions are forwarded as usual. When the
trait is `pub` too, an associated type is the exception: write it
yourself, with an [override](glossary.md#override) on the attribute:

```rust
#[whichever::dispatch(Store)]
enum Inner {
    Memory(Memory),
    Disk(Disk),
}

#[whichever::dispatch(Store, Item = u32)]
pub struct Handle {
    inner: Inner,
}
```

The impl then says `type Item = u32;`, as a hand-written one would.

Why: without the override, the struct takes the type from its field's
type, `type Item = <Inner as Store>::Item;`. An associated type is part
of the impl's public face, since any crate could name it as
`<Handle as Store>::Item`. So when the struct and the trait are `pub` and
`Inner` is not, rustc refuses that line:

```text
error[E0446]: private type `Inner` in public interface
```

The attribute cannot write the type for you. It does not know the type
that `<Inner as Store>::Item` stands for, and a macro cannot see that
`Inner` is private.

A generic associated type cannot be an override. Declare it in a
[partial impl block](partial-impl-blocks.md), beside the trait's other
associated types, with the struct's attribute bare:

```rust
#[whichever::dispatch]
pub struct Handle {
    inner: Inner,
}

#[whichever::dispatch]
impl Lend for Handle {
    type Item = u8;
    type Window<'a> = &'a [u8];
}
```

The same holds for a `pub` enum whose first variant holds a private
payload. A trait that is `pub(crate)` makes no public impl, so it needs
none of this; a crate-private restatement of a public trait, such as
`core::future::Future`, does. See
[troubleshooting.md](troubleshooting.md#private-type-inner-in-public-interface)
for rustc's message in full.

## A trait in some builds only

A wrapper may implement a trait on some targets only, or with some
features only. Put the trait's attribute under `cfg_attr`, mark the field
in every build, and add a bare `#[whichever::dispatch]` beside it:

```rust
#[whichever::dispatch]
#[cfg_attr(feature = "metrics", whichever::dispatch(Shape))]
pub struct Labelled {
    #[dispatch]
    shape: Square,
    pub label: String,
}
```

With the feature on, the struct forwards `Shape` to `shape`. With it off,
there is no impl, and the bare attribute still takes the mark off the
field, so the `#[dispatch]` there is no unknown attribute.

Why not put the mark under `cfg_attr` too? An attribute macro is handed
its item before any `cfg_attr` inside the item is decided, so a mark
under `cfg_attr` would be read in no build. You get an error on such a
mark, saying what to write instead.

The other way is a [partial impl block](partial-impl-blocks.md) under
`#[cfg(..)]`, with the struct registered by a bare attribute:
`#[cfg(feature = "metrics")] #[whichever::dispatch] impl Shape for
Labelled {}`.

## What is different from an enum

- **`#[dispatch(deref)]` on the field** reaches through a `Box` or another
  pointer, as it does on a variant. On a field that holds an `Arc`,
  `#[dispatch(deref, clone)]` forwards the methods that take
  `self: Arc<Self>` too, so you need not write them by hand: each call
  hands the payload a clone of the field's `Arc`, one reference count,
  as `Arc::clone(&self.inner).spawn()` would by hand. The same goes for
  an `Rc` and `self: Rc<Self>`. In a partial impl block, such a method
  may then be listed in `forward(..)`. See
  [Hand the pointer on: `clone`](routes.md#hand-the-pointer-on-clone).
  `#[dispatch(via = .source(), via_mut =
  .source_mut())]` reaches through a getter pair of the field's type, the
  mutable getter for the methods that borrow mutably; see
  [A route for a mutable borrow](routes.md#a-route-for-a-mutable-borrow).
  A trait's own routes through the field go after the trait,
  `via(field = route)` and `via_mut(field = route)`, on the struct's
  attribute or on a partial impl block's.
- **A method returning `Self`** is rebuilt only around a struct with no
  other field, because the macro has no values for the others. On a struct
  with other fields it is an error, and the method goes in a
  [partial impl block](partial-impl-blocks.md). A partial impl block works
  on a struct as it does on an enum.
- **`Option<Self>` and `Result<Self, E>`** are mapped with a path, as in
  `.map(Wrapper)`. A tuple struct has such a path; a struct with a named
  field does not. So on `struct Named { shape: Square }` they are an error
  too, and the tuple form `struct Named(Square);` avoids it. A plain
  `-> Self` on the named form is fine: it is rebuilt with braces, as it is
  for a variant whose one field is named and marked.
- **A return-position `impl Trait` is forwarded as it is.** A struct's
  `match` has one arm, so there is only one hidden type. An enum cannot do
  this.
- **A struct gets no `From` impls.**
- **`Self` arguments need no `mismatch`.** Two values of the struct always
  hold the same field, and the argument is unwrapped to it.
- **Another crate's struct is restated with `remote = path`**, as another
  crate's enum is, and the restatement lists only the fields its impls
  forward to. See
  [Structs from other crates](restatements.md#structs-from-other-crates).
