# Decisions

Choices made among real alternatives, with the evidence that decided them
and the condition that would reopen them. One file per decision.

These are not rules. The rules in the [vision](../vision.md) must not rot;
a decision may be superseded, and says so in its status line. A decision
never overrides the vision; where a rule rests on a decision, the vision
names it.

Each record has the same shape: a status line (accepted or superseded, with
the date, the rule it serves, and what would reopen it), then Context,
Decision, Evidence, Not chosen. Keep them short; the argument belongs in
the vision, the proof belongs here. Where a record grew out of a gap note in
the planning notes, the note holds the long form and the record names it.

- [The trait travels in a macro, not a cache](the-trait-travels-in-a-macro.md)
- [The carrier macro's name and home](the-carrier-macros-name-and-home.md)
- [Receivers that would allocate are rejected](receivers-that-allocate-are-rejected.md)
- [A shared pointer is cloned where its holder says so](a-shared-pointer-is-cloned-where-its-holder-says-so.md),
  superseding the one above for `self: Rc<Self>` and `self: Arc<Self>`
- [`impl Trait` returns: an enum forwards futures, a struct forwards them all](impl-trait-returns-are-forwarded-through-a-struct.md),
  superseding [`impl Trait` returns are rejected, except futures](impl-trait-returns-are-rejected-except-futures.md)
- [Variants that reach one type are not told apart](variants-that-reach-one-type-are-not-told-apart.md),
  completing the one above
- [Associated consts are checked unless a type can change them](associated-consts-are-checked-unless-a-type-can-change-them.md),
  superseding [Associated consts are checked for four types](associated-consts-are-checked-for-four-types.md)
- [A rejected enum is still emitted](a-rejected-enum-is-still-emitted.md)
- [Foreign traits are restated, and the common ones ship](foreign-traits-are-restated.md)
- [`From` is opt-out and `TryFrom` is opt-in](from-is-opt-out-and-try-from-is-opt-in.md)
- [`From` reaches one level](from-reaches-one-level.md), completing the one
  above
- [A variant without a payload is left to the fallback](a-variant-without-a-payload-is-left-to-the-fallback.md)
- [A struct's field may name its traits](a-structs-field-may-name-its-traits.md),
  superseding [A struct forwards through a marked field](a-struct-forwards-through-a-marked-field.md)
- [A field's trait may be a partial block's](a-fields-trait-may-be-a-partial-blocks.md),
  completing the one above
- [A typo in a field's trait is a sentence](a-typo-in-a-fields-trait-is-a-sentence.md),
  completing the one above
- [A struct takes what its field's type has](a-struct-takes-what-its-fields-type-has.md)
- [Benchmarks are runtime only](benchmarks-are-runtime-only.md)
- [The dispatch collection outlasts the predictor](the-dispatch-collection-outlasts-the-predictor.md)
- [A trait item's `cfg` is decided in the trait's crate](a-trait-items-cfg-is-decided-in-the-traits-crate.md)
- [A trait's items may carry seven `cfg` predicates](a-traits-items-may-carry-seven-cfg-predicates.md),
  superseding the one above for the number of predicates
- [A required method's `#[inline]` is its forwarders'](a-required-methods-inline-is-its-forwarders.md)
- [The automatic bound is a bare parameter's](the-automatic-bound-is-a-bare-parameters.md)
- [An arm reaches its target through a route](an-arm-reaches-its-target-through-a-route.md)
- [A mutable borrow takes a route of its own](a-mutable-borrow-takes-a-route-of-its-own.md),
  completing the one above
- [A partial block's method names its variants](a-partial-blocks-method-names-its-variants.md)
- [The subject can be restated](the-subject-can-be-restated.md)
- [A restated struct lists the fields it forwards to](a-restated-struct-lists-the-fields-it-forwards-to.md),
  completing the one above
- [A boxed future is rewrapped by boxing](a-boxed-future-is-rewrapped-by-boxing.md)
- [An enum that may be empty is matched by place](an-enum-that-may-be-empty-is-matched-by-place.md)
- [A mark under `cfg_attr` is a sentence](a-mark-under-cfg-attr-is-a-sentence.md)
- [The macro crate parses with `syn` 3](the-macro-crate-parses-with-syn-3.md)
- [A place is handed over as the return type asks](a-place-is-handed-over-as-the-return-type-asks.md)
- [Combinations are checked by a generated matrix](combinations-are-checked-by-a-generated-matrix.md)
- [A named field is not rebuilt under a wrapper](a-named-field-is-not-rebuilt-under-a-wrapper.md)
- [A variant's one named field is rebuilt by its braces](a-variants-one-named-field-is-rebuilt-by-its-braces.md)
- [An option names an item of every build](an-option-names-an-item-of-every-build.md)
- [A mark for no method is a sentence](a-mark-for-no-method-is-a-sentence.md),
  the same answer for a mark in a partial impl block
- [A mark beside the written method is a sentence](a-mark-beside-the-written-method-is-a-sentence.md),
  completing the one above
- [The carrier names the methods a build leaves out](the-carrier-names-the-methods-a-build-leaves-out.md),
  superseding the answer of "A mark for no method is a sentence" for a
  method the trait compiles out
- [A block may account for every method](a-block-may-account-for-every-method.md)
- [A borrow a shared pointer cannot lend is a sentence](a-borrow-a-shared-pointer-cannot-lend-is-a-sentence.md)
- [Under `*`, a method's body holds the enum's own arms](under-star-a-methods-body-holds-the-enums-own-arms.md)
- [A call hands on the parameters it names](a-call-hands-on-the-parameters-it-names.md),
  completing the one above
- [Three pages ship in the crate docs](three-pages-ship-in-the-crate-docs.md)
