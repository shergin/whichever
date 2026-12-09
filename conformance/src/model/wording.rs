//! What a sentence has to say for a cell beside its needle: the way out
//! its catalogue entry names, the method's own way out where it ends in
//! one, and the names it interpolates, computed from the cell. The
//! wording is the snapshots' in `tests/ui`.

use super::argument::ArgumentKind;
use super::limits::{
    Anchor, Expected, Limit, Tail, BODY_NEVER_RUNS_UNDER_STAR, DID_YOU_MEAN, LIST_THE_METHOD,
    STAR_OVER_UNFORWARDABLE_BY_NAMED_LIST,
};
use super::path::{Form as PathForm, Site as PathSite};
use super::receiver::Lends;
use super::target::{Step, TargetDescriptor, MISSPELT_TRAIT_ON_FIELD, TRAIT_ON_FIELD};
use super::{Callee, Receiver, Slot, SlotVariant};
use crate::cell::Cell;
use crate::render::context::storage;

/// What a sentence has to hold: one of the texts, in full. A sentence
/// that each of several variants gets on one anchor names one of them, so
/// its name is any of theirs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment(pub Vec<String>);

impl Fragment {
    /// Returns a fragment of one text.
    pub fn one(text: String) -> Fragment {
        Fragment(vec![text])
    }

    /// Returns whether a message holds one of the texts.
    pub fn is_in(&self, message: &str) -> bool {
        self.0.iter().any(|text| message.contains(text.as_str()))
    }
}

/// Returns the fragments a sentence the model predicts has to hold.
pub fn fragments(cell: &Cell, expected: &Expected) -> Vec<Fragment> {
    let entry = expected.limit.entry();
    let slot = match expected.anchor {
        Anchor::Variant(index) => cell
            .declared_slots()
            .into_iter()
            .find(|slot| slot.index == index),
        Anchor::Method
        | Anchor::Attribute
        | Anchor::Enum
        | Anchor::BlockMethod
        | Anchor::BlockSignature
        | Anchor::BlockAttribute
        | Anchor::OtherAttribute
        | Anchor::BlockHeader
        | Anchor::BlockInvocation
        | Anchor::BlockForward
        | Anchor::BlockEntry
        | Anchor::Arm
        | Anchor::Associated
        | Anchor::Anywhere => None,
    };
    let variant = slot.map(|slot| named(cell, &slot));
    // The way out of a rebuild that would drop the other fields is the
    // whole of the sentence's advice: where the method names its variants
    // and has a body for the rest, it is that body
    // (`self_return_beside_the_other_fields_of_a_variant` holds the other
    // form), and the entry's own way out is not written.
    //
    // Open question: no snapshot holds the sentence on an inherent method;
    // there the entry's way out, a `#[whichever::dispatch] impl` block, is
    // where the method already is, so it is read as ending in the
    // inherent method's own way out, a body.
    //
    // Under `*` with arms of the method's own, it is the variant's arm
    // (`own_arms_over_a_variant_that_cannot_be_rebuilt`).
    let body_for_the_rest = matches!(
        cell.path_descriptor().form,
        PathForm::First | PathForm::Arms
    );
    let inherent = cell.path_descriptor().site == PathSite::Inherent;
    let rebuild_left_to_the_body =
        expected.limit == Limit::SelfReturnOtherFields && (body_for_the_rest || inherent);
    // A method that holds no arms of its own under `*` keeps the named
    // list as its way out, where another writes the variant's arm.
    let star_by_named_list =
        expected.limit == Limit::StarOverUnforwardable && !cell.takes_own_arms();
    // A body under `*` on an enum may hold the arms the enum answers
    // itself, which its sentence offers; a named list that names every
    // variant, and a struct, which has no variant to name, keep the entry's.
    let body_under_star = expected.limit == Limit::BodyNeverRuns
        && cell.path_descriptor().form == PathForm::Arms
        && !cell.s0.descriptor().is_struct();
    // A mark for no method asks about a name a typo away, and over a
    // restatement a mark that forwards asks for the method in the list
    // (a-mark-for-no-method-is-a-sentence.md).
    let marked = unclaimed_name(cell);
    let typo = expected.limit == Limit::MarkForNoMethod && marked == super::path::TYPO;
    let listed = expected.limit == Limit::MarkForUnlistedMethod
        && cell.path.descriptor().form != PathForm::Default;
    // An entry for no method asks the same, a typo of `m` whether or not
    // this build has `m`, since the methods of other builds are searched
    // too, and over a restatement it asks for the method in the list.
    let entry_name = forward_entry(cell);
    let entry_typo =
        expected.limit == Limit::ForwardEntryForNoMethod && entry_name == super::path::TYPO;
    let entry_listed =
        expected.limit == Limit::ForwardEntryForNoMethod && cell.decl.descriptor().restated;
    let mut fragments = Vec::new();
    if entry_typo {
        fragments.push(Fragment::one(format!("{DID_YOU_MEAN} `m`?")));
    } else if entry_listed {
        fragments.push(Fragment::one(format!(
            "list `{entry_name}` {LIST_THE_METHOD}"
        )));
    } else if typo {
        fragments.push(Fragment::one(String::from("did you mean `m`?")));
    } else if listed {
        fragments.push(Fragment::one(format!("list `{marked}` {LIST_THE_METHOD}")));
    } else if body_under_star {
        fragments.push(Fragment::one(String::from(BODY_NEVER_RUNS_UNDER_STAR)));
    } else if star_by_named_list {
        fragments.push(Fragment::one(String::from(
            STAR_OVER_UNFORWARDABLE_BY_NAMED_LIST,
        )));
    } else if !rebuild_left_to_the_body {
        fragments.push(Fragment::one(String::from(entry.way_out)));
    }
    if entry.tail || rebuild_left_to_the_body {
        if let Some(tail) = tail(cell, variant.as_deref()) {
            fragments.push(Fragment::one(tail));
        }
    }
    fragments.extend(names(cell, expected.limit, slot));
    fragments
}

