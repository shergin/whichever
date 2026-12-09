//! The catalogue of the macro's sentences the model predicts, and where
//! each is expected.

/// A sentence of the macro the model predicts, one per limit of
/// `docs/limits.md` it reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Limit {
    /// A receiver that is not forwarded, `self: Pin<Box<Self>>`.
    Receiver,
    /// `self: Rc<Self>` or `self: Arc<Self>` over a target that holds that
    /// pointer behind `deref` without `clone`.
    SharedSelfUnmarked,
    /// `self: Rc<Self>` or `self: Arc<Self>` over a target reached through
    /// a pointer of another kind.
    SharedSelfOnOtherPointer,
    /// `self: Rc<Self>` or `self: Arc<Self>` over a target reached by a
    /// route that dereferences that pointer and goes on past it.
    SharedSelfPastPointer,
    /// `self: Rc<Self>` or `self: Arc<Self>` over a target held plain.
    SharedSelfPlain,
    /// `clone` without `deref`.
    CloneWithoutDeref,
    /// `clone` on a pointer whose type ends in neither `Rc` nor `Arc`.
    CloneOnOtherPointer,
    /// A unit variant, which holds no payload.
    UnitVariant,
    /// A variant of several unmarked fields.
    TwoFields,
    /// A `Self` argument with no mismatch on a enum of several variants.
    SelfArgumentWithoutMismatch,
    /// A return-position `impl Trait` other than a future.
    OpaqueReturn,
    /// `Self` where no rewrap is a path: in a `Vec`, in a tuple under an
    /// `Option`.
    SelfInReturn,
    /// A `Self` return on a `deref` variant.
    DerefSelfReturn,
    /// A `Self` return on a variant reached through a field or a method.
    RouteSelfReturn,
    /// A `Self` return on the marked field of a variant with other fields.
    SelfReturnOtherFields,
    /// `self: Box<Self>` on a variant that holds no `Box` under `deref`.
    BoxSelfPlain,
    /// `Self` inside an `Option` or a `Result` through a struct with one
    /// named field, which no path builds.
    NamedFieldUnderWrapper,
    /// `Self` inside an `Option` or a `Result` through a variant whose one
    /// field is named and marked, which no path builds.
    NamedVariantUnderWrapper,
    /// An option on a variant's marked field other than `deref` and `via =
    /// route`: a trait's name, or a conversion option.
    VariantFieldOption,
    /// A macro invocation in a partial impl block, which is not read.
    MacroInBlock,
    /// `self: Box<Self>` on a `deref` variant over a pointer that is no
    /// `Box`.
    BoxSelfOnSharedPointer,
    /// A value moved out of a `deref` variant holding anything but a
    /// `Box`.
    MovesThroughSharedPointer,
    /// A mutable borrow through a `deref` variant over an `Rc`, an `Arc`
    /// or a `&T`.
    MutableBorrowThroughSharedPointer,
    /// A `mismatch` on the enum for a method a `#[cfg]` compiled out.
    MismatchForAbsentMethod,

    /// A method that borrows its target mutably over a route ending in a
    /// method call, with no route named for a mutable borrow.
    MethodRouteOnMutSelf,
    /// An associated type taken from the first variant, where no variant's
    /// target has a type to take it from.
    UnsuppliedType,
    /// `#[dispatch(default)]` on a method the trait gives no default body.
    DefaultWithoutDefault,
    /// A body for the rest on a method whose mark names every variant.
    BodyNeverRuns,
    /// `#[dispatch(*)]` over a variant that holds no payload.
    StarOverUnforwardable,
    /// A conversion option on a struct.
    StructConversion,
    /// `into` beside a variant with other fields.
    IntoOtherFields,
    /// `into` beside a variant that holds no payload.
    IntoWithoutPayload,
    /// A conversion option on a restated enum, which gets no conversions.
    RestatedConversions,
    /// An associated type a variant gives otherwise than the first, with
    /// no override.
    TypeDisagreement,
    /// An associated const of a checked type a variant gives otherwise
    /// than the first, with no override.
    ConstDisagreement,
    /// `From` for a variant holding the enum's type parameter beside
    /// another variant's `From`.
    FromOverlapTypeParameter,
    /// `TryFrom` for a variant holding the enum's type parameter.
    TryFromTypeParameter,
    /// rustc's E0308 on the arms of a method returning an associated type
    /// the payloads give differently.
    ArmsDisagree,
    /// A method that requires `Self: Sized` forwarded to a variant that
    /// holds a trait object.
    SizedOnObject,
    /// A generic associated type the enum does not declare in a partial
    /// block.
    GenericAssociatedType,
    /// An arm of a method under `*` that names no variant.
    ArmNamingNoVariant,
    /// A body under `*` with code around its `match self`.
    BodyAroundItsMatch,
    /// Arms of its own beside a `Self` argument a trait method matches
    /// beside `self`.
    ArmsBesideSelfArgument,
    /// Arms of its own in a method matched by place, over an enum whose
    /// every variant is under `#[cfg]`.
    ArmsMatchedByPlace,
    /// A struct's field naming the trait its attribute names, spelled
    /// another way.
    FieldTraitSpelt,
    /// A struct's field naming the trait a partial block's header names,
    /// spelled another way.
    BlockTraitSpelt,
    /// A struct's field naming a trait a typo away from the one its
    /// attribute names and no field names.
    FieldTraitTypo,
    /// A struct's field naming a trait a typo away from the one a partial
    /// block's header names and no field names.
    BlockTraitTypo,
    /// A partial block's method naming a field of the struct other than
    /// the one its trait is forwarded to.
    FieldElsewhere,
    /// A struct's method naming two of its fields.
    TwoFieldsNamed,
    /// A method of a partial block without a body and without a mark.
    BodilessInBlock,
    /// `from` given the other value by a later option.
    FromContradicted,
    /// An `into` target given a second time.
    IntoRepeated,
    /// A `dispatch` mark under `cfg_attr`.
    MarkUnderCfgAttr,
    /// A struct of several fields that marks none.
    NoFieldMarked,
    /// A partial block's mark on a restated trait's method the
    /// restatement does not list.
    MarkForUnlistedMethod,
    /// A partial block's mark on a method the trait has in no build.
    MarkForNoMethod,
    /// A partial block's mark beside a method of its name the block writes
    /// in full without a `#[cfg]`.
    MarkBesideWritten,
    /// A partial block's `#[dispatch(default)]` under the very `#[cfg]` a
    /// method of its name the block writes in full is under.
    MarkBesideWrittenUnderCfg,
    /// The methods a partial block that gives `forward(..)` neither
    /// writes, marks nor lists.
    ForwardUnaccounted,
    /// An entry of `forward(..)` naming no method of the trait.
    ForwardEntryForNoMethod,
    /// An entry of `forward(..)` given a second time.
    ForwardEntryTwice,
    /// An entry of `forward(..)` for a method the block writes or marks
    /// as well.
    ForwardEntryHeld,
    /// `forward(..)` on the subject's own attribute.
    ForwardOnSubject,
    /// A required method a partial block that gives `forward(..)` holds
    /// under a `#[cfg]` only and does not list, in the builds the item
    /// leaves.
    ForwardConditionalWithoutDefault,
}

