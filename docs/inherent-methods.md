# Inherent methods

An enum often needs methods of its own, outside any trait, that only some
variants can provide. Only a circle has a radius; a square does not. By
hand, each such method is a `match` that passes the call on to the
variants that have the method and returns something else for the rest.

Put `#[dispatch]` on the enum's inherent `impl` block, an
[inherent block](glossary.md#inherent-block), and mark the methods to
forward:

```rust
#[whichever::dispatch]
pub enum AnyShape {
    Circle(Circle),
    Square(Square),
}

#[whichever::dispatch]
impl AnyShape {
    /// Only circles have a radius.
    #[dispatch(Circle, with = Some)]
    pub fn radius(&self) -> Option<f64> {
        None
    }

    #[dispatch(*)]
    pub fn describe(&self) -> String;

    #[dispatch(*, call = describe)]
    pub fn label(&self) -> String;
}
```

Here is what to notice:

- A marked method is [forwarded](glossary.md#forwarding) to the method of
  the same name on the listed variants' [payloads](glossary.md#payload).
  `radius` calls `Circle::radius`.
- The body is the [fallback](glossary.md#fallback): what every other
  variant returns. A `Square` returns `None`.
- `*` means every variant, so `describe` needs no body.
- Methods without `#[dispatch(..)]` are left alone.

`radius` becomes the `match` you would write by hand:

```rust
pub fn radius(&self) -> Option<f64> {
    match self {
        Self::Circle(inner) => Some(inner.radius()),
        _ => None,
    }
}
```

The options change what each forwarding arm becomes:

| Option | The arm becomes |
| --- | --- |
| (none) | `inner.method(args)` |
| `with = path` | `path(inner.method(args))` |
| `call = name` | `inner.name(args)` |
| `call = name(a, b)` | `inner.name(a, b)` |
| `field = name` | the field `inner.name`, borrowed or read |
| `value` | the target itself, borrowed or read |
| `via = route` | the call or place, on the target the route reaches, whatever the method borrows |

On this page:

- [Choose the variants](#choose-the-variants)
- [Forward to every variant but a few](#forward-to-every-variant-but-a-few)
- [How the call is written](#how-the-call-is-written)
- [Options](#options), among them
  [parameters the payloads do not take](#call--namea-b-hand-on-the-parameters-you-name)
- [Methods that return `Self`](#methods-that-return-self),
  [`async` methods](#async-methods),
  [`Self` arguments](#self-arguments)
- [Methods that take `self` by value on a `deref` variant](#methods-that-take-self-by-value-on-a-deref-variant)
- [Variants and methods under `#[cfg]`](#variants-and-methods-under-cfg)
- [Where the block goes](#where-the-block-goes)
- [On a struct](#on-a-struct)

## Choose the variants

The attribute lists the variants a method is forwarded to:

- **Some variants by name**, `#[dispatch(Circle)]` or
  `#[dispatch(Circle, Square)]`. The method needs a body, the fallback
  for the variants you did not list.
- **Every variant**, `#[dispatch(*)]`. The method has no body: end the
  signature with `;`. (A body under `*` means something else: see
  [Forward to every variant but a
  few](#forward-to-every-variant-but-a-few).)
- **Every variant, one by one**, `#[dispatch(Circle, Square)]` on an enum
  with only those two. This is the same as `*`, so the method has no body
  either. No variant is left for a body to serve.

## Forward to every variant but a few

Under `*`, a method may still have a body. The body is then one
`match self` that holds the arms the enum handles itself, and every
variant those arms do not name is forwarded. Use it to forward to
every variant except a few, such as a unit variant beside the payloads:

```rust
#[whichever::dispatch]
pub enum AnyShape {
    Circle(Circle),
    Square(Square),
    Empty,
}

#[whichever::dispatch]
impl AnyShape {
    #[dispatch(*)]
    pub fn describe(&self) -> String {
        match self {
            Self::Empty => String::from("nothing"),
        }
    }
}
```

`Circle` and `Square` are forwarded; `Empty` returns `"nothing"`.

The generated `match` holds the forwarding arms first, in the enum's
order, then your arms as you wrote them. It has no wildcard arm, and that
is what keeps it safe:

- A variant you add to the enum later is forwarded, with no second edit.
- A variant without a payload and without an arm of yours gives an error
  on the method, because there is nothing to forward to.

Your arms follow the same rules as in a
[partial impl block](partial-impl-blocks.md#forward-to-every-variant-but-a-few).
Among them:

- They name their variants by path, as `Self::Empty`.
- They are written in the method's declared return type. No `with`
  wraps them.
- They may read the fields their pattern binds, and the method's
  parameters. That includes a parameter the payloads' method does not
  take, which the mark leaves out of the call: see [`call = name(a, b)`:
  hand on the parameters you
  name](#call--namea-b-hand-on-the-parameters-you-name).

One difference from a partial impl block: a `Self` argument is no
obstacle here, because an inherent method hands it on as it is (see
[`Self` arguments](#self-arguments)).

The body is the `match self` and nothing else. To run code before the
`match`, see [Code around the `match`](#code-around-the-match).

### Code around the `match`

The method you would write by hand often has a line or two before its
`match`, such as a check. Under `*` that body gives an error, because
the attribute writes the whole body: one `match` with the forwarding
arms and yours, with no place for other code. Split the method in two
instead:

- a plain method, without a mark, that runs the code and then calls the
  second one;
- a private method marked `#[dispatch(*, call = name)]`, where `name` is
  the payloads' method, whose body is the `match self` with your arms.

```rust
#[whichever::dispatch]
impl AnyShape {
    pub fn describe(&self, verbose: bool) -> String {
        if !verbose {
            return String::from("a shape");
        }
        self.describe_variant()
    }

    #[dispatch(*, call = describe)]
    fn describe_variant(&self) -> String {
        match self {
            Self::Empty => String::from("nothing"),
        }
    }
}
```

`describe` is written as it stands, and its check runs for every
variant. `describe_variant` calls `Circle::describe` and
`Square::describe`, and returns `"nothing"` for `Empty`. It is private,
so only the block's own methods call it.

The error on the body names this way around, with the payloads' method
in it:

```text
error: `describe` is forwarded to every variant, so its body is one `match self` holding the arms of the variants the enum handles itself and nothing else; move this body's `match self` into an inherent method marked `#[dispatch(*, call = describe)]`, and call that method from `describe`, written without a mark
```

When the mark writes its call in full, the error spells the mark with
its list, as in `#[dispatch(*, call = describe(verbose))]`. A body with
no `match self` at all gets the other error, "its body would never
run".

The same split serves a value that no parameter holds, such as one
computed from two parameters. The plain method computes it and passes it
to the marked one as a parameter, and the marked one hands it on with
[`call = name(a, b)`](#call--namea-b-hand-on-the-parameters-you-name).
That costs one more call and no second `match`.

A trait method works the same way: write it in full in a
[partial impl block](partial-impl-blocks.md#call-the-payloads-from-a-method-you-wrote),
and have it call the inherent method that holds the `match`.

## How the call is written

Each arm calls the payload's method with method-call syntax,
`inner.describe()`. So autoref, autoderef, and the rule that an inherent
method wins over a trait method of the same name all work as in
hand-written code.

On a [`deref` variant](routes.md), the call goes to what the payload
points at: `(**inner).describe()`. A method that the pointer itself has
under the same name never takes over. `Box` has an `as_ref`, for
example, but a forwarded `as_ref` calls the one on the boxed value.

An inherent method marked `#[dispatch(*)]` may take `self: Arc<Self>`
or `self: Rc<Self>`. It is forwarded through a variant marked
`#[dispatch(deref, clone)]` that holds the same pointer, and the payload
is handed a clone of it. See
[Hand the pointer on: `clone`](routes.md#hand-the-pointer-on-clone).

## Options

Options follow the variants in the attribute, as in
`#[dispatch(Circle, with = Some)]`.

### `with = path`: wrap the result

`with = path` passes each forwarded result through `path` on its way out:

```rust
/// Only circles have a radius.
#[dispatch(Circle, with = Some)]
pub fn radius(&self) -> Option<f64> {
    None
}
```

The `Circle` arm becomes `Some(inner.radius())`; every other variant
gets the body, `None`.

- `path` may be a generic function. It is called separately in each arm,
  so payloads that return different types can meet in one declared
  return type.
- `with = Into::into` rebuilds the enum through its `From` impls. Use it
  to return the enum at another lifetime, as in
  `fn into_static(self) -> PlayableId<'static>`.

### `call = name`: forward to a method with another name

```rust
#[dispatch(*, call = describe)]
pub fn label(&self) -> String;
```

Each arm calls the payload's `describe`, so the enum's `label` returns
what the payload's `describe` returns. Each arm hands on every parameter
of the method, in the method's order, as a mark without `call` does. To
hand on only some of them, write the call in full, as in the next
section.

### `call = name(a, b)`: hand on the parameters you name

Sometimes the enum's method takes a parameter that the payloads' method
does not. This happens when the enum answers some variants itself and
needs a value for them that the payloads have no use for. Write the call
in full: the payloads' method, and in parentheses the parameters to hand
on to it.

```rust
impl Circle {
    pub fn radius(&self) -> f64 { /* ... */ }
}

#[whichever::dispatch]
impl AnyShape {
    #[dispatch(Circle, call = radius())]
    pub fn radius_or(&self, default: f64) -> f64 {
        default
    }
}
```

The `Circle` arm is `inner.radius()`, handed nothing. Every other
variant returns `default`. Without the list, the arm would hand `default`
on to `Circle::radius`, which takes no such parameter, and rustc would
reject the call.

Under `*`, the arms you write yourself read such a parameter. Here the
payloads describe themselves, and `Empty` needs a text of its own:

```rust
impl Circle {
    pub fn describe(&self, verbose: bool) -> String { /* ... */ }
}
impl Square {
    pub fn describe(&self, verbose: bool) -> String { /* ... */ }
}

#[whichever::dispatch]
impl AnyShape {
    #[dispatch(*, call = describe(verbose))]
    pub fn describe(&self, verbose: bool, placeholder: &str) -> String {
        match self {
            Self::Empty => String::from(placeholder),
        }
    }
}
```

`describe` becomes one `match`, as you would write it by hand:

```rust
pub fn describe(&self, verbose: bool, placeholder: &str) -> String {
    match self {
        Self::Circle(inner) => inner.describe(verbose),
        Self::Square(inner) => inner.describe(verbose),
        Self::Empty => String::from(placeholder),
    }
}
```

`verbose` is handed on to every payload. `placeholder` is the method's
own, and only the `Empty` arm reads it.

#### The fine print of a call written in full

- **One list serves every forwarding arm.** Each arm makes the same
  call, and that is what makes the arms forwarding. A method whose
  variants need different arguments is not forwarding: write it by hand.
- **The list is the call, as you would write it in an arm.** Name the
  parameters in any order, one of them more than once, as in
  `call = blend(color, color)`, or none at all, `call = name()`.
- **rustc judges the call.** The attribute writes the call as you wrote
  it, so rustc reads it as it reads a hand-written arm. A wrong number of
  arguments is E0061, a wrong type E0308, and a value that is not `Copy`
  handed on twice E0382; a `Copy` value or a shared reference, as in
  `call = blend(color, color)`, may be named twice. Each is reported on the argument inside `call = name(..)`, where you
  named it.
- **A parameter the call leaves out is the method's own.** Your arms
  under `*` read it, or the body does, for the variants the method does
  not list. No arm hands it on, so it needs no name of its own and may
  be written as any pattern, such as `(scale, bias): (f32, f32)`.
- **A parameter that nothing reads gets rustc's `unused_variables`
  warning**, on the parameter, as in a hand-written method. The
  attribute does not judge this itself, because an arm under `#[cfg]`
  may read the parameter in some builds only.
- **An argument is the name of one of the method's parameters.** A name
  the method does not have is an error, with "did you mean" when a
  parameter's name is close. A name bound inside a parameter written as a
  pattern is an error too, because that parameter has no name of its own
  to hand on. Take the value as one named parameter instead.
- **The receiver is not listed.** Every arm makes the call on the
  payload, so `self` in the list is an error.
- **An argument is a name, not an expression.** `call = describe(!quiet)`
  is an error: the attribute is not a place to write code, and the list
  is one call for every arm. Compute the value in a method without a
  mark, and pass it to the marked one as a parameter:

  ```rust
  pub fn describe_quietly(&self, quiet: bool) -> String {
      self.describe(!quiet, "")
  }
  ```

  That costs one more call and no second `match`.
- **`call = name` without parentheses keeps its meaning**: the method
  under another name, handed every parameter in the method's order. A
  mark without `call` is the same, with the method's own name.
- **A `Self` parameter** the call names is handed on as it is (see
  [`Self` arguments](#self-arguments)). One the call leaves out is the
  method's own, like any other.
- **A generic method's call spells out its generic arguments** where no
  argument fixes them, as without the list. That is decided from the
  method's whole signature, the parameters the call leaves out included.
- **A variant that cannot be forwarded gets its error alone.** In the
  arm that stands in for it, the method still reads every parameter,
  named by the call or not, so no warning about an unused parameter
  stands beside the error, in any build.
- **Nothing else about the mark changes.** Beside `field` or `value`,
  which make no call, `call` is an error in either form. In a partial
  impl block, `call` is an error too: a trait method has the trait's
  signature on both sides, so there is no parameter to leave out.

### `field = name`: read a field

`field` and `value` make the arm a place instead of a call. `field = name`
reads that field of the [target](glossary.md#target):

```rust
#[dispatch(*, field = line_no)]
pub fn line_no(&self) -> usize;
```

Every arm is `inner.line_no`. The field is borrowed when the method
returns a reference, and read by value otherwise.

### `value`: return the target itself

`value` makes the arm the target itself, for `with` to wrap or for the
return type to widen. Like a field, it is borrowed where the method
returns a reference and read where it returns a value:

```rust
#[dispatch(Controller, Spawn, value, with = Some)]
fn as_owned(&self) -> Option<&dyn Owned> {
    None
}

#[dispatch(*, value)]
fn handle(&self) -> Handle;
```

- `as_owned` is `Some(inner)` for `Controller` and `Spawn`, and `None`
  for the rest.
- `handle` is `*inner` in every arm. This works the same for a payload
  and for a [marked field](glossary.md#mark).
- `via = .name, value` is `field = name` spelled out.

### How `field` and `value` read the return type

- Under `with = Some` or `with = Ok`, the borrow is read inside the
  `Option` or the `Result`. So `-> Option<&T>` with `field = name` gives
  `Some(&inner.name)`.
- Any other `with` is handed the target as it stands. Under `&self`, that
  is the reference the pattern binds. For a place reached through `via`
  or `field`, it is the place by value.
- A method returning a raw pointer is also handed the target as it
  stands. So is a method returning an `impl Trait` on a dispatch
  struct.
- The return type is read as written, so a type alias for a reference
  reads as a value.

### `via = route`: reach the target another way

`via = route` reaches the target for this method alone. The
[route](routes.md) starts at the payload and wins over the variant's own
routes, if the variant has any. The method follows it whatever it
borrows, so a `&mut self` method can route through a getter that lends
mutably, `#[dispatch(*, via = .data_mut(), call = to_send)]`. A method
that gives no route of its own follows the variant's: its `via_mut` when
the method borrows mutably, and its `via` otherwise. For example:

```rust
#[dispatch(Held, via = .boxed*, call = describe)]
pub fn held_description(&self) -> String {
    String::new()
}
```

## Methods that return `Self`

A method returning `Self`, `Option<Self>` or `Result<Self, E>` wraps the
payload's result back into the variant, as a trait's forwarding impl
does.

With `with`, the payload returns the plain value and `with` lifts the
wrapped variant:

```rust
#[dispatch(Circle, with = Some)]
pub fn grown(&self) -> Option<Self> {
    None
}
```

This calls a `Circle::grown` that returns a `Circle`. The arm wraps it
in `Self::Circle`, and `with` wraps that in `Some`.

## `async` methods

An `async` method, or one that returns `impl Future`, is awaited in each
arm:

```rust
#[dispatch(*)]
pub async fn fetch(&self) -> u32;
```

## `Self` arguments

A `Self` argument is the enum itself. It is handed to the payload's
method as it is, so the payload's method takes the enum:

```rust
impl Circle {
    pub fn same_size(&self, other: &AnyShape) -> bool { /* ... */ }
}

#[whichever::dispatch]
impl AnyShape {
    #[dispatch(*)]
    pub fn same_size(&self, other: &Self) -> bool;
}
```

A mark that writes its call in full hands on the `Self` parameters it
names, as they are. One it leaves out is the method's own; see
[`call = name(a, b)`](#call--namea-b-hand-on-the-parameters-you-name).

On a struct this is different; see [On a struct](#on-a-struct).

## Methods that take `self` by value on a `deref` variant

A value cannot be moved out of a `deref` variant that holds anything but
a `Box`. You cannot move a value out of an `Rc` or out from behind a
reference. So on such a variant, `field` or `value` under `self` or
`self: Box<Self>` gives an error.

The exception is a return type that borrows the place, because then
nothing moves. Over `Borrowed(&'a Name)`, this hands over the reference
the variant holds:

```rust
#[whichever::dispatch]
pub enum Lent<'a> {
    #[dispatch(deref)]
    Borrowed(&'a Name),
    #[dispatch(deref)]
    Other(&'a Name),
}

#[whichever::dispatch]
impl<'a> Lent<'a> {
    #[dispatch(*, value)]
    pub fn name(self) -> &'a Name;
}
```

A method forwarded as a call (no `field` or `value`) under `self` is the
arm you would write by hand, `(*inner).base()`. The payload's method
decides what moves:

```rust
#[whichever::dispatch]
pub enum Node<'a> {
    #[dispatch(deref)]
    Int(&'a Int),
    #[dispatch(deref)]
    Float(&'a Float),
}

#[whichever::dispatch]
impl<'a> Node<'a> {
    #[dispatch(*)]
    pub fn base(self) -> &'a Base;
}
```

If `Int::base` takes `&self`, the arm borrows the `Int`. If it takes
`self`, you get rustc's error, as you would in a hand-written arm.

## Variants and methods under `#[cfg]`

- A variant under `#[cfg]` may be listed. In a build where the variant is
  compiled out, the method uses its body.
- A method that cannot be forwarded gives its error under the method's
  own `#[cfg]`. A build that compiles the method out gives no error,
  since it would have no hand-written method there either.
- A mark under `cfg_attr` is an error: the attribute is handed the block
  before rustc decides the `cfg_attr`, so the mark would be read in no
  build. Write the method twice, under `#[cfg(..)]` with the mark and
  under `#[cfg(not(..))]` without it.

## Where the block goes

The `impl` block has to be in the enum's crate, which inherent impls are
anyway.

The enum needs `#[whichever::dispatch]` on it. A bare `#[dispatch]`, with
no trait, registers the enum for inherent blocks without forwarding any
trait.

## On a struct

An inherent block on a [dispatch struct](structs.md) forwards the same
way:

```rust
#[whichever::dispatch]
pub struct Pair {
    #[dispatch]
    left: Circle,
    right: Circle,
}

#[whichever::dispatch]
impl Pair {
    #[dispatch(*)]
    pub fn radius(&self) -> u32;

    #[dispatch(right, call = radius)]
    pub fn right_radius(&self) -> u32;
}
```

- `*` is the field marked with a bare `#[dispatch]`, or the only field.
- A field's name is that field, marked or not.
- A method lists one field. Every value of the struct holds all its
  fields, so the `match` has one arm and there is nothing to choose
  between. Listing two fields gives an error; write a method that needs
  both by hand.
- A `Self` argument is the other value's field, as in a struct's trait
  impl.
- A mark may write its call in full. A `Self` parameter the call names
  is the other value's field, as without the list, and one it leaves out
  is not looked at:

  ```rust
  #[dispatch(*, call = merged(other, weight))]
  pub fn merged(&self, other: &Self, _unrelated: &Self, weight: u8) -> u8;
  ```

  Here the call is `merged` on the marked field, handed the other
  value's field and `weight`, and `_unrelated` is left alone. (A method
  without a body has no arm that reads it, so without the `_` it gets
  rustc's `unused_variables` warning.) A method without a receiver takes the list too, as in
  `call = new(radius)`; a `Self` parameter it names there is an error,
  since a `Self` argument is unwrapped beside a receiver only.
- A return-position `impl Trait` is forwarded as it is.