/// Returns the start of a partial impl block's header as a sentence
/// spells it, up to the generics the subject's own header goes on with,
/// `impl<T> Probe for E<T>` for a generic enum. The impl of an `unsafe
/// trait` is an `unsafe impl`, the block that writes it included
/// (partial-impl-blocks.md, "The impl header"), so a block spelled without
/// the word is rustc's E0200.
fn block_header(cell: &Cell) -> &'static str {
    match cell.decl.descriptor().unsafety {
        true => "`#[whichever::dispatch] unsafe impl",
        false => "`#[whichever::dispatch] impl",
    }
}

/// Returns the name of the method a partial block marks beside `m`, or
/// `m` itself where the mark is on it.
fn unclaimed_name(cell: &Cell) -> &'static str {
    match cell.path.descriptor().unclaimed {
        Some(unclaimed) => unclaimed.name,
        None => "m",
    }
}

/// Returns the last entry of the cell's `forward(..)`, the one a sentence
/// about an entry is on, or `m` where the list names none.
fn forward_entry(cell: &Cell) -> &'static str {
    cell.path
        .descriptor()
        .forward
        .and_then(|list| list.entries.last().copied())
        .unwrap_or("m")
}

/// Returns how a sentence names the variant of a slot, in backticks: by
/// its name, or on a struct by the struct's, as the snapshot
/// `struct_self_return_other_fields` names it.
///
/// Open question: no snapshot holds a sentence about a struct's field
/// under any other limit; the struct's name is read as standing for it in
/// every sentence.
fn named(cell: &Cell, slot: &Slot) -> String {
    match cell.s0.descriptor().is_struct() {
        true => String::from("`E`"),
        false => format!("`{}`", slot.name()),
    }
}

/// Returns how the method's own way out ends the sentence: a body for an
/// inherent method that has none (`place_moves_through_a_shared_pointer_
/// under_a_boxed_receiver`), the body it has for a variant a method names,
/// the mark dropped for a sentence on the whole of a method that has a
/// body (`lift_over_a_wrapped_self`), on the inherent path and a partial
/// block's alike, and by hand for a trait's method, a block's bodiless
/// mark included. Under `*` with arms of its own it is the variant's arm,
/// or for a sentence on the whole method the mark dropped and every
/// variant's arm written (`own_arms_over_a_variant_the_method_refuses`,
/// `own_arms_beside_a_self_return_the_lift_cannot_wrap`).
fn tail(cell: &Cell, variant: Option<&str>) -> Option<String> {
    let path = cell.path_descriptor();
    let tail = match (path.form, path.site) {
        (PathForm::First, _) => Tail::LeaveToBody,
        (PathForm::Arms, _) => Tail::ArmInBody,
        (PathForm::Forwarded | PathForm::Default | PathForm::Written, PathSite::Inherent) => {
            Tail::Body
        }
        (
            PathForm::Forwarded | PathForm::Default | PathForm::Written,
            PathSite::Attribute | PathSite::Block,
        ) => Tail::ByHand,
    };
    match (tail, variant) {
        (Tail::LeaveToBody, None) => Some(Tail::DropMark.fragment("")),
        (Tail::LeaveToBody, Some(variant)) => Some(tail.fragment(variant)),
        (Tail::ArmInBody, None) => Some(Tail::DropStar.fragment("")),
        (Tail::ArmInBody, Some(variant)) => Some(tail.fragment(variant)),
        (Tail::ByHand | Tail::Body | Tail::DropMark | Tail::DropStar, _) => Some(tail.fragment("")),
    }
}