/// The way out of [`Limit::StarOverUnforwardable`] for a method that holds
/// no arms of its own under `*`: a trait method with a `Self` argument,
/// matched beside `self`, and a method matched by place over an enum whose
/// every variant is under `#[cfg]` (`docs/limits.md`), as the snapshot
/// `star_over_variants_without_a_payload_beside_a_self_argument` spells it.
pub const STAR_OVER_UNFORWARDABLE_BY_NAMED_LIST: &str =
    "name the variants with a payload and give the method a body for the rest";

/// The way out of [`Limit::BodyNeverRuns`] for a body under `*` on an enum,
/// which may instead hold the arms the enum handles itself, as the snapshot
/// `inherent_all_with_body` spells it; a named list that names every
/// variant, and a struct, keep the entry's.
pub const BODY_NEVER_RUNS_UNDER_STAR: &str = "make the body one `match self` holding the arms of the variants the enum handles itself, or end the signature with `;`";

/// The way out of the sentences that name a variant a method under `*`
/// cannot reach and offer its arm, as the snapshot
/// `own_arms_over_a_variant_the_method_refuses` spells it.
pub const ARM_IN_BODY_CASE: &str = "own_arms_over_a_variant_the_method_refuses";

/// The way out of [`Limit::MarkForUnlistedMethod`] for a mark that
/// forwards, as the snapshot
/// `block_mark_for_a_method_a_restatement_does_not_list` spells it after
/// the method's name; the entry's is that of `#[dispatch(default)]`.
pub const LIST_THE_METHOD: &str = "there to forward it";

/// The way out of [`Limit::ForwardEntryForNoMethod`] where a method's name
/// is a typo away, as the snapshot `block_forward_entry_misspelt` spells it
/// before the name; over a restatement it is [`LIST_THE_METHOD`], as the
/// snapshot `block_forward_entry_a_restatement_does_not_list` spells it.
pub const DID_YOU_MEAN: &str = "did you mean";

/// The `tests/ui` case that pins
/// [`Limit::ForwardConditionalWithoutDefault`].
pub const FORWARD_CONDITIONAL_CASE: &str = "block_forward_required_method_held_under_a_cfg_only";

/// The `tests/ui` case that pins [`Limit::SharedSelfPastPointer`].
pub const SHARED_SELF_PAST_POINTER_CASE: &str = "arc_self_through_a_route_past_the_pointer";

/// The `tests/ui` case that pins [`Limit::CloneOnOtherPointer`].
pub const CLONE_ON_OTHER_POINTER_CASE: &str = "clone_on_a_box";

/// A catalogue entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The key an outcome names the sentence by.
    pub key: &'static str,
    /// A fragment that tells the sentence from every other, without the
    /// names the sentence interpolates.
    pub needle: &'static str,
    /// The `tests/ui` case that pins the sentence.
    pub case: &'static str,
    /// The way out the sentence names, as its snapshot spells it, without
    /// the names it interpolates.
    pub way_out: &'static str,
    /// Whether the sentence ends in the method's own way out: implementing
    /// it by hand, giving it a body, or leaving the variant to the body it
    /// has ([`Tail`]).
    pub tail: bool,
    /// Whether the impl still stands when the sentence is reported, so a
    /// call of another method through the trait compiles; see
    /// `macros/ARCHITECTURE.md` section 3.8.
    pub keeps_impl: bool,
}

