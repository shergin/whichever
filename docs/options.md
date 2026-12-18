# Options

Options on the enum go inside `#[dispatch(..)]`, after the trait path,
as in `#[whichever::dispatch(Storage, Error = StorageError)]`. A few
options go on a variant, on a trait method or on a marked field instead.

An override, a `mismatch` and a `via(..)` route belong to the trait
they follow. Write them after the trait path. If you write one on an
attribute that lists no trait, you get an error on the option, because no
impl would read it there. For a trait implemented by a
[partial impl block](partial-impl-blocks.md), these options go on the
block's attribute instead.

When the enum lists exactly one trait on its own attributes, the option
is still read beside that trait, so the impl is the one you meant and the
error stands alone. With two or more traits, or with none (a partial impl
block), it is not read anywhere. A name close to one of the enum's own
options, such as `form = false`, gets "did you mean `from = ..`?" instead,
and is not read either.

| Option | Where you write it | What it does |
| --- | --- | --- |
| [`Name = Type`](#name--type-override-an-associated-type) | on the enum, after the trait path | Fixes an associated type; results are converted into it. |
| [`Name = value`](#name--value-override-an-associated-const) | on the enum, after the trait path | Fixes an associated const. |
| [`mismatch(method = expr, ..)`](#mismatch-what-to-return-when-two-variants-differ) | on the enum, after the trait path | What `method` returns when `self` and a `Self` argument hold different variants. One entry per method. |
| [`mismatch = expr`](#mismatch-what-to-return-when-two-variants-differ) | on a trait method | The same, decided once by the trait's author. |
| [`from = false`](#from--false-no-from-impls) | on the enum, after the trait path | No `From<Payload>` impls. |
| [`try_from = true`, `ref`, `ref_mut`](#try_from-get-the-payload-back-out) | on the enum, after the trait path | Adds `TryFrom<Enum> for Payload`, and the by-reference forms. |
| [`into = Target`](#into--target-convert-the-enum-into-another-type) | on the enum, after the trait path | Adds `From<Enum> for Target`. |
| [`via(Variant = route, ..)`](#viavariant--route-a-route-for-one-trait) | on the enum, after the trait path | A route through `Variant` for this trait only. One entry per variant. |
| [`via_mut(Variant = route, ..)`](#viavariant--route-a-route-for-one-trait) | on the enum, after the trait path | The same, for the methods that borrow the target mutably. |
| [`from = false`](#options-on-a-variant) | on a variant | Leaves the variant out of `From` and `TryFrom`. |
| [`try_from = true`](#options-on-a-variant) | on a variant | Adds `TryFrom` for this variant's payload alone. |
| [`deref`](#options-on-a-variant) | on a variant, or on the marked field | Calls the trait on what the payload dereferences to. |
| [`clone`](routes.md#hand-the-pointer-on-clone) | beside `deref`, on a variant or a field that holds an `Rc` or an `Arc` | Forwards a method that takes `self: Rc<Self>` or `self: Arc<Self>` by handing the payload a clone of that pointer, one reference count a call. |
| [`via = route`](#options-on-a-variant) | on a variant, or on the marked field | Calls the trait on a field of the payload, or on what a method returns. |
| [`via_mut = route`](#options-on-a-variant) | on a variant, or on the marked field | The route the methods that borrow the target mutably take instead. |
| [`#[dispatch]`](#the-marked-field) | on one field of a variant | Picks the field to forward to, in a variant with several fields or a named one. |
| [`remote = path`](restatements.md#enums-from-other-crates) | on the enum or the struct | Restates an enum or a struct another crate defines, so you can dispatch traits on it. |
| [`#[dispatch(Trait)]`](structs.md#several-traits-several-fields) | on a field of a struct | Makes the field the target of `Trait`. |
| [`forward(method, ..)`](#forwardmethod--the-methods-a-block-forwards-as-they-are) | on a partial impl block's attribute | The methods the block forwards as they are. The block must then account for every method of the trait. |
| [`with`, `call`, `field`, `value`, `via`](#options-on-an-inherent-methods-mark) | on a method's mark in an inherent block | What each forwarding arm of that method becomes. |

## `Name = Type`: override an associated type

Without this option, the enum takes each associated type from its first
variant. `Name = Type` sets it on the enum instead. Each variant's own
type then only has to convert into it, so variants with different error
types can share one enum:

```rust
#[whichever::dispatchable]
pub trait Storage {
    type Error;
    fn load(&self, key: &str) -> Result<u32, Self::Error>;
}

impl Storage for Memory {
    type Error = StorageError;
    // ..
}

impl Storage for Disk {
    type Error = io::Error; // and `io::Error: Into<StorageError>`
    // ..
}

#[whichever::dispatch(Storage, Error = StorageError)]
pub enum AnyStorage {
    Memory(Memory),
    Disk(Disk),
}
```

`AnyStorage::load` returns `Result<u32, StorageError>`. The `Disk` arm
converts its `io::Error` on the way out.

What a method returns is converted:

- `Self::Name` is converted with `Into`.
- `Result<_, Self::Name>` is converted with `map_err(Into::into)`.
- `Option<Self::Name>`, `Result<Self::Name, E>` and
  `Result<Self, Self::Name>` are mapped the same way.
- A tuple holding `Self::Name` is taken apart and each element converted.

### Arguments are not converted

An argument that names the type is handed to the payload as it is. That
includes a closure over the type. So a method that takes `Self::Name`
compiles only where every payload's own `Name` already is the override's
type.

For example, `Item = u8` over payloads whose `Item` is `u8` forwards
every method. But `Item = Wide` over a `Range<u32>` and a `Range<u64>`
stops at the methods of `foreign::Iterator` that take a closure over
`Self::Item`: `fold`, `any`, `max_by` and the rest. There you get a type
error from rustc in that arm. A hand-written arm would need a closure that converts each item,
and the attribute does not write closures.

You have two ways out:

- [Restate the trait](restatements.md#payloads-with-different-items)
  with only the methods you want to forward, as that page shows for
  `Iterator`. The other methods then use
  the trait's default.
- For a method or two, leave each one to the trait's default with
  `#[dispatch(default)]` in a
  [partial impl block](partial-impl-blocks.md).

## `Name = value`: override an associated const

`Name = value` fixes the associated const `Name`, instead of taking it
from the first variant. Use it for a const that differs per payload by
design, such as a kind discriminator:

```rust
#[whichever::dispatch(Proof, KIND = "any")]
pub enum AnyProof {
    Encoding(EncodingProof), // KIND = "encoding"
    Ordering(OrderingProof), // KIND = "ordering"
}
```

Without the option, the enum would take `"encoding"` from the first
variant, and the
[agreement check](what-is-generated.md#associated-consts-and-the-agreement-check)
would give you an error on `Ordering`.

## `mismatch`: what to return when two variants differ

A method with a `Self` argument, such as `fn congruent(&self, other:
&Self) -> bool`, matches `self` and `other` together. When they hold
different variants, there is no payload method to call, and the method
returns the mismatch expression instead.

The trait's author can decide it once, on the trait method:

```rust
#[whichever::dispatchable]
pub trait Shape {
    /// Two different kinds of shape are never congruent.
    #[dispatch(mismatch = false)]
    fn congruent(&self, other: &Self) -> bool;
}
```

Or you decide it on the enum, for each method by name:

```rust
#[whichever::dispatch(Shape, mismatch(congruent = false))]
pub enum AnyShape {
    Circle(Circle),
    Square(Square),
}
```

When the trait gives the method a body, there is a third way: leave it
to that default with `#[dispatch(default)]` in a
[partial impl block](partial-impl-blocks.md). The default calls the
forwarded methods on both values, so it looks at them, where a fixed
expression cannot.

Without either, you get an error naming the method. An enum with one
variant is the exception: it has no second variant to meet, and gets no
mismatch arm.

### What the expression can use

- The method's parameters, a `Self` argument included.
- `self`, when the method takes `&self`. Under `&mut self` and `self`,
  the receiver is moved into the `match`, so the expression cannot use it.
- On the trait method only: the method's own generic parameters, as in
  `#[dispatch(mismatch = T::default())]`.

### When a generic parameter is renamed

When the impl renames a method's generic parameter (see
[What is generated](what-is-generated.md#renamed-generic-parameters)),
the trait method's expression follows the new name: `T::default()`
becomes `T2::default()`.

- The rename reaches inside a macro's arguments, and into the
  placeholders of a format macro's format string: `format!("{N}")`.
- Any other string is text and stays as you wrote it. So does the input
  of `stringify!` and `cfg!`.
- A macro of your own that quotes its input as text cannot be told apart
  from one that runs it, so its input is renamed like code.

### Where paths resolve

A path in the expression on the trait method resolves where the enum is,
as the types in the signatures do. So a helper next to the trait is
spelled from `crate::`, as in `crate::shapes::never_congruent()`.

### Methods under `#[cfg]`

A method the trait declares under a `#[cfg]` takes its mismatch on the
trait method, which travels with the method under its `cfg`. On the enum,
`mismatch(method = ..)` would refer to nothing in a build where the `cfg`
is off, and you get an error.

### Methods that return a future

- Where the arms are awaited, the expression is the future's output. This
  is the case for an `async fn`, an `impl Future`, and a boxed future
  whose output is converted.
- Where a boxed future is forwarded as it is, the expression is a value of
  the declared future type.

## `from = false`: no `From` impls

By default the enum gets `From<Payload>` for each variant.
`from = false` turns them all off:

```rust
#[whichever::dispatch(Shape, from = false)]
pub enum AnyShape {
    Circle(Circle),
    Square(Square),
}
```

- A payload type that two variants hold gets no `From` either way: there
  would be two impls of the same `From`, one per variant.
- To leave out one payload, put `#[dispatch(from = false)]` on its
  variant instead (see [Options on a variant](#options-on-a-variant)). Do
  this when you write that `From` by hand or a derive supplies it, because
  a second impl of the same `From` is a conflict.
- Some payloads cannot have a `From` at all, and you get an error that
  asks for `from = false`. A payload that is a type parameter of the
  enum, `Iter(I)`, would overlap the other variants' `From` impls. A
  payload that is an associated type of a type parameter, `Out(S::Out)`
  or `Out(<S as Source>::Out)`, may be any type, the enum included, so its
  `From` would overlap `From<T> for T`, even with one variant. A
  projection from a concrete type, `<Fixed as Source>::Out`, is fine: it
  gets its `From`.

### An enum inside an enum

The `From` impls reach one level. An enum held by another,
`Round(Round)` in `enum Flat`, gives the outer enum `From<Round>`, and
nothing for `Round`'s own payloads. The outer attribute cannot see what
the inner enum holds, so `Flat::from(Circle(1))` does not compile.

Write the second level yourself, once. Leave the variant's own `From`
out with `#[dispatch(from = false)]`, and add one blanket impl that goes
through the inner enum's `From`:

```rust
#[whichever::dispatch(Shape)]
pub enum Flat {
    Square(Square),
    #[dispatch(from = false)]
    Round(Round),
}

impl<T> From<T> for Flat
where
    Round: From<T>,
{
    fn from(value: T) -> Self {
        Flat::Round(Round::from(value))
    }
}
```

Now `Flat::from(Circle(1))` converts a leaf of `Round`, and
`Flat::from(round)` still works, through `core`'s `From<T> for T`. That
is also why the variant's own `From<Round>` must be off: the two would
overlap. An enum that holds `Flat`, written the same way, reaches a third
level through `Flat`'s impl. The impl does not grow when `Round` gains a
variant.

The fine print:

- One such impl fits an enum. A second inner enum's blanket impl
  overlaps the first, whatever their payloads.
- An inner enum from another crate beside a direct payload from another
  crate does not work either: rustc says that upstream crates may add a
  `From` impl that would overlap.

## `try_from`: get the payload back out

`try_from = true` adds `TryFrom<Enum> for Payload` for every payload type:

```rust
#[derive(Debug)]
#[whichever::dispatch(Shape, try_from = true)]
pub enum AnyShape {
    Circle(Circle),
    Square(Square),
}

let circle = Circle::try_from(shape).unwrap();
```

The error type is the enum itself, so when the value holds another
variant, you get it back. That is why `.unwrap()` on the result needs the
enum to be `Debug`.

Two wider forms add the by-reference impls. The words are the ones
`derive_more` uses.

| Option | Adds |
| --- | --- |
| `try_from = true` | `TryFrom<Enum> for Payload` |
| `try_from = ref` | the above, and `TryFrom<&Enum> for &Payload` |
| `try_from = ref_mut` | both of the above, and `TryFrom<&mut Enum> for &mut Payload` |

Each by-reference impl hands the reference back as the error.

## `into = Target`: convert the enum into another type

`into = Target` adds `From<Enum> for Target`. Each arm converts its
payload through the payload's own `Into<Target>`. Say every message type
converts into one wire type; then the enum converts in one line too:

```rust
#[whichever::dispatch(Message, into = Wire)]
pub enum AnyMessage {
    Ping(Ping), // impl From<Ping> for Wire
    Data(Data), // impl From<Data> for Wire
}

let wire: Wire = message.into();
```

- You can repeat the option for several targets.
- Every variant has to hold a payload and nothing beside it, because
  `From<Enum> for Target` has to convert every variant.
- A variant under `#[dispatch(from = false)]` is converted like the rest.
  `from = false` leaves it out of the `From` and `TryFrom` impls into and
  out of the enum, but not out of `into`, which has to cover every variant
  to be a `From` at all.

## Options on a variant

Six options go on a variant, in `#[dispatch(..)]` above it:

```rust
#[whichever::dispatch(Shape)]
pub enum AnyShape<'a> {
    #[dispatch(deref)]
    Boxed(Box<Circle>),
    #[dispatch(deref)]
    Borrowed(&'a Square),
    #[dispatch(via = .shape)]
    Labelled(Labelled),       // struct Labelled { shape: Square, label: String }
    #[dispatch(from = false)]
    Name(String),             // String implements `Shape` here
    Plain(Square),
}
```

- **`from = false`** leaves the variant out of the `From` and `TryFrom`
  impls. Use it for a payload such as `String` that should not convert
  into the enum. An `into` target still converts the variant, because
  `into` has to cover every variant.
- **`try_from = true`** adds the `TryFrom` impl for this variant's payload
  alone.
- **`deref`** calls the trait on what the payload dereferences to. So a
  `Box<T>`, `Rc<T>`, `Arc<T>`, `&T` or `&mut T` payload is forwarded like
  a plain `T`.
- **`clone`**, beside `deref` on a variant that holds an `Rc` or an
  `Arc`, forwards a method that takes `self: Rc<Self>` or
  `self: Arc<Self>`: the payload is handed a clone of the variant's own
  pointer, `#[dispatch(deref, clone)] Shared(Arc<Circle>)`. The clone
  costs one reference count a call, which the signature does not ask
  for, so it is never done unasked. Without `deref`, `clone` is an error
  that says to write `#[dispatch(deref, clone)]`, and the variant is
  otherwise read as if `deref` were there, so that error stands alone.
  See [Hand the pointer on: `clone`](routes.md#hand-the-pointer-on-clone).
- **`via = route`** calls the trait on a field of the payload, or on what
  a method of it returns.
- **`via_mut = route`** is the route that the methods borrowing the
  target mutably take instead, such as a getter that lends mutably
  beside one that lends shared: `#[dispatch(via = .data(), via_mut =
  .data_mut())]`.

`deref`, `via` and `via_mut` are routes, and `clone` goes with `deref`.
[Reaching the target](routes.md) has everything about them.

### The marked field

A variant with several fields, or with one named field, marks the field
to forward to with `#[dispatch]`:

```rust
#[whichever::dispatch(Shape)]
pub enum AnyShape {
    Tagged(#[dispatch] Square, u32),
    Row { id: u32, #[dispatch] cell: Square },
}
```

Without the mark, you get an error on the variant.

The marked field takes `deref`, `clone` beside it, `via = route` and
`via_mut = route`, and nothing else. A route for a mutable borrow goes on the variant or on its
field, not on both, or you get an error:

- The conversion options (`from`, `try_from`) go on the variant, because
  the conversions belong to the variant.
- The field cannot list a trait, because the variant is the target of
  every trait its enum dispatches.

## `via(Variant = route)`: a route for one trait

A route on a variant applies to every trait. When each trait needs a
different route through the same variant, write the route on the enum's
attribute for that trait:

```rust
#[whichever::dispatch(Area, via(Pair = .1))]
#[whichever::dispatch(Named, via(Pair = .0))]
pub enum Any {
    Pair((Label, Square)),
    Plain(Square),
}
```

For that trait, it wins over the variant's own routes: both its `via`
and its `via_mut`.

`via_mut(Pair = route)` gives the trait its own route for the methods
that borrow the target mutably. Given alone, it replaces the variant's
`via_mut` only, and the variant's `via` still serves the other methods.
See [A route for a mutable borrow](routes.md#a-route-for-a-mutable-borrow).

## `forward(method, ..)`: the methods a block forwards as they are

A [partial impl block](partial-impl-blocks.md) forwards every method it
does not hold, a method the trait gains later included. `forward(..)` on
the block's attribute lists the methods the block forwards as they are.
The block must then account for every method of the trait, so a new one
is a build error until you decide what the block does with it:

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

- **The rule.** Every method of the trait, required or provided, is
  written in the block, marked in it, or named in the list. `forward()`
  with an empty list is valid: then every method is written or marked.
- **What is forwarded.** With the list, the block forwards what the list
  names and what it marks, and nothing else. So in a build where a
  method the block writes under a `#[cfg]` is compiled out, it is
  forwarded only if the list names it too; otherwise it runs the trait's
  default, and a required method is an error there.
- **Where it goes.** On a partial impl block's attribute only, of an enum
  or of a struct. On the enum's or the struct's own attribute it is an
  error, because that attribute forwards every method of the trait.
- **Methods only.** Associated types and consts need no entry.
- **When to leave it off.** A wrapper that only passes calls on wants
  every new method forwarded.

The errors, `#[cfg]` and restatements are in
[Account for every method with `forward(..)`](partial-impl-blocks.md#account-for-every-method-with-forward).

## Options on an inherent method's mark

A method of an [inherent block](inherent-methods.md) is marked with the
variants it is forwarded to, `#[dispatch(Circle)]` or `#[dispatch(*)]`.
Options follow the variants, and change what each forwarding arm
becomes:

| Option | The arm becomes |
| --- | --- |
| (none) | `inner.method(args)`, every parameter handed on in the method's order |
| [`with = path`](inherent-methods.md#with--path-wrap-the-result) | `path(inner.method(args))` |
| [`call = name`](inherent-methods.md#call--name-forward-to-a-method-with-another-name) | `inner.name(args)`, every parameter handed on in the method's order |
| [`call = name(a, b)`](inherent-methods.md#call--namea-b-hand-on-the-parameters-you-name) | `inner.name(a, b)` |
| [`field = name`](inherent-methods.md#field--name-read-a-field) | the field `inner.name`, borrowed or read |
| [`value`](inherent-methods.md#value-return-the-target-itself) | the target itself, borrowed or read |
| [`via = route`](inherent-methods.md#via--route-reach-the-target-another-way) | the call or place, on the target the route reaches, whatever the method borrows |

`call = name(a, b)` writes the call in full. Each argument is a
parameter of the marked method, by its name, and one list serves every
forwarding arm. It may name parameters in any order, one more than once,
or none, `call = name()`. A parameter it leaves out is the method's own:
your arms under `*` read it, or the method's body for the variants the
mark does not list, so the method may take more than the payloads'
method does. The receiver is not listed, and an argument is a name, not
an expression. rustc judges the call as it would a hand-written arm,
on the argument in the mark: E0061 for a wrong count, E0308 for a wrong
type, E0382 for a value that is not `Copy` named twice (a `Copy` value
or a shared reference may be).

`call` makes no sense beside `field` or `value`, which make no call, and
is an error there. In a [partial impl block](partial-impl-blocks.md),
none of these options is taken but `via`: a trait method is called by
its own name, with the trait's signature on both sides.

## Dispatching several traits

Repeat the attribute, one trait per attribute. A supertrait is one more
attribute:

```rust
#[whichever::dispatch(Shape)]
#[whichever::dispatch(Drawable)]
pub enum AnyShape { /* .. */ }
```

The options after a trait are that trait's, so a list of traits in one
attribute, `#[whichever::dispatch(Shape, Drawable)]`, gives an error that
says to give `Drawable` an attribute of its own.

The conversions belong to the enum, not to a trait. They are written
once, however many attributes the enum has. A conversion option on any
one attribute applies to all of them, so together they say one thing:

- **`from`**: `from = false` on any attribute leaves the `From` impls
  out. Two attributes may give `from` the same value. An attribute that
  gives it the other value contradicts the first, and you get an error.
- **`try_from`**: the forms add up, and the widest one on any attribute
  applies. So `try_from = false` next to another form cancels nothing,
  and is not an error.
- **`into`**: the targets of all the attributes are collected. A target
  listed twice, on two attributes or on one, would be the same `From`
  written twice, and you get an error.

## Generic traits

A generic trait is forwarded at one instantiation, which you write on the
enum:

```rust
#[whichever::dispatch(Encoder<Json>)]
pub enum AnyEncoder {
    Compact(Compact),
    Pretty(Pretty),
}
```

- **The enum's own parameters** work too:
  `#[whichever::dispatch(GridTrait<T>)]` on `enum Grid<T>`. The enum's
  parameters, bounds and `where` clause carry into the impl.
- **A parameter with a default** may be left out:
  `#[whichever::dispatch(Enc)]` for `trait Enc<F = Json>`, as
  `impl Enc for A` leaves it out.
- **Substitution**: type, lifetime and const parameters are replaced by
  their arguments in every signature.

### Projections

A projection such as `F::Value` becomes `<Json as Format>::Value`, when
`F` has exactly one bound. It is written with the bound's generic
arguments, and without any constraint on an associated type. So
`F: Format<Text, Value = u64>` gives `<Json as Format<Text>>::Value`.

With several bounds, the attribute cannot tell which trait `Value` comes
from. Then the trait has to spell it out: `<F as Format>::Value`.

### Renamed generic parameters

A method's own generic parameter may have the same name as something the
impl gives a meaning to. Then it is renamed first, so the two stay apart.
That happens when it has the name of:

- one of the enum's parameters: `fn encode<T>` in `Encoder<T>` on
  `enum E<T>` becomes `encode<T2>`;
- an argument given to the trait: `fn encode<Json>` in `Encoder<Json>`
  becomes `encode<Json2>`.

The new name adds the first number that neither the impl nor the trait
uses. [What is generated](what-is-generated.md#renamed-generic-parameters)
has the full rule.

### Payloads that are type parameters

A payload that is a type parameter of the enum gives the impl a bound on
that parameter, which is the bound you would write by hand:

- `Raw(Raw)` on `enum Lazy<Raw, Parsed>` gives the bound `Raw: Trait`.
- So does `Box<Raw>` under `deref`.
- A struct's field works the same way: `struct Wrapper<T>(T)` gets
  `impl<T: Shape> Shape for Wrapper<T>`.

A payload that only mentions a parameter, such as `Wrapped(Boxed<T>)`,
gives no bound. The bound it needs is whatever `Boxed<T>`'s own impl asks
of `T`, which is not written in the enum and may be another trait
altogether. So the impl is rustc's E0277 on the payload until you write
the header yourself: list no trait on the enum, and add an empty
[partial impl block](partial-impl-blocks.md#the-impl-header) with the
bound you need:

```rust
#[whichever::dispatch]
impl<T: Shape> Shape for AnyShape<T> {}
```

`where Boxed<T>: Shape` works as the bound too. Why not write that bound
for you? On an enum whose payload names the enum itself,
`Node(Box<Tree<T>>)`, it would make the impl one that no type satisfies:
every use would fail, where the automatic bound alone compiles.