/// Returns what the method takes as a sentence spells it, for the
/// sentences that say why a borrow or a move cannot be made: the receiver
/// as the signature has it, or the `Self` argument where it is what
/// borrows or moves.
fn takes(cell: &Cell, limit: Limit) -> String {
    let receiver = cell.recv.descriptor();
    let argument = cell.reached_argument().kind;
    let place = matches!(cell.callee, Callee::Value | Callee::Field);
    match limit {
        Limit::BoxSelfOnSharedPointer => String::from("takes `self: Box<Self>`"),
        Limit::MovesThroughSharedPointer => match cell.recv {
            Receiver::Owned => String::from("takes `self` by value"),
            Receiver::Boxed if place => String::from("takes `self: Box<Self>`"),
            Receiver::Shared
            | Receiver::Exclusive
            | Receiver::Boxed
            | Receiver::PinShared
            | Receiver::PinExclusive
            | Receiver::Rc
            | Receiver::Arc
            | Receiver::PinBoxed => String::from("takes `other` by value"),
        },
        Limit::MutableBorrowThroughSharedPointer | Limit::MethodRouteOnMutSelf => {
            let inherent = cell.path_descriptor().site == PathSite::Inherent;
            if inherent && place && limit == Limit::MutableBorrowThroughSharedPointer {
                return String::from("returns a `&mut`");
            }
            match (receiver.lends, argument) {
                (Lends::Exclusive, _) => format!("takes `{}`", receiver.spelling),
                (Lends::Shared | Lends::Nothing, Some(ArgumentKind::Exclusive)) => {
                    String::from("takes `other: &mut Self`")
                }
                (Lends::Shared | Lends::Nothing, _) => format!("takes `{}`", receiver.spelling),
            }
        }
        Limit::Receiver
        | Limit::SharedSelfUnmarked
        | Limit::SharedSelfOnOtherPointer
        | Limit::SharedSelfPastPointer
        | Limit::SharedSelfPlain
        | Limit::CloneWithoutDeref
        | Limit::CloneOnOtherPointer
        | Limit::UnitVariant
        | Limit::TwoFields
        | Limit::SelfArgumentWithoutMismatch
        | Limit::OpaqueReturn
        | Limit::SelfInReturn
        | Limit::DerefSelfReturn
        | Limit::RouteSelfReturn
        | Limit::SelfReturnOtherFields
        | Limit::BoxSelfPlain
        | Limit::NamedFieldUnderWrapper
        | Limit::NamedVariantUnderWrapper
        | Limit::VariantFieldOption
        | Limit::MacroInBlock
        | Limit::UnsuppliedType
        | Limit::DefaultWithoutDefault
        | Limit::BodyNeverRuns
        | Limit::BodyAroundItsMatch
        | Limit::StarOverUnforwardable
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
        | Limit::SizedOnObject
        | Limit::GenericAssociatedType
        | Limit::ArmNamingNoVariant
        | Limit::ArmsBesideSelfArgument
        | Limit::ArmsMatchedByPlace
        | Limit::FieldTraitSpelt
        | Limit::BlockTraitSpelt
        | Limit::FieldTraitTypo
        | Limit::BlockTraitTypo
        | Limit::FieldElsewhere
        | Limit::TwoFieldsNamed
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
        | Limit::ForwardOnSubject
        | Limit::ForwardConditionalWithoutDefault => String::new(),
    }
}

/// Returns the article a sentence puts before a type as written: "an"
/// before a vowel, and before `Rc`, which is read out letter by letter, as
/// "an `Rc<..>`" and "an `Arc<..>`" are spelled.
fn article(spelled: &str) -> &'static str {
    let vowel = spelled
        .chars()
        .next()
        .is_some_and(|first| "AEIOUaeiou".contains(first));
    match vowel || spelled.starts_with("Rc") {
        true => "an",
        false => "a",
    }
}