impl Limit {
    /// Every catalogued sentence, in the order a message is matched
    /// against them.
    pub const ALL: &'static [Limit] = &[
        Limit::Receiver,
        // Before `SharedSelfPlain`, whose needle its way out holds.
        Limit::CloneWithoutDeref,
        Limit::CloneOnOtherPointer,
        Limit::SharedSelfUnmarked,
        // Before `SharedSelfPlain`, whose needle its way out holds too.
        Limit::SharedSelfOnOtherPointer,
        // Before `SharedSelfPlain`, whose needle its way out holds too.
        Limit::SharedSelfPastPointer,
        // Before `BoxSelfPlain`, whose needle it holds.
        Limit::SharedSelfPlain,
        Limit::UnitVariant,
        Limit::TwoFields,
        Limit::SelfArgumentWithoutMismatch,
        Limit::OpaqueReturn,
        Limit::SelfInReturn,
        Limit::DerefSelfReturn,
        Limit::RouteSelfReturn,
        Limit::SelfReturnOtherFields,
        Limit::BoxSelfPlain,
        Limit::NamedFieldUnderWrapper,
        Limit::NamedVariantUnderWrapper,
        Limit::VariantFieldOption,
        Limit::MacroInBlock,
        Limit::BoxSelfOnSharedPointer,
        Limit::MovesThroughSharedPointer,
        Limit::MutableBorrowThroughSharedPointer,
        Limit::MismatchForAbsentMethod,
        Limit::MethodRouteOnMutSelf,
        Limit::UnsuppliedType,
        // Before `DefaultWithoutDefault`, whose needle it holds too.
        Limit::ForwardConditionalWithoutDefault,
        Limit::DefaultWithoutDefault,
        Limit::BodyNeverRuns,
        Limit::StarOverUnforwardable,
        Limit::StructConversion,
        Limit::IntoOtherFields,
        Limit::IntoWithoutPayload,
        Limit::RestatedConversions,
        Limit::TypeDisagreement,
        Limit::ConstDisagreement,
        Limit::FromOverlapTypeParameter,
        Limit::TryFromTypeParameter,
        Limit::ArmsDisagree,
        Limit::SizedOnObject,
        Limit::GenericAssociatedType,
        Limit::ArmNamingNoVariant,
        Limit::BodyAroundItsMatch,
        Limit::ArmsBesideSelfArgument,
        Limit::ArmsMatchedByPlace,
        Limit::FieldTraitSpelt,
        Limit::BlockTraitSpelt,
        Limit::FieldTraitTypo,
        Limit::BlockTraitTypo,
        Limit::FieldElsewhere,
        Limit::TwoFieldsNamed,
        Limit::BodilessInBlock,
        Limit::FromContradicted,
        Limit::IntoRepeated,
        Limit::MarkUnderCfgAttr,
        Limit::NoFieldMarked,
        // Before `MarkForUnlistedMethod`, whose needle the sentence of an
        // entry over a restatement holds too.
        Limit::ForwardUnaccounted,
        Limit::ForwardEntryForNoMethod,
        Limit::ForwardEntryTwice,
        Limit::ForwardEntryHeld,
        Limit::ForwardOnSubject,
        // Before `MarkForNoMethod`, whose needle a restatement's sentence
        // and the sentences of a mark beside the written method hold too.
        Limit::MarkForUnlistedMethod,
        Limit::MarkBesideWritten,
        Limit::MarkBesideWrittenUnderCfg,
        Limit::MarkForNoMethod,
    ];

    /// Returns the sentence's catalogue entry.
    pub fn entry(self) -> Entry {
        let entry = |key, needle, case| Entry {
            key,
            needle,
            case,
            way_out: "",
            tail: false,
            keeps_impl: true,
        };
        let entry = match self {
            Limit::Receiver => entry(
                "receiver",
                "a receiver that is not forwarded; the receivers are",
                "unsupported_receiver_on_a_required_method",
            ),
            Limit::SharedSelfUnmarked => entry(
                "shared-self-unmarked",
                "which is handed over only as a clone, one more reference count a call",
                "rc_self_receiver",
            ),
            Limit::SharedSelfOnOtherPointer => entry(
                "shared-self-on-other-pointer",
                "to hand a clone of over",
                "rc_self_over_an_arc_holder",
            ),
            Limit::SharedSelfPastPointer => entry(
                "shared-self-past-pointer",
                "the pointer that would be handed over",
                SHARED_SELF_PAST_POINTER_CASE,
            ),
            // A payload that already is the pointer, held without `deref`,
            // is told to add the mark, and has the same key: the model
            // holds no such payload, since the trait is not its.
            Limit::SharedSelfPlain => entry(
                "shared-self-plain",
                "`#[dispatch(deref, clone)]`",
                "arc_self_on_a_plain_field",
            ),
            // The field is read as if `deref` were there, so the impl is
            // written beside the sentence.
            Limit::CloneWithoutDeref => entry(
                "clone-without-deref",
                "`clone` goes with `deref`",
                "clone_without_deref_on_a_variants_field",
            ),
            // The field is read as if `clone` were not there, so the impl
            // is written beside the sentence.
            Limit::CloneOnOtherPointer => entry(
                "clone-on-other-pointer",
                "which is read by the name its type ends in",
                CLONE_ON_OTHER_POINTER_CASE,
            ),
            Limit::UnitVariant => entry(
                "unit-variant",
                "holds no payload, so no trait method can be forwarded to it",
                "unit_variant",
            ),
            Limit::TwoFields => entry(
                "two-fields",
                "fields, not one payload, so no trait method can be forwarded to it",
                "two_field_variant",
            ),
            Limit::SelfArgumentWithoutMismatch => entry(
                "self-argument-without-mismatch",
                "takes `Self` arguments; give the result for two different variants",
                "self_argument_without_mismatch",
            ),
            Limit::OpaqueReturn => entry(
                "opaque-return",
                "`, and a return-position `impl Trait` is not forwarded by a `match`: the arms of a `match` must return one type, and the attribute cannot tell that the variants' opaque types are one",
                "rpitit",
            ),
            Limit::SelfInReturn => entry(
                "self-in-return",
                "`, which mentions `Self` where `whichever` cannot wrap the payload's result back into",
                "self_in_a_tuple_under_option",
            ),
            Limit::DerefSelfReturn => entry(
                "deref-self-return",
                "which cannot be wrapped back into the dereferenced payload of",
                "deref_with_self_return",
            ),
            Limit::RouteSelfReturn => entry(
                "route-self-return",
                "which cannot be wrapped back through the route",
                "self_return_through_a_route",
            ),
            Limit::SelfReturnOtherFields => entry(
                "self-return-other-fields",
                "which cannot be built around the other fields of",
                "struct_self_return_other_fields",
            ),
            Limit::BoxSelfPlain => entry(
                "box-self-plain",
                "holds a plain",
                "box_self_plain_variant",
            ),
            Limit::NamedFieldUnderWrapper => entry(
                "named-field-under-wrapper",
                "has a named field, which no path builds",
                "named_field_under_a_wrapper",
            ),
            Limit::NamedVariantUnderWrapper => entry(
                "named-variant-under-wrapper",
                "holds its payload in a named field, which no path builds",
                "self_in_an_option_over_a_variants_named_field",
            ),
            // The subject is not read, so no impl is written beside the
            // sentence; the enum is emitted as it is.
            Limit::VariantFieldOption => Entry {
                keeps_impl: false,
                ..entry(
                    "variant-field-option",
                    "the options of a variant's field are",
                    "trait_named_on_a_variants_field",
                )
            },
            // The block is not read, so the impl it would hold is not
            // written.
            Limit::MacroInBlock => Entry {
                keeps_impl: false,
                ..entry(
                    "macro-in-block",
                    "a macro invocation in a partial impl block is not read",
                    "macro_in_a_partial_block",
                )
            },
            Limit::BoxSelfOnSharedPointer => entry(
                "box-self-on-shared-pointer",
                "which is no `Box` to hand over",
                "box_self_on_a_shared_pointer",
            ),
            Limit::MovesThroughSharedPointer => entry(
                "moves-through-shared-pointer",
                "which a value cannot be moved out of",
                "route_moves_through_a_shared_pointer",
            ),
            Limit::MutableBorrowThroughSharedPointer => entry(
                "mutable-borrow-through-shared-pointer",
                "which cannot be borrowed mutably; hold a `Box` or a `&mut`",
                "mutable_borrow_through_a_shared_pointer",
            ),
            Limit::MismatchForAbsentMethod => entry(
                "mismatch-for-absent-method",
                "so there is no mismatch to decide",
                "mismatch_for_a_method_under_a_cfg",
            ),
            Limit::MethodRouteOnMutSelf => entry(
                "method-route-on-mut-self",
                "ends in a method call, which may not lend mutably",
                "route_method_on_mut_self",
            ),
            Limit::DefaultWithoutDefault => entry(
                "default-without-default",
                "has no default body in",
                "block_default_without_a_default",
            ),
            Limit::BodyNeverRuns => entry(
                "body-never-runs",
                "so its body would never run",
                "inherent_list_of_every_variant_with_body",
            ),
            Limit::StarOverUnforwardable => entry(
                "star-over-unforwardable",
                "is forwarded to every variant, but",
                "inherent_all_with_unforwardable",
            ),
            Limit::StructConversion => entry(
                "struct-conversion",
                "are options of an enum; a struct gets no conversions",
                "struct_from_option",
            ),
            Limit::IntoOtherFields => entry(
                "into-other-fields",
                "has other fields beside its payload",
                "into_with_a_marked_variant",
            ),
            Limit::IntoWithoutPayload => entry(
                "into-without-payload",
                "`into` converts every variant's payload",
                "into_with_a_unit_variant",
            ),
            Limit::RestatedConversions => entry(
                "restated-conversions",
                "a restated enum gets no conversions",
                "restated_enum_conversions",
            ),
            Limit::TypeDisagreement => entry(
                "type-disagreement",
                "type mismatch resolving",
                "associated_type_disagreement",
            ),
            Limit::ConstDisagreement => entry(
                "const-disagreement",
                "differs from the first variant's; set it on the enum with",
                "associated_const_disagreement",
            ),
            Limit::FromOverlapTypeParameter => entry(
                "from-overlap-type-parameter",
                "would overlap the other variants' `From` impls",
                "from_overlap_type_parameter",
            ),
            Limit::TryFromTypeParameter => entry(
                "try-from-type-parameter",
                "would implement a foreign trait for a type parameter, which the orphan rules forbid",
                "try_from_type_parameter",
            ),
            // rustc's, not the macro's: each arm of a method returning the
            // type hands over the payload's own, and no expansion can make
            // `u32` and `u64` one type while the payloads give them; the
            // snapshot holds it beside the agreement check's E0271.
            Limit::ArmsDisagree => entry(
                "arms-disagree",
                "`match` arms have incompatible types",
                "associated_type_disagreement",
            ),
            // The item holds its sentence and the impl is written beside it
            // (`unsupplied_items_keep_the_impl`).
            Limit::UnsuppliedType => entry(
                "unsupplied-type",
                "so none can supply",
                "all_variants_conditional",
            ),
            Limit::SizedOnObject => entry(
                "sized-on-object",
                "holds a trait object, which is not; leave it to the trait's default with",
                "dyn_payload_under_sized_method",
            ),
            // `gat_undeclared_in_block` holds the same sentence for a block
            // that leaves the type out.
            Limit::GenericAssociatedType => entry(
                "generic-associated-type",
                "is a generic associated type, which only the",
                "generic_associated_type",
            ),
            Limit::ArmNamingNoVariant => entry(
                "arm-naming-no-variant",
                "names the variants it handles, as `Self::Name(..)`, and every other variant is forwarded; this one names none",
                "own_arm_naming_no_variant",
            ),
            Limit::BodyAroundItsMatch => entry(
                "body-around-its-match",
                "so its body is one `match self` holding the arms of the variants the enum handles itself and nothing else",
                "inherent_all_with_code_around_its_match",
            ),
            Limit::ArmsBesideSelfArgument => entry(
                "arms-beside-self-argument",
                "which are matched beside `self`, and an arm of its own is written for `self` alone",
                "own_arms_beside_a_self_argument",
            ),
            // The field's sentence; the attribute's impl is written for the
            // field that was meant, beside it.
            Limit::FieldTraitSpelt => entry(
                "field-trait-spelt",
                "on the struct spell one trait's name two ways",
                "struct_trait_spelt_two_ways",
            ),
            // The home hands the struct on with the field naming the trait
            // as the header spells it, so the impl is written for the field
            // that was meant and the sentence stands alone.
            Limit::BlockTraitSpelt => entry(
                "block-trait-spelt",
                "here spell one trait's name two ways",
                "block_trait_spelt_two_ways_by_path",
            ),
            // The home hands the struct on with the field naming the trait
            // as the home spells it, as for one name spelled two ways.
            Limit::FieldTraitTypo => entry(
                "field-trait-typo",
                "which it names, is on no field; did you mean",
                "struct_trait_misspelt_on_a_field",
            ),
            Limit::BlockTraitTypo => entry(
                "block-trait-typo",
                "which a partial impl block implements, is on no field; did you mean",
                "block_trait_misspelt_on_a_field",
            ),
            // The block is not read, so the impl it would hold is not
            // written.
            Limit::BodilessInBlock => Entry {
                keeps_impl: false,
                ..entry(
                    "bodiless-in-block",
                    "has no body; forward it",
                    "block_bodiless_without_attribute",
                )
            },
            Limit::FromContradicted => entry(
                "from-contradicted",
                "on another attribute of",
                "from_contradicts_another_attribute",
            ),
            Limit::IntoRepeated => entry(
                "into-repeated",
                "is given twice on",
                "into_target_twice_on_two_attributes",
            ),
            Limit::TwoFieldsNamed => entry(
                "two-fields-named",
                "and a struct forwards a method to one, since every value holds them all",
                "struct_method_naming_two_fields",
            ),
            Limit::FieldElsewhere => entry(
                "field-elsewhere",
                "but this trait is forwarded to",
                "block_method_naming_another_field",
            ),
            // The item is read as if the mark were plain, and the impl is
            // written beside the sentence.
            Limit::MarkUnderCfgAttr => entry(
                "mark-under-cfg-attr",
                "a `dispatch` under `cfg_attr` is not read",
                "mark_under_cfg_attr_on_a_variant",
            ),
            // The struct's sentence; the impl is written around no field
            // beside it, every forwarded method holding it as its body
            // (`struct_without_marked_field_in_a_block` holds the same
            // sentence for a partial block).
            Limit::NoFieldMarked => entry(
                "no-field-marked",
                "has several fields; mark the one to forward",
                "struct_without_marked_field_on_the_attribute",
            ),
            Limit::ArmsMatchedByPlace => entry(
                "arms-matched-by-place",
                "with `ref` bindings, which arms written for `match self` are not",
                "own_arms_over_variants_all_under_cfg",
            ),
            // The impl is written without the mark, so the sentence stands
            // alone (a-mark-for-no-method-is-a-sentence.md).
            Limit::MarkForUnlistedMethod => entry(
                "mark-for-unlisted-method",
                "lists no method",
                "block_mark_for_a_method_a_restatement_does_not_list",
            ),
            Limit::MarkForNoMethod => entry(
                "mark-for-no-method",
                "so this mark applies to nothing",
                "block_mark_for_no_method",
            ),
            // The impl is written with the method the block writes, so the
            // sentence stands alone
            // (a-mark-beside-the-written-method-is-a-sentence.md).
            Limit::MarkBesideWritten => entry(
                "mark-beside-written-method",
                "is written in full in this block, so this mark applies to nothing",
                "block_mark_beside_the_written_method",
            ),
            Limit::MarkBesideWrittenUnderCfg => entry(
                "mark-beside-written-method-under-cfg",
                "is written in full in this block under the same `#[cfg]`",
                "block_mark_beside_the_written_method_under_cfg",
            ),
            // The impl is written either way, forwarding what the block
            // does not hold, so each sentence of the list stands alone
            // (a-block-may-account-for-every-method.md).
            Limit::ForwardUnaccounted => entry(
                "forward-unaccounted",
                "that this block does not write, mark or list",
                "block_forward_leaving_a_method_out",
            ),
            Limit::ForwardEntryForNoMethod => entry(
                "forward-entry-for-no-method",
                "so `forward(..)` has nothing to forward by that name",
                "block_forward_entry_for_no_method",
            ),
            Limit::ForwardEntryTwice => entry(
                "forward-entry-twice",
                "is listed twice in `forward(..)`",
                "block_forward_entry_listed_twice",
            ),
            Limit::ForwardEntryHeld => entry(
                "forward-entry-held",
                "so it is the block's in every build and `forward(..)` has none to forward it in",
                "block_forward_entry_written_as_well",
            ),
            // The method's body in the builds the item leaves, the impl
            // whole beside it.
            Limit::ForwardConditionalWithoutDefault => entry(
                "forward-conditional-without-default",
                "and this block holds it under a `#[cfg]` only, so the other builds have nothing for it",
                FORWARD_CONDITIONAL_CASE,
            ),
            // The option is taken off, and the impl is the one the
            // attribute writes.
            Limit::ForwardOnSubject => entry(
                "forward-on-subject",
                "lists the methods a partial impl block forwards as they are, and goes on the block's attribute",
                "forward_on_an_enums_own_attribute",
            ),
        };
        let (way_out, tail) = match self {
            // The method's own way out follows, by its path (`wording`).
            Limit::Receiver => ("the receivers are `self`, `&self`, `&mut self`, `self: Box<Self>`, `self: Pin<&Self>` and `self: Pin<&mut Self>`, and `self: Rc<Self>` or `self: Arc<Self>` over a pointer marked `clone`", false),
            // The holder is the variant by its name, or the field.
            Limit::SharedSelfUnmarked => ("say so with `#[dispatch(deref, clone)]` on", true),
            // The pointer and the noun, the variant's or the field's, are
            // among the names (`wording`).
            Limit::SharedSelfOnOtherPointer | Limit::SharedSelfPlain => {
                ("in a `#[dispatch(deref, clone)]`", true)
            }
            Limit::CloneWithoutDeref => ("write `#[dispatch(deref, clone)]`", false),
            Limit::CloneOnOtherPointer => {
                ("drop `clone`, or spell the pointer `Rc<..>` or `Arc<..>`", false)
            }
            Limit::SharedSelfPastPointer => {
                ("reach the target with `deref` alone, `#[dispatch(deref, clone)]`, or", true)
            }
            Limit::UnitVariant => ("or forward inherent methods instead, whose body handles it", false),
            Limit::TwoFields => ("mark the field to forward to with `#[dispatch]`, or forward inherent methods instead", false),
            Limit::SelfArgumentWithoutMismatch => ("give the result for two different variants with `#[dispatch(mismatch = <expr>)]` on the trait method or", false),
            Limit::OpaqueReturn => ("return a concrete type or a boxed trait object, or `impl Future<Output = T>`", false),
            Limit::SelfInReturn => ("return `Self`, `Option<Self>`, `Result<Self, E>` or a tuple of those, spelled with those names", true),
            Limit::DerefSelfReturn => ("drop `deref` on it", true),
            Limit::RouteSelfReturn => ("drop `via` on it", true),
            Limit::SelfReturnOtherFields => ("write the method in a `#[whichever::dispatch] impl` block", false),
            // The noun is the variant's or, on a struct, the field's.
            Limit::BoxSelfPlain => ("in a `#[dispatch(deref)]`", true),
            Limit::NamedFieldUnderWrapper => ("make it a tuple struct", false),
            Limit::NamedVariantUnderWrapper => ("write the variant as", false),
            Limit::VariantFieldOption => (
                "a trait takes its own route through the variant on the enum, `via(Variant = route)`",
                false,
            ),
            Limit::MacroInBlock => ("write the items out in the block", false),
            Limit::BoxSelfOnSharedPointer => ("which is no `Box` to hand over; hold a `Box`", true),
            Limit::MovesThroughSharedPointer => ("which a value cannot be moved out of; hold a `Box`", true),
            Limit::MutableBorrowThroughSharedPointer => ("hold a `Box` or a `&mut`", true),
            Limit::MismatchForAbsentMethod => ("takes its mismatch on the trait method, `#[dispatch(mismatch = ..)]`", false),
            Limit::MethodRouteOnMutSelf => ("give the route a mutable borrow takes, `via_mut = ..`", true),
            Limit::DefaultWithoutDefault => ("give it a body, or forward it", false),
            Limit::BodyNeverRuns => ("end the signature with `;` instead", false),
            // Where the method holds no arms of its own, its way out is
            // `STAR_OVER_UNFORWARDABLE_BY_NAMED_LIST` instead (`wording`).
            Limit::StarOverUnforwardable => ("write its arm in the method's body, `match self { Self::", false),
            Limit::StructConversion => ("a struct gets no conversions", false),
            Limit::IntoOtherFields => ("has other fields beside its payload", false),
            Limit::IntoWithoutPayload => ("holds no payload", false),
            Limit::RestatedConversions => (
                "would implement a foreign trait for another crate's type",
                false,
            ),
            Limit::TypeDisagreement => ("type mismatch resolving", false),
            Limit::ConstDisagreement => ("set it on the enum with", false),
            Limit::FromOverlapTypeParameter => (
                "add `from = false` on the enum, or `#[dispatch(from = false)]` on this variant",
                false,
            ),
            Limit::TryFromTypeParameter => ("add `#[dispatch(try_from = false)]` on this variant", false),
            Limit::ArmsDisagree => ("`match` arms have incompatible types", false),
            Limit::UnsuppliedType => ("fix it on the enum with", false),
            Limit::SizedOnObject => (
                "leave it to the trait's default with `#[dispatch(default)] fn",
                true,
            ),
            // The block's header, `unsafe impl` for an `unsafe trait`, is
            // among the names (`wording`).
            Limit::GenericAssociatedType => (" = ..;` in a `#[whichever::dispatch]", false),
            Limit::ArmNamingNoVariant => (
                "name the variants it handles, or name the forwarded ones in `#[dispatch(..)]` and make this the method's body",
                false,
            ),
            Limit::BodyAroundItsMatch => (
                "move this body's `match self` into an inherent method marked `#[dispatch(*, call = ",
                false,
            ),
            Limit::ArmsBesideSelfArgument | Limit::ArmsMatchedByPlace => (
                "name the variants in `#[dispatch(..)]` and give the method a body for the rest",
                false,
            ),
            Limit::FieldTraitSpelt => ("a field names a trait as the struct's attribute spells it", false),
            Limit::BlockTraitSpelt => ("a field names a trait as the block's header spells it", false),
            Limit::FieldTraitTypo => ("on the field and in the block's header", false),
            Limit::BlockTraitTypo => ("on the field and in that block's header", false),
            Limit::FieldElsewhere => ("`#[dispatch(Trait)]`, to forward it there", false),
            Limit::TwoFieldsNamed => ("name one, and write a method that needs both by hand", false),
            Limit::FromContradicted => ("so give `from` one value", false),
            Limit::IntoRepeated => ("so name a target once", false),
            // The way around is the variant's, the method's or the field's,
            // which `wording` names.
            Limit::MarkUnderCfgAttr => (
                "since an attribute macro is handed its item before a `cfg_attr` inside it is decided",
                false,
            ),
            Limit::BodilessInBlock => (
                "or leave it to the trait's default with `#[dispatch(default)]`",
                false,
            ),
            Limit::NoFieldMarked => ("or name the trait on it, `#[dispatch(Trait)]`", false),
            // Where a method's name is a typo away, the way out asks about
            // it instead, and a mark that forwards over a restatement asks
            // for the method in the list (`wording`).
            Limit::MarkForUnlistedMethod => (
                "a method it does not list is left to the trait's default without a mark",
                false,
            ),
            // A method the trait has in another build is named by its
            // carrier and passed over, so a name that reaches the sentence
            // is in no build of the trait
            // (the-carrier-names-the-methods-a-build-leaves-out.md).
            Limit::MarkForNoMethod => ("name a method of the trait, or drop the mark", false),
            Limit::MarkBesideWritten => (
                "drop the mark or the method, or put the method under a `#[cfg]` the mark is not under",
                false,
            ),
            Limit::MarkBesideWrittenUnderCfg => ("drop the mark or the method", false),
            // The singular asks to "list it", the plural to "list each";
            // the rest of the way out is the same.
            Limit::ForwardUnaccounted => (
                "to forward it as it is, write it in the block, or leave a provided method to the trait's default with `#[dispatch(default)]`",
                false,
            ),
            // Where a name is a typo away, the way out asks about it, and
            // over a restatement it asks for the method in the list
            // (`wording`).
            Limit::ForwardEntryForNoMethod => ("name a method of the trait, or drop the entry", false),
            Limit::ForwardEntryTwice => ("list it once", false),
            Limit::ForwardEntryHeld => ("drop it from the list", false),
            // The subject's word is among the names (`wording`).
            Limit::ForwardOnSubject => ("own attribute forwards every method of the trait", false),
            Limit::ForwardConditionalWithoutDefault => (
                "list it in `forward(..)` to forward it there, or write it for them too",
                false,
            ),
        };
        Entry {
            way_out,
            tail,
            ..entry
        }
    }

    /// Returns whether the sentence concerns the method under test, on
    /// the method or on one of the variants it is forwarded to, rather than
    /// the subject as a whole.
    pub fn is_of_method(self) -> bool {
        match self {
            Limit::UnitVariant
            | Limit::TwoFields
            | Limit::UnsuppliedType
            | Limit::StructConversion
            | Limit::IntoOtherFields
            | Limit::IntoWithoutPayload
            | Limit::RestatedConversions
            | Limit::TypeDisagreement
            | Limit::ConstDisagreement
            | Limit::FromOverlapTypeParameter
            | Limit::TryFromTypeParameter
            | Limit::ArmsDisagree
            | Limit::MismatchForAbsentMethod
            | Limit::GenericAssociatedType
            | Limit::VariantFieldOption
            | Limit::CloneWithoutDeref
            | Limit::CloneOnOtherPointer
            | Limit::MacroInBlock
            | Limit::FieldTraitSpelt
            | Limit::BlockTraitSpelt
            | Limit::FieldTraitTypo
            | Limit::BlockTraitTypo
            | Limit::BodilessInBlock
            | Limit::FromContradicted
            | Limit::IntoRepeated
            | Limit::MarkUnderCfgAttr
            | Limit::NoFieldMarked
            | Limit::MarkForUnlistedMethod
            | Limit::MarkForNoMethod
            | Limit::MarkBesideWritten
            | Limit::MarkBesideWrittenUnderCfg
            | Limit::ForwardUnaccounted
            | Limit::ForwardEntryForNoMethod
            | Limit::ForwardEntryTwice
            | Limit::ForwardEntryHeld
            | Limit::ForwardOnSubject => false,
            Limit::ArmNamingNoVariant
            | Limit::FieldElsewhere
            | Limit::TwoFieldsNamed
            | Limit::ArmsBesideSelfArgument
            | Limit::ArmsMatchedByPlace
            | Limit::MutableBorrowThroughSharedPointer
            | Limit::Receiver
            | Limit::SelfArgumentWithoutMismatch
            | Limit::OpaqueReturn
            | Limit::SelfInReturn
            | Limit::DerefSelfReturn
            | Limit::RouteSelfReturn
            | Limit::SelfReturnOtherFields
            | Limit::BoxSelfPlain
            | Limit::NamedFieldUnderWrapper
            | Limit::NamedVariantUnderWrapper
            | Limit::BoxSelfOnSharedPointer
            | Limit::SharedSelfUnmarked
            | Limit::SharedSelfOnOtherPointer
            | Limit::SharedSelfPastPointer
            | Limit::SharedSelfPlain
            | Limit::MovesThroughSharedPointer
            | Limit::MethodRouteOnMutSelf
            | Limit::DefaultWithoutDefault
            | Limit::BodyNeverRuns
            | Limit::BodyAroundItsMatch
            | Limit::StarOverUnforwardable
            | Limit::SizedOnObject
            | Limit::ForwardConditionalWithoutDefault => true,
        }
    }

    /// Returns whether the sentence replaces the body of the method under
    /// test, which then reports nothing else. A sentence about one variant
    /// is that variant's arm instead, and the other arms are written and
    /// type-checked beside it (macros/ARCHITECTURE.md 3.8).
    pub fn replaces_method(self) -> bool {
        match self {
            Limit::Receiver
            | Limit::SelfArgumentWithoutMismatch
            | Limit::OpaqueReturn
            | Limit::SelfInReturn
            | Limit::DefaultWithoutDefault
            | Limit::BodyNeverRuns
            | Limit::BodyAroundItsMatch
            | Limit::ArmNamingNoVariant
            | Limit::ArmsBesideSelfArgument
            | Limit::ArmsMatchedByPlace
            | Limit::FieldElsewhere
            | Limit::TwoFieldsNamed
            | Limit::ForwardConditionalWithoutDefault => true,
            // The variants a mark of `*` names are forwarded, each arm
            // carrying a sentence of its own, beside the one on the mark.
            Limit::StarOverUnforwardable
            | Limit::UnitVariant
            | Limit::TwoFields
            | Limit::UnsuppliedType
            | Limit::StructConversion
            | Limit::IntoOtherFields
            | Limit::IntoWithoutPayload
            | Limit::RestatedConversions
            | Limit::DerefSelfReturn
            | Limit::RouteSelfReturn
            | Limit::SelfReturnOtherFields
            | Limit::BoxSelfPlain
            | Limit::NamedFieldUnderWrapper
            | Limit::NamedVariantUnderWrapper
            | Limit::VariantFieldOption
            | Limit::CloneWithoutDeref
            | Limit::CloneOnOtherPointer
            | Limit::MacroInBlock
            | Limit::BoxSelfOnSharedPointer
            | Limit::SharedSelfUnmarked
            | Limit::SharedSelfOnOtherPointer
            | Limit::SharedSelfPastPointer
            | Limit::SharedSelfPlain
            | Limit::MovesThroughSharedPointer
            | Limit::MutableBorrowThroughSharedPointer
            | Limit::MismatchForAbsentMethod
            | Limit::MethodRouteOnMutSelf
            | Limit::TypeDisagreement
            | Limit::ConstDisagreement
            | Limit::FromOverlapTypeParameter
            | Limit::TryFromTypeParameter
            | Limit::ArmsDisagree
            | Limit::SizedOnObject
            | Limit::GenericAssociatedType
            | Limit::FieldTraitSpelt
            | Limit::BlockTraitSpelt
            | Limit::FieldTraitTypo
            | Limit::BlockTraitTypo
            | Limit::BodilessInBlock
            | Limit::FromContradicted
            | Limit::IntoRepeated
            | Limit::MarkUnderCfgAttr
            | Limit::NoFieldMarked
            | Limit::MarkForUnlistedMethod
            | Limit::MarkForNoMethod
            | Limit::MarkBesideWritten
            | Limit::MarkBesideWrittenUnderCfg
            | Limit::ForwardUnaccounted
            | Limit::ForwardEntryForNoMethod
            | Limit::ForwardEntryTwice
            | Limit::ForwardEntryHeld
            | Limit::ForwardOnSubject => false,
        }
    }

    /// Returns the sentence a message is, by its needle.
    pub fn of_message(message: &str) -> Option<Limit> {
        Limit::ALL
            .iter()
            .copied()
            .find(|limit| message.contains(limit.entry().needle))
    }

    /// Returns the sentence a catalogue key names.
    pub fn from_key(key: &str) -> Option<Limit> {
        Limit::ALL
            .iter()
            .copied()
            .find(|limit| limit.entry().key == key)
    }
}

