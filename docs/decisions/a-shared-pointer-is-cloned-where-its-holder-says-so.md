# A shared pointer is cloned where its holder says so

Status: accepted, 2026-12-07. Supersedes the answer of
[Receivers that would allocate are rejected](receivers-that-allocate-are-rejected.md)
for `self: Rc<Self>` and `self: Arc<Self>`, whose condition was met.
Serves rules 1 and 3 of the [vision](../vision.md), the output is the
hand's and a shape earns support when real code has it. Reopen if a
surveyed project wants the opt-in for every variant of an enum at once, or
needs the callee to see the exact count.

## Context

A method that takes `self: Rc<Self>` or `self: Arc<Self>` can be forwarded
only by handing the payload a pointer of its own. A plain payload has none,
and making one allocates. A payload that is such a pointer, dereferenced to
the implementor, has one, and handing it on means cloning it: one
reference count a call, which the signature does not ask for. The earlier
record rejected both receivers and deferred the clone behind an option,
for a project that writes the forwarding by hand and accepts the count.

The survey behind [A block may account for every method](a-block-may-account-for-every-method.md)
has it twice. Two wrappers each forward four `self: Arc<Self>` methods by
hand, as `Arc::clone(&self.inner)` and a call. With `forward(..)` the rest
of a wrapper's block is a list, and those four stayed written out. Listed
by mistake, or met across crates, they got a sentence that named neither
the method nor a way out (issue #62).

## Decision

`clone`, beside `deref`, on the variant or field that holds the pointer:
`#[dispatch(deref, clone)] inner: Arc<Service>`.

- With it, a method that takes the enum or struct in the same kind of
  pointer is forwarded. The value is matched through its pointer, and the
  arm hands the payload's own pointer over, cloned:
  `<Service as Trait>::spawn(Clone::clone(inner))`. Nothing else changes
  for that variant or field.
- Without it, or where the holder is not that pointer dereferenced, the
  method is one sentence on the payload. It names the method, the mark to
  add where the pointer is already there, and the way out.
- `clone` without `deref` is a sentence: the pointer it speaks of is the
  one `deref` goes through. Beside no route at all it is read as if
  `deref` were there, which is what the sentence says to write.
- The pointer's kind is read from the name its type ends in, `Rc` or
  `Arc`, as a `Box` is, and the receiver's and the holder's have to match.
  `clone` on a holder that ends in neither is a sentence on `clone`, a
  type alias of `Arc` included, which a macro cannot see through, and is
  read as if it were not there.
- Neither sentence about `clone` rejects the enum or struct: its impls and
  blocks are written as they would be, so the sentence stands alone.
- The value's own pointer lives until the forwarded call is over, so the
  callee counts one owner more than without the wrapper. For a method that
  returns a boxed future, which is what `#[async_trait]` makes of an
  `async fn`, the `match` therefore sits in a future of its own that the
  pointer moves into, as the hand's `async fn` does; handed the payload's
  future as it is, the value would be dropped when the method returned,
  before the first poll.

Every other receiver with a type stays unforwarded. Its sentence now names
the method, the receiver and the way out, since the receiver's own tokens
may be another crate's.

## Evidence

- The probes of 2026-12-07: a struct, an enum and an `Rc` forward with the
  mark, and the callee counts two owners, its own and the holder's; each
  holder without the mark, or of another kind, gets its sentence on the
  payload, across crates as well.
- The surveyed wrapper over its real signatures, with the four methods
  named in its `forward(..)` lists: each hand-written body is a clone of
  the field and a call, three of them `async`. The first version handed a
  boxed future back as the payload returned it, and a caller that gave up
  its last pointer saw the wrapper dropped before any of the forwarded
  work, where the hand keeps it; the probe's count of owners, hand
  against generated, is what showed it.
- `tests/ui`, one case per sentence; `tests/behaviour` and
  `tests/expand`, the forms that forward; the conformance matrix.

## Not chosen

- Cloning unasked. It is a reference count a call with no sign of it
  where the pointer is held, which rule 1 rules out.
- The option on the enum's attribute, as the earlier record guessed, or
  on the trait's. The cost is one pointer's: an enum may hold an `Arc` in
  one variant and a plain payload in the next. A switch for a whole enum
  can be added over this one.
- The option on each method's mark. Four signatures to repeat, and a
  `forward(..)` list could not name the methods.
- Releasing the subject's own pointer before the call, so that the callee
  sees the exact count, which the earlier record noted compiles. The
  surveyed hands clone and call. Released first, a wrapper that was the
  last owner would be dropped, its `Drop` run, before the call it
  forwards.
- A new pointer around a plain payload. It allocates on every call, and
  stays a sentence.