/// Returns the route a target is reached by, as the variant's option
/// spells it, every step: `.payload`, `.lend()`, `*.payload`, the one
/// named for a mutable borrow where the method borrows `exclusive`ly;
/// `None` for `deref` alone, which a sentence names as `deref`.
///
/// Open question: no snapshot holds a sentence about a route of several
/// steps; it is read as naming the route as the option spells it.
fn route(target: &TargetDescriptor, exclusive: bool) -> Option<String> {
    if target.route.is_empty() || target.is_deref() {
        return None;
    }
    let steps: Vec<String> = target
        .route_for(exclusive)
        .iter()
        .map(|step| match step {
            Step::Deref => String::from("*"),
            Step::Field(name) => format!(".{name}"),
            Step::Method(name) | Step::Yield(name) => format!(".{name}()"),
        })
        .collect();
    Some(steps.concat())
}

/// Returns the names a sentence interpolates for the cell.
fn names(cell: &Cell, limit: Limit, slot: Option<Slot>) -> Vec<Fragment> {
    let method = cell.method_name();
    let target = slot.and_then(|slot| slot.target());
    // A block whose header instantiates the enum names the type it puts in
    // the parameter's place (`tests/ui/instantiated_variant_keeps_its_sentence`).
    let generics = cell.generic.descriptor();
    let instance = generics
        .parameter
        .filter(|_| generics.instantiated)
        .map(|parameter| parameter.instance);
    let stored = slot.zip(target).map(|(slot, (_, target))| {
        let slot = match (slot.parameter, instance) {
            (Some(_), Some(instance)) => Slot {
                parameter: Some(instance),
                ..slot
            },
            (Some(_), None) | (None, _) => slot,
        };
        storage(&slot, &target)
    });
    let variant = slot.map(|slot| named(cell, &slot));
    let mut names = Vec::new();
    // A name that is any of several, which a sentence about one of several
    // variants on one anchor holds.
    let mut any: Option<Fragment> = None;
    // The way out that names one of those variants, as `any` names it.
    let mut arm: Option<Fragment> = None;
    let mut push = |name: Option<String>| names.extend(name.map(Fragment::one));
    let pointer = cell.recv.shared_pointer().map(|pointer| pointer.name());
    let noun = match cell.s0.descriptor().is_struct() {
        true => "field",
        false => "variant",
    };
    match limit {
        Limit::StructConversion
        | Limit::TypeDisagreement
        | Limit::ArmsDisagree
        | Limit::CloneWithoutDeref => {}
        // "Its sentence now names the method, the receiver and the way out"
        // (a-shared-pointer-is-cloned-where-its-holder-says-so.md): a
        // provided method is offered the trait's default in a partial impl
        // block, as for a `Self` the payload's result cannot be wrapped back
        // into, a required one the block itself
        // (`unsupported_receiver_on_a_provided_method`,
        // `unsupported_receiver_on_a_required_method`), and a method with a
        // body of its own its mark dropped.
        Limit::Receiver => {
            let spelling = cell.recv.descriptor().spelling;
            push(Some(format!(
                "{method} takes `{spelling}`, a receiver that is not forwarded"
            )));
            // A marked method with a body of its own in a block is offered
            // the body's way out, the trait's default or not, and a
            // required method the block by its header.
            let provided = cell.qual.descriptor().provided && !cell.decl.descriptor().restated;
            let path = cell.path_descriptor();
            let has_body = matches!(path.form, PathForm::First | PathForm::Arms);
            if provided && !has_body && path.site != PathSite::Inherent {
                push(Some(format!(
                    "leave it to the trait's default with `#[dispatch(default)] fn {}(..);` in a {}",
                    method.trim_matches('`'),
                    block_header(cell)
                )));
                push(Some(String::from("block, or write it there")));
            } else if path.site != PathSite::Inherent && !has_body {
                push(Some(format!(
                    "write the method in a {}",
                    block_header(cell)
                )));
                push(Some(String::from("` block")));
            } else {
                push(tail(cell, None));
            }
        }
        // The method and its receiver, the variant or the struct and what it
        // stores as written, and where the mark goes, on the variant by its
        // name or on the field (`rc_self_receiver`,
        // `arc_self_on_a_field_not_marked_clone`).
        Limit::SharedSelfUnmarked => {
            push(pointer.map(|name| format!("{method} takes `self: {name}<Self>`")));
            push(
                variant
                    .clone()
                    .zip(stored.clone())
                    .map(|(variant, stored)| {
                        format!("{variant} dereferences {} `{stored}`", article(&stored))
                    }),
            );
            push(Some(match cell.s0.descriptor().is_struct() {
                true => String::from("`#[dispatch(deref, clone)]` on the field"),
                false => format!("`#[dispatch(deref, clone)]` on {}", variant.clone().unwrap_or_default()),
            }));
        }
        // The pointer the receiver names, which the target is not reached
        // through (`rc_self_over_an_arc_holder`).
        Limit::SharedSelfOnOtherPointer => {
            push(pointer.map(|name| format!("{method} takes `self: {name}<Self>`")));
            push(
                variant
                    .clone()
                    .zip(stored.clone())
                    .zip(pointer)
                    .map(|((variant, stored), name)| {
                        let article = article(&stored);
                        format!("{variant} dereferences {article} `{stored}`, which is no `{name}`")
                    }),
            );
            push(pointer.map(|name| {
                format!("hold `{name}<..>` in a `#[dispatch(deref, clone)]` {noun}")
            }));
        }
        // The route as the option spells it, the variant, and the pointer
        // it goes on past, as written.
        Limit::SharedSelfPastPointer => {
            push(pointer.map(|name| format!("{method} takes `self: {name}<Self>`")));
            let route = target.and_then(|(_, target)| route(&target, false));
            push(
                route
                    .zip(variant.clone())
                    .zip(stored.clone())
                    .map(|((route, variant), stored)| {
                        format!("the route `{route}` of {variant} goes on past its `{stored}`")
                    }),
            );
        }
        // The pointer as written, whose type ends in neither name.
        Limit::CloneOnOtherPointer => {
            push(stored.clone().map(|stored| format!("`{stored}` ends in neither")));
        }
        // The payload held plain, and the pointer to hold it in
        // (`arc_self_on_a_plain_field`, `arc_self_on_each_holder`).
        Limit::SharedSelfPlain => {
            push(pointer.map(|name| format!("{method} takes `self: {name}<Self>`")));
            push(
                variant
                    .clone()
                    .zip(stored.clone())
                    .map(|(variant, stored)| format!("{variant} holds a plain `{stored}`")),
            );
            push(stored.clone().zip(pointer).map(|(stored, name)| {
                format!("hold `{name}<{stored}>` in a `#[dispatch(deref, clone)]` {noun}")
            }));
        }
        Limit::UnitVariant | Limit::TwoFields => {
            push(variant.clone());
            push(slot.map(|slot| format!("`{}(Payload)`", slot.name())));
        }
        // The option goes on the attribute that implements the trait: "For
        // a trait implemented by a partial impl block, these options go on
        // the block's attribute instead" (options.md). "If the trait gives
        // the method a body, you can leave it to that default with
        // `#[dispatch(default)]` in a partial impl block" (limits.md); a
        // restatement does not see the real trait's body.
        Limit::SelfArgumentWithoutMismatch => {
            push(Some(format!("{method} takes `Self` arguments")));
            let block = cell.path_descriptor().site == PathSite::Block;
            push(Some(String::from(match block {
                true => "`mismatch(m = <expr>)` on this block's attribute",
                false => "`mismatch(m = <expr>)` on the enum",
            })));
            let provided = cell.qual.descriptor().provided && !cell.decl.descriptor().restated;
            if provided {
                push(Some(String::from(
                    "or leave the method to the trait's default with `#[dispatch(default)] fn m(..);`",
                )));
                push(Some(match block {
                    true => String::from("in this block"),
                    false => format!("in a {}", block_header(cell)),
                }));
            }
        }
        // "Where every variant does reach one type, write the method in a
        // partial impl block" (limits.md).
        Limit::OpaqueReturn => {
            push(Some(format!("{method} returns `")));
            push(Some(String::from("where every variant reaches one type")));
        }
        // A provided method is offered the trait's default in a partial
        // impl block (limits.md); an inherent method has no trait default
        // to offer, and a restatement's methods count as required.
        Limit::SelfInReturn => {
            push(Some(format!("{method} returns `")));
            push(Some(String::from("back into `E`")));
            let provided = cell.qual.descriptor().provided && !cell.decl.descriptor().restated;
            let inherent = cell.path_descriptor().site == PathSite::Inherent;
            if provided && !inherent {
                push(Some(format!(
                    "`#[dispatch(default)] fn {}(..);` in a {}",
                    method.trim_matches('`'),
                    block_header(cell)
                )));
            }
        }
        Limit::DerefSelfReturn => {
            push(Some(format!("{method} returns `Self`")));
            push(variant.map(|variant| format!("payload of {variant}")));
        }
        // The route the receiver takes, the one named for a mutable borrow
        // where the receiver borrows mutably.
        Limit::RouteSelfReturn => {
            push(Some(format!("{method} returns `Self`")));
            let exclusive = cell.recv.descriptor().lends == Lends::Exclusive;
            let route = target.and_then(|(_, target)| route(&target, exclusive));
            push(
                route
                    .zip(variant)
                    .map(|(route, variant)| format!("the route `{route}` of {variant}")),
            );
        }
        Limit::SelfReturnOtherFields => {
            push(Some(format!("{method} returns `Self`")));
            push(variant.map(|variant| format!("other fields of {variant}")));
        }
        Limit::BoxSelfPlain => {
            push(Some(format!("{method} takes `self: Box<Self>`")));
            push(
                variant
                    .zip(stored)
                    .map(|(variant, stored)| format!("{variant} holds a plain `{stored}`")),
            );
        }
        Limit::NamedFieldUnderWrapper => {
            push(Some(format!("{method} returns `Self` inside")));
            push(Some(String::from("`E` has a named field")));
        }
        // The variant, and the tuple variant a path builds, over the type
        // its field holds as written.
        Limit::NamedVariantUnderWrapper => {
            push(Some(format!("{method} returns `Self` inside")));
            push(variant.map(|variant| format!("{variant} holds its payload in a named field")));
            push(
                slot.zip(stored).map(|(slot, stored)| {
                    format!("write the variant as `{}({stored})`", slot.name())
                }),
            );
        }
        // The option as the field's attribute spells it, by its key.
        Limit::VariantFieldOption => {
            let key = target.and_then(|(_, target)| target.option).map(|option| {
                option
                    .split(|character: char| !character.is_alphanumeric() && character != '_')
                    .next()
                    .unwrap_or(option)
                    .to_owned()
            });
            push(key.map(|key| format!("unknown option `{key}`")));
        }
        Limit::MacroInBlock => {}
        Limit::BoxSelfOnSharedPointer
        | Limit::MovesThroughSharedPointer
        | Limit::MutableBorrowThroughSharedPointer => {
            push(Some(format!("{method} {}", takes(cell, limit))));
            push(
                variant
                    .zip(stored)
                    .map(|(variant, stored)| {
                        format!("{variant} dereferences {} `{stored}`", article(&stored))
                    }),
            );
        }
        Limit::MethodRouteOnMutSelf => {
            push(Some(format!("{method} {}", takes(cell, limit))));
            let route = target.and_then(|(_, target)| route(&target, false));
            push(
                route
                    .zip(variant)
                    .map(|(route, variant)| format!("the route `{route}` of {variant}")),
            );
        }
        Limit::UnsuppliedType => push(Some(String::from("every variant of `E`"))),
        Limit::DefaultWithoutDefault => {
            push(Some(format!("{method} has no default body in `Probe")))
        }
        // A struct is forwarded to its field, and the sentence speaks of
        // the struct and its field (`inherent_all_with_body_on_a_struct`,
        // #18).
        Limit::BodyNeverRuns => push(Some(match cell.s0.descriptor().is_struct() {
            true => format!("{method} is forwarded to the struct's field"),
            false => format!("{method} is forwarded to every variant"),
        })),
        Limit::ArmNamingNoVariant => push(Some(format!("an arm of {method} names the variants"))),
        // The method, and the method that calls the helper the sentence
        // offers (`inherent_all_with_code_around_its_match`).
        Limit::BodyAroundItsMatch => {
            push(Some(format!("{method} is forwarded to every variant")));
            push(Some(format!("call that method from {method}")));
        }
        Limit::ArmsBesideSelfArgument => push(Some(format!("{method} takes `Self` arguments"))),
        // The trait as the field spells it, the field, and the trait as
        // its home spells it.
        Limit::FieldTraitSpelt => push(cell.s0.home_prefix().map(|prefix| {
            format!("`{TRAIT_ON_FIELD}` on `held` and `{prefix}::{TRAIT_ON_FIELD}` on the struct")
        })),
        Limit::BlockTraitSpelt => push(cell.s0.home_prefix().map(|prefix| {
            format!("`{TRAIT_ON_FIELD}` on `held` and `{prefix}::{TRAIT_ON_FIELD}` here")
        })),
        // The trait as the field spells it, the field, the trait as its
        // home spells it, and the way around written for the field's.
        Limit::FieldTraitTypo | Limit::BlockTraitTypo => {
            push(Some(format!("`{MISSPELT_TRAIT_ON_FIELD}` on `held`")));
            push(Some(format!("did you mean `{TRAIT_ON_FIELD}`?")));
            push(Some(format!("`self::{MISSPELT_TRAIT_ON_FIELD}`")));
        }
        // The method, and the mark that forwards it in the subject's words
        // (#18).
        Limit::BodilessInBlock => {
            push(Some(format!("{method} has no body")));
            push(Some(String::from(match cell.s0.descriptor().is_struct() {
                true => "forward it to the struct's field with `#[dispatch(*)]`",
                false => "forward it with `#[dispatch(*)]` or `#[dispatch(Variant, ..)]`",
            })));
        }
        // The later option, the earlier one, and the enum.
        Limit::FromContradicted => push(Some(String::from(
            "`from = false` contradicts `from = true` on another attribute of `E`",
        ))),
        Limit::IntoRepeated => push(Some(String::from(
            "`into = support::Sink` is given twice on `E`",
        ))),
        // The method and the two fields it names, in the mark's order.
        Limit::TwoFieldsNamed => push(Some(format!(
            "{method} names two fields, `held` and `label`"
        ))),
        // The field the method names, and the one the trait goes to.
        Limit::FieldElsewhere => push(Some(String::from(
            "`label` is a field of `E`, but this trait is forwarded to `held`",
        ))),
        Limit::ArmsMatchedByPlace => {
            push(Some(String::from("every variant of `E` is under `#[cfg]`")));
            push(Some(format!("so {method} is matched as `match *self`")));
        }
        // Each variant that holds no single payload gets a sentence of its
        // own on the one anchor (`star_over_variants_without_a_payload_
        // beside_a_self_argument`), so a sentence names any of them.
        // Where the method may hold arms of its own, the way out is the
        // variant's arm, its fields left to a rest pattern.
        Limit::StarOverUnforwardable => {
            push(Some(format!("{method} is forwarded to every variant")));
            let held: Vec<Slot> = cell
                .slots()
                .into_iter()
                .filter(|slot| matches!(slot.variant, SlotVariant::Unit | SlotVariant::Pair))
                .collect();
            if cell.takes_own_arms() {
                let arms = held
                    .iter()
                    .map(|slot| {
                        let rest = match slot.variant {
                            SlotVariant::Pair => "(..)",
                            SlotVariant::Unit | SlotVariant::Live(_) => "",
                        };
                        format!("`match self {{ Self::{}{rest} => .. }}`", slot.name())
                    })
                    .collect();
                arm = Some(Fragment(arms));
            }
            let held = held
                .iter()
                .map(|slot| format!("`{}`", slot.name()))
                .collect();
            any = Some(Fragment(held));
        }
        Limit::IntoOtherFields | Limit::RestatedConversions => {}
        // The struct and the trait, as the snapshot
        // `struct_without_marked_field_on_the_attribute` names them; its
        // fields hold no pointer, so the sentence names no `deref`.
        Limit::NoFieldMarked => push(Some(String::from(
            "`E` has several fields; mark the one to forward `Probe` to with `#[dispatch]`, or name",
        ))),
        // The trait as its block names it and the method the mark is on,
        // as the snapshots `block_mark_for_no_method` and
        // `block_mark_for_a_method_a_restatement_does_not_list` name them.
        Limit::MarkForNoMethod => push(Some(format!(
            "`Probe` has no method `{}`",
            unclaimed_name(cell)
        ))),
        Limit::MarkForUnlistedMethod => push(Some(format!(
            "the restatement of `Probe` lists no method `{}`",
            unclaimed_name(cell)
        ))),
        // The method the mark is on, as the snapshots
        // `block_mark_beside_the_written_method` and
        // `block_mark_beside_the_written_method_under_cfg` name it.
        Limit::MarkBesideWritten | Limit::MarkBesideWrittenUnderCfg => {
            push(Some(String::from("`m` is written in full in this block")))
        }
        // The methods the block leaves out, in the trait's order, one or
        // several, as the snapshots `block_forward_leaving_a_method_out`
        // and `block_forward_on_an_enum_leaving_two_methods_out` name them.
        Limit::ForwardUnaccounted => push(Some(match cell.forward_unaccounted().as_slice() {
            [one] => format!("`{one}` is a method of `Probe` that this block"),
            several => {
                let names: Vec<String> = several.iter().map(|name| format!("`{name}`")).collect();
                let (last, rest) = names.split_last().expect("a method is left out");
                format!(
                    "{} and {last} are methods of `Probe` that this block",
                    rest.join(", ")
                )
            }
        })),
        // The trait, or its restatement, and the entry, as the snapshots
        // `block_forward_entry_for_no_method` and
        // `block_forward_entry_a_restatement_does_not_list` name them.
        Limit::ForwardEntryForNoMethod => push(Some(match cell.decl.descriptor().restated {
            true => format!(
                "the restatement of `Probe` lists no method `{}`",
                forward_entry(cell)
            ),
            false => format!("`Probe` has no method `{}`", forward_entry(cell)),
        })),
        Limit::ForwardEntryTwice => push(Some(format!(
            "`{}` is listed twice",
            forward_entry(cell)
        ))),
        // How the block holds the method, as the snapshots
        // `block_forward_entry_written_as_well` and
        // `block_forward_entry_marked_as_well` say it.
        Limit::ForwardEntryHeld => push(Some(format!(
            "`{}` is {} in this block without a `#[cfg]`",
            forward_entry(cell),
            match cell.path_descriptor().form {
                PathForm::Written => "written",
                PathForm::Forwarded
                | PathForm::First
                | PathForm::Default
                | PathForm::Arms => "marked",
            }
        ))),
        // The method and the trait whose default it lacks.
        Limit::ForwardConditionalWithoutDefault => {
            push(Some(format!("{method} has no default body in `Probe`")))
        }
        // A sentence about a struct speaks of the struct, as the snapshot
        // `struct_forward_on_its_own_attribute` does.
        Limit::ForwardOnSubject => push(Some(String::from(
            match cell.s0.descriptor().is_struct() {
                true => "the struct's own attribute",
                false => "the enum's own attribute",
            },
        ))),
        // The way around a variant's mark, and a struct's field's, as the
        // snapshots `mark_under_cfg_attr_on_a_variant` and
        // `mark_under_cfg_attr_on_a_struct_field` spell them.
        Limit::MarkUnderCfgAttr => push(Some(String::from(
            match cell.s0.descriptor().is_struct() {
                true => "mark the field in every build, with a bare `#[whichever::dispatch]` on the struct",
                false => "write the variant twice, under `#[cfg(..)]` with the mark and under `#[cfg(not(..))]` without it",
            },
        ))),
        // Open question: whether `into` reports each variant that holds no
        // payload or the first alone is not pinned; a sentence is read as
        // naming any of them.
        Limit::IntoWithoutPayload => {
            let units: Vec<String> = cell
                .slots()
                .into_iter()
                .filter(|slot| slot.variant == SlotVariant::Unit)
                .map(|slot| format!("`{}` holds no payload", slot.name()))
                .collect();
            any = Some(Fragment(units));
        }
        Limit::ConstDisagreement => push(variant.map(|variant| format!("of variant {variant}"))),
        // The parameter and the enum it is a parameter of, as the
        // snapshots name `I` of `Adapter` and `T` of `Kind`.
        Limit::FromOverlapTypeParameter | Limit::TryFromTypeParameter => push(
            slot.and_then(|slot| slot.parameter)
                .map(|parameter| format!("`{parameter}` is a type parameter of `E`")),
        ),
        Limit::MismatchForAbsentMethod => push(Some(format!("`Probe` has no method {method}"))),
        // The sentence is on the method and names the variant that holds
        // the trait object, the mark that leaves the method to the trait's
        // default, and the pointer held without `deref`, which is the way
        // where the pointer implements the trait itself
        // (foreign-traits-are-restated.md: a `Box<dyn Iterator>` does).
        Limit::SizedOnObject => {
            push(Some(format!("{method} requires `Self: Sized`")));
            push(Some(format!(
                "`#[dispatch(default)] fn {}(..);` in a {}",
                method.trim_matches('`'),
                block_header(cell)
            )));
            push(Some(String::from(
                "hold `Box<dyn Probe>` without `deref` where it implements the trait itself",
            )));
            let objects: Vec<String> = cell
                .method_slots()
                .into_iter()
                .filter(|(_, _, target)| target.is_object())
                .map(|(slot, _, _)| format!("`{}` holds a trait object", slot.name()))
                .collect();
            any = Some(Fragment(objects));
        }
        // The type, its declaration's parameter, and the block it goes in,
        // with the header a block over the enum writes, the lifetime of a
        // subject that borrows included.
        Limit::GenericAssociatedType => {
            push(Some(String::from("`Item` is a generic associated type")));
            // A sentence about a struct speaks of the struct (#18).
            push(Some(match cell.s0.descriptor().is_struct() {
                true => String::from("which only the struct can declare"),
                false => String::from("which only the enum can declare"),
            }));
            push(Some(String::from("`type Item<'v> = ..;`")));
            let borrows = cell
                .live_slots()
                .iter()
                .any(|(_, _, target)| target.borrows());
            // The trait as the subject's attribute spells it.
            let probe = match cell.s0.home_prefix() {
                Some(prefix) => format!("{prefix}::Probe"),
                None => String::from("Probe"),
            };
            push(Some(match borrows {
                true => format!("{}<'a> {probe} for E<'a>` block", block_header(cell)),
                false => format!("{} {probe} for E` block", block_header(cell)),
            }));
        }
    }
    names.extend(any.filter(|fragment| !fragment.0.is_empty()));
    names.extend(arm.filter(|fragment| !fragment.0.is_empty()));
    names
}