/// How a sentence that ends in the method's own way out ends: what the
/// method can still be given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tail {
    /// A trait's method, forwarded through the enum's attribute or a
    /// block: "implement the method by hand".
    ByHand,
    /// An inherent method with no body: "give it a body".
    Body,
    /// A method that names its variants and has a body for the rest:
    /// "leave `A` to the body".
    LeaveToBody,
    /// A sentence on the whole of a method that names its variants and has
    /// a body for the rest: "drop its `#[dispatch(..)]`".
    DropMark,
    /// A method under `*` whose body holds arms of its own: "write the arm
    /// of `A` in the method's body".
    ArmInBody,
    /// A sentence on the whole of a method under `*` whose body holds arms
    /// of its own: "drop its `#[dispatch(*)]`".
    DropStar,
}

impl Tail {
    /// Every tail.
    pub const ALL: &'static [Tail] = &[
        Tail::ByHand,
        Tail::Body,
        Tail::LeaveToBody,
        Tail::DropMark,
        Tail::ArmInBody,
        Tail::DropStar,
    ];

    /// Returns the tail as a sentence spells it, `variant` being the
    /// variant it is about, in backticks.
    pub fn fragment(self, variant: &str) -> String {
        match self {
            Tail::ByHand => String::from("implement the method by hand"),
            Tail::Body => String::from("give it a body"),
            Tail::LeaveToBody => format!("leave {variant} to the body"),
            Tail::DropMark => {
                String::from("drop its `#[dispatch(..)]`, and the body handles every variant")
            }
            Tail::ArmInBody => format!("write the arm of {variant} in the method's body"),
            Tail::DropStar => {
                String::from("drop its `#[dispatch(*)]` and write every variant's arm in the body")
            }
        }
    }
}

/// Where a sentence is to be reported: the line of the primary span.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Anchor {
    /// The signature of the method under test in the trait.
    Method,
    /// The variant of a slot, by its index: `A` is 0, `B` is 1.
    Variant(usize),
    /// The subject's `#[whichever::dispatch(..)]` attribute.
    Attribute,
    /// The subject's name, `pub enum E`.
    Enum,
    /// The method under test in a block: its `#[dispatch(..)]` line, or its
    /// signature when it carries none.
    BlockMethod,
    /// The signature of the method under test in a block.
    BlockSignature,
    /// The second trait's `#[whichever::dispatch(..)]` on the subject.
    OtherAttribute,
    /// The `#[whichever::dispatch(..)]` on a partial impl block.
    BlockAttribute,
    /// The header of a partial impl block, `impl Probe for E {`, whose
    /// trait path a sentence about the block's trait is spanned on.
    BlockHeader,
    /// The macro invocation in a partial impl block.
    BlockInvocation,
    /// The `forward` keyword of a block's `forward(..)`.
    BlockForward,
    /// The last entry of a block's `forward(..)`.
    BlockEntry,
    /// The arm of the method's own body under `*` that names no variant.
    Arm,
    /// The declaration of the trait's generic associated type, in the
    /// trait or in its restatement.
    Associated,
    /// Anywhere in the cell: the span is not pinned yet.
    Anywhere,
}

impl Anchor {
    /// Returns the anchor's name, as the rendered cell records it.
    pub fn name(self) -> String {
        match self {
            Anchor::Method => String::from("method"),
            Anchor::Variant(slot) => format!("variant-{slot}"),
            Anchor::Attribute => String::from("attribute"),
            Anchor::Enum => String::from("enum"),
            Anchor::BlockMethod => String::from("block-method"),
            Anchor::BlockSignature => String::from("block-signature"),
            Anchor::OtherAttribute => String::from("other-attribute"),
            Anchor::BlockAttribute => String::from("block-attribute"),
            Anchor::BlockHeader => String::from("block-header"),
            Anchor::BlockInvocation => String::from("block-invocation"),
            Anchor::BlockForward => String::from("block-forward"),
            Anchor::BlockEntry => String::from("block-entry"),
            Anchor::Arm => String::from("arm"),
            Anchor::Associated => String::from("associated"),
            Anchor::Anywhere => String::from("anywhere"),
        }
    }
}

/// A sentence the model predicts, and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Expected {
    /// The sentence.
    pub limit: Limit,
    /// Where its primary span is.
    pub anchor: Anchor,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn every_sentence_is_pinned_by_its_case() {
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/ui");
        for limit in Limit::ALL {
            let entry = limit.entry();
            let path = ui.join(format!("{}.stderr", entry.case));
            let stderr = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert!(
                stderr.contains(entry.needle),
                "the needle of `{}` is not in {}",
                entry.key,
                path.display()
            );
            assert!(
                stderr.contains(entry.way_out),
                "the way out of `{}` is not in {}",
                entry.key,
                path.display()
            );
            if entry.tail {
                assert!(
                    Tail::ALL.iter().any(|tail| match tail {
                        Tail::LeaveToBody => stderr.contains(" to the body"),
                        Tail::ArmInBody => stderr.contains(" in the method's body"),
                        Tail::ByHand | Tail::Body | Tail::DropMark | Tail::DropStar => {
                            stderr.contains(tail.fragment("").as_str())
                        }
                    }),
                    "the tail of `{}` is not in {}",
                    entry.key,
                    path.display()
                );
            }
            // A snapshot may hold several sentences, as
            // `associated_type_disagreement` holds rustc's E0308 beside its
            // E0271, so the line that holds the needle is the one read.
            let line = stderr
                .lines()
                .find(|line| line.contains(entry.needle))
                .expect("the needle is on a line of its snapshot");
            assert_eq!(Limit::of_message(line), Some(*limit), "{}", entry.key);
            assert!(ui.join(format!("{}.rs", entry.case)).exists());
        }
    }

    #[test]
    fn the_named_list_way_out_is_pinned_by_its_case() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/ui/star_over_variants_without_a_payload_beside_a_self_argument.stderr");
        let stderr = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let line = stderr
            .lines()
            .find(|line| line.contains(STAR_OVER_UNFORWARDABLE_BY_NAMED_LIST))
            .expect("the way out is on a line of its snapshot");
        assert_eq!(Limit::of_message(line), Some(Limit::StarOverUnforwardable));
    }

    #[test]
    fn the_ways_out_under_star_are_pinned_by_their_cases() {
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/ui");
        let read = |case: &str| {
            let path = ui.join(format!("{case}.stderr"));
            std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        };
        let body = read("inherent_all_with_body");
        let line = body
            .lines()
            .find(|line| line.contains(BODY_NEVER_RUNS_UNDER_STAR))
            .expect("the way out is on a line of its snapshot");
        assert_eq!(Limit::of_message(line), Some(Limit::BodyNeverRuns));
        let refused = read(ARM_IN_BODY_CASE);
        assert!(refused.contains(&Tail::ArmInBody.fragment("`Counted`")));
        let lifted = read("own_arms_beside_a_self_return_the_lift_cannot_wrap");
        assert!(lifted.contains(&Tail::DropStar.fragment("")));
        let rebuilt = read("own_arms_over_a_variant_that_cannot_be_rebuilt");
        assert!(rebuilt.contains(&Tail::ArmInBody.fragment("`Tagged`")));
    }

    #[test]
    fn the_ways_out_of_a_mark_for_no_method_are_pinned_by_their_cases() {
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/ui");
        let read = |case: &str| {
            let path = ui.join(format!("{case}.stderr"));
            std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        };
        let restated = read("block_mark_for_a_method_a_restatement_does_not_list");
        let line = restated
            .lines()
            .find(|line| line.contains(LIST_THE_METHOD))
            .expect("the way out is on a line of its snapshot");
        assert_eq!(Limit::of_message(line), Some(Limit::MarkForUnlistedMethod));
        let misspelt = read("block_mark_misspelt");
        let line = misspelt
            .lines()
            .find(|line| line.contains("did you mean"))
            .expect("the way out is on a line of its snapshot");
        assert_eq!(Limit::of_message(line), Some(Limit::MarkForNoMethod));
    }

    #[test]
    fn the_ways_out_of_an_entry_for_no_method_are_pinned_by_their_cases() {
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/ui");
        let read = |case: &str| {
            let path = ui.join(format!("{case}.stderr"));
            std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        };
        for (case, way_out) in [
            ("block_forward_entry_misspelt", DID_YOU_MEAN),
            (
                "block_forward_entry_a_restatement_does_not_list",
                LIST_THE_METHOD,
            ),
        ] {
            let stderr = read(case);
            let line = stderr
                .lines()
                .find(|line| line.contains(way_out))
                .expect("the way out is on a line of its snapshot");
            assert_eq!(
                Limit::of_message(line),
                Some(Limit::ForwardEntryForNoMethod),
                "{case}"
            );
        }
        // The plural asks to list each method, and the struct's own
        // attribute is named as the struct's.
        let several = read("block_forward_leaving_three_methods_out");
        assert!(several.contains("list each"));
        assert!(several.contains(Limit::ForwardUnaccounted.entry().way_out));
        let held = read("block_forward_entry_marked_as_well");
        assert!(held.contains("is marked in this block without a `#[cfg]`"));
        let on_struct = read("struct_forward_on_its_own_attribute");
        assert!(on_struct.contains("the struct's own attribute forwards every method"));
    }

    #[test]
    fn keys_name_their_sentence() {
        for limit in Limit::ALL {
            assert_eq!(Limit::from_key(limit.entry().key), Some(*limit));
        }
        assert_eq!(Limit::ALL.len(), {
            let mut keys: Vec<_> = Limit::ALL.iter().map(|limit| limit.entry().key).collect();
            keys.sort();
            keys.dedup();
            keys.len()
        });
    }
}
