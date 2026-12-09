//! Why a method cannot be forwarded to a target, and the sentence that
//! says so.
//!
//! The engine judges before it writes: a [`Refusal`] is the reason one
//! target cannot take one method, as a value, and its sentence is worded
//! here, on the payload, with the way around it that the method's path
//! offers. A refused target's arm holds the sentence, under the variant's
//! own `cfg`, so a build without the variant forwards the rest.
use std::fmt;

use syn::{Error, Ident, Signature};

use crate::shape::{Pointer, SharedPointer};
use crate::spelling;
use crate::subject::{Holder, Target};
use crate::words::Words;

/// The ways out a sentence offers a method that cannot be forwarded as it
/// is written: an impl by hand on the trait path, a body on the inherent
/// path, the body itself where the method has one for the variants it does
/// not name, and an arm of the method's own where its body holds them.
#[derive(Clone, Copy)]
pub(crate) struct WayOut {
    /// Whether the method is a trait's, forwarded by the subject's
    /// attribute or in a partial impl block, and not an inherent block's.
    pub(crate) on_trait: bool,
    /// Whether the method has a body: the arm for the variants it does not
    /// name, or under `*` the arms it writes itself.
    pub(crate) has_body: bool,
    /// Whether that body holds arms of the method's own, under `*`, so
    /// that a variant is answered by one more arm and by nothing less.
    pub(crate) own_arms: bool,
    /// Whose words the way out is said in: the body of an enum's method
    /// answers for every variant, and a struct has none.
    pub(crate) words: Words,
}

impl WayOut {
    /// The way out a sentence about the whole method offers: where the
    /// method names its variants and has a body for the rest, the body
    /// handles every variant once the mark is gone.
    pub(crate) fn of_method(self) -> &'static str {
        if self.own_arms {
            return "drop its `#[dispatch(*)]` and write every variant's arm in the body";
        }
        if self.has_body {
            return match self.words {
                Words::Enum => "drop its `#[dispatch(..)]`, and the body handles every variant",
                Words::Struct => "drop its `#[dispatch(..)]`, and the body handles the call itself",
            };
        }
        self.by_hand()
    }

    /// The way out a sentence about `variant` offers: the body, where the
    /// method has one for the variants it does not name.
    pub(crate) fn of_variant(self, variant: &Ident) -> String {
        if self.own_arms {
            return format!("write the arm of `{variant}` in the method's body");
        }
        if self.has_body {
            return format!("leave `{variant}` to the body");
        }
        String::from(self.by_hand())
    }

    /// The way out when the value cannot be built around `variant`'s
    /// payload again.
    fn of_rebuilding(self, variant: &Ident) -> String {
        if self.own_arms {
            return format!("write the arm of `{variant}` in the method's body");
        }
        if self.has_body {
            return format!("leave `{variant}` to the body");
        }
        String::from(if self.on_trait {
            "write the method in a `#[whichever::dispatch] impl` block"
        } else {
            "give it a body instead"
        })
    }

    /// The way out a sentence about a signature no arm can be written for
    /// offers: a trait's method is written in a partial impl block, named
    /// by its header, since the sentence may be read on another crate's
    /// attribute, far from any block. A method with a body has the body's
    /// way, and an inherent method, which has no block, the method's.
    pub(crate) fn in_a_block(self, block: Option<&str>) -> String {
        match block {
            Some(header) if !self.has_body => {
                format!("write the method in a `#[whichever::dispatch] {header}` block")
            }
            _ => String::from(self.of_method()),
        }
    }

    /// What the method's path offers one that cannot be forwarded.
    fn by_hand(self) -> &'static str {
        if self.on_trait {
            "implement the method by hand"
        } else {
            "give it a body"
        }
    }
}

/// What a method takes that a target cannot give, as the signature has it.
#[derive(Clone, Copy)]
pub(crate) enum Taken<'a> {
    /// `&mut self`.
    MutSelf,
    /// `self: Pin<&mut Self>`.
    PinnedMutSelf,
    /// A `&mut Self` argument.
    MutArgument(&'a Ident),
    /// `self` by value.
    SelfByValue,
    /// `self: Box<Self>`.
    BoxedSelf,
    /// A `Self` argument by value.
    ArgumentByValue(&'a Ident),
}

impl fmt::Display for Taken<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Taken::MutSelf => formatter.write_str("`&mut self`"),
            Taken::PinnedMutSelf => formatter.write_str("`self: Pin<&mut Self>`"),
            Taken::MutArgument(argument) => write!(formatter, "`{argument}: &mut Self`"),
            Taken::SelfByValue => formatter.write_str("`self` by value"),
            Taken::BoxedSelf => formatter.write_str("`self: Box<Self>`"),
            Taken::ArgumentByValue(argument) => write!(formatter, "`{argument}` by value"),
        }
    }
}

/// How a method borrows its target mutably.
#[derive(Clone, Copy)]
pub(crate) enum MutableBorrow<'a> {
    /// By what it takes.
    Takes(Taken<'a>),
    /// By the place it returns as `&mut`.
    Returns,
}

impl fmt::Display for MutableBorrow<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MutableBorrow::Takes(taken) => write!(formatter, "takes {taken}"),
            MutableBorrow::Returns => formatter.write_str("returns a `&mut`"),
        }
    }
}

/// Why a method cannot be forwarded to one target.
#[derive(Clone, Copy)]
pub(crate) enum Refusal<'a> {
    /// The method requires `Self: Sized`, and the target is a trait
    /// object. A hand leaves such a method to the trait's default, and the
    /// partial block named here says so with `#[dispatch(default)]`; or it
    /// holds the pointer itself where the pointer implements the trait, as
    /// a `Box<dyn Iterator>` does, and every method is the pointer's.
    TraitObject {
        declared: &'a Signature,
        block_header: &'a str,
    },
    /// The method returns `Self`, which cannot be wrapped back through the
    /// target's route.
    RewrapThroughRoute,
    /// The method borrows mutably, and the route ends in a method call,
    /// with no route named for a mutable borrow: what a method returns is
    /// a value, handed over as it is, which is a `&mut` only where the
    /// method lends one; a field is a place, borrowed either way.
    MethodRouteBorrowedMutably(Taken<'a>),
    /// The method borrows mutably, and the route dereferences a pointer
    /// that lends what it points at shared and never exclusively.
    SharedPointerBorrowedMutably(MutableBorrow<'a>),
    /// The method moves its target out, and the route dereferences a
    /// pointer that is no `Box`: a value is moved out of a `Box` by
    /// dereferencing it, and out of nothing else.
    MovedOutOfPointer(Taken<'a>),
    /// The method takes `self: Box<Self>`, and the target is not a
    /// dereferenced `Box` to hand over.
    NoBoxToHandOver,
    /// The method takes `self: Rc<Self>` or `self: Arc<Self>`, and the
    /// target is not that pointer, dereferenced and marked `clone`, to hand
    /// a clone of over.
    NoPointerToClone(SharedPointer),
    /// The method returns `Self`, and the subject cannot be built around
    /// the payload's result: other fields would be missing, or a path has
    /// to build it and none does.
    NotRebuilt,
}

impl Refusal<'_> {
    /// Returns the sentence: on the payload, or for a trait object on the
    /// trait's method, naming the way around it.
    pub(crate) fn error(
        &self,
        method: &Ident,
        target: &Target,
        subject: &Ident,
        way_out: WayOut,
    ) -> Error {
        let Target { payload, route, .. } = *target;
        let ident = target.spoken(subject);
        let spelled = spelling::spelled(payload);
        let message = match self {
            Refusal::TraitObject {
                declared,
                block_header,
            } => {
                return Error::new_spanned(
                    declared,
                    format!("`{method}` requires `Self: Sized`, and `{}` holds a trait object, which is not; leave it to the trait's default with `#[dispatch(default)] fn {method}(..);` in a `#[whichever::dispatch] {block_header}` block, hold `{spelled}` without `deref` where it implements the trait itself, or implement the method by hand", target.ident()),
                );
            }
            Refusal::RewrapThroughRoute if route.is_deref() => {
                format!("`{method}` returns `Self`, which cannot be wrapped back into the dereferenced payload of `{ident}`; drop `deref` on it or {}", way_out.of_variant(ident))
            }
            Refusal::RewrapThroughRoute => {
                format!("`{method}` returns `Self`, which cannot be wrapped back through the route `{}` of `{ident}`, whose other fields are gone; drop `via` on it or {}", route.spelled(), way_out.of_variant(ident))
            }
            Refusal::MethodRouteBorrowedMutably(taken) => {
                format!("`{method}` takes {taken}, and the route `{}` of `{ident}` ends in a method call, which may not lend mutably; give the route a mutable borrow takes, `via_mut = ..`, or {}", route.spelled(), way_out.of_variant(ident))
            }
            Refusal::SharedPointerBorrowedMutably(does) => {
                format!("`{method}` {does}, and `{ident}` dereferences {} `{spelled}`, which cannot be borrowed mutably; hold a `Box` or a `&mut`, or {}", spelling::article(&spelled), way_out.of_variant(ident))
            }
            Refusal::MovedOutOfPointer(taken) => {
                format!("`{method}` takes {taken}, and `{ident}` dereferences {} `{spelled}`, which a value cannot be moved out of; hold a `Box`, or {}", spelling::article(&spelled), way_out.of_variant(ident))
            }
            // A `deref` variant over another pointer has no box to hand
            // over, and boxing the pointer would not make one of what it
            // points at.
            Refusal::NoBoxToHandOver if route.starts_with_deref() => {
                format!("`{method}` takes `self: Box<Self>`, and `{ident}` dereferences {} `{spelled}`, which is no `Box` to hand over; hold a `Box`, or {}", spelling::article(&spelled), way_out.of_variant(ident))
            }
            Refusal::NoBoxToHandOver => {
                // A payload that already is a `Box` only lacks `deref`.
                let advice = if Pointer::of(payload) == Pointer::Box {
                    // The variant by its name; a struct's one field is
                    // what the span points at.
                    let to = match target.place.holder {
                        Holder::Variant(_) => format!("`{ident}`"),
                        Holder::Struct => String::from("the field"),
                    };
                    format!("add `#[dispatch(deref)]` to {to}")
                } else {
                    let noun = target.noun();
                    format!("hold `Box<{spelled}>` in a `#[dispatch(deref)]` {noun}")
                };
                format!("`{method}` takes `self: Box<Self>`, and `{ident}` holds a plain `{spelled}`; {advice}, or {}", way_out.of_variant(ident))
            }
            // The pointer is there and dereferenced, and nothing says it
            // may be cloned, which is a reference count a call.
            Refusal::NoPointerToClone(pointer)
                if route.is_deref() && SharedPointer::of(payload) == Some(*pointer) =>
            {
                let name = pointer.name();
                let article = spelling::article(&spelled);
                format!("`{method}` takes `self: {name}<Self>`, and `{ident}` dereferences {article} `{spelled}`, which is handed over only as a clone, one more reference count a call; say so with `#[dispatch(deref, clone)]` on {}, or {}", target.the_holder(), way_out.of_variant(ident))
            }
            // The pointer is there, and the route goes on past it to a
            // field or a method: what is handed over is the pointer whole.
            Refusal::NoPointerToClone(pointer)
                if route.starts_with_deref() && SharedPointer::of(payload) == Some(*pointer) =>
            {
                let name = pointer.name();
                format!("`{method}` takes `self: {name}<Self>`, and the route `{}` of `{ident}` goes on past its `{spelled}`, the pointer that would be handed over; reach the target with `deref` alone, `#[dispatch(deref, clone)]`, or {}", route.spelled(), way_out.of_variant(ident))
            }
            Refusal::NoPointerToClone(pointer) if route.starts_with_deref() => {
                let name = pointer.name();
                let article = spelling::article(&spelled);
                format!("`{method}` takes `self: {name}<Self>`, and `{ident}` dereferences {article} `{spelled}`, which is no `{name}` to hand a clone of over; hold `{name}<..>` in a `#[dispatch(deref, clone)]` {}, or {}", target.noun(), way_out.of_variant(ident))
            }
            Refusal::NoPointerToClone(pointer) => {
                let name = pointer.name();
                // A payload that already is the pointer only lacks its mark.
                let advice = if SharedPointer::of(payload) == Some(*pointer) {
                    format!("add `#[dispatch(deref, clone)]` to {}", target.the_holder())
                } else {
                    format!(
                        "hold `{name}<{spelled}>` in a `#[dispatch(deref, clone)]` {}",
                        target.noun()
                    )
                };
                format!("`{method}` takes `self: {name}<Self>`, and `{ident}` holds a plain `{spelled}`; {advice}, or {}", way_out.of_variant(ident))
            }
            // A struct or a variant whose one field is named is built
            // around a value by its braces and by no path, and a `Self`
            // under an `Option` or a `Result` is mapped with a path: the
            // closure a hand writes there is what the attribute does not.
            Refusal::NotRebuilt if target.is_built_by_no_path() => match target.place.holder {
                Holder::Struct => {
                    format!("`{method}` returns `Self` inside an `Option` or a `Result`, where a path rebuilds the value, and `{subject}` has a named field, which no path builds; make it a tuple struct, `struct {subject}({spelled});`, or {}", way_out.of_rebuilding(ident))
                }
                Holder::Variant(_) => {
                    format!("`{method}` returns `Self` inside an `Option` or a `Result`, where a path rebuilds the value, and `{ident}` holds its payload in a named field, which no path builds; write the variant as `{ident}({spelled})`, or {}", way_out.of_rebuilding(ident))
                }
            },
            Refusal::NotRebuilt => {
                format!("`{method}` returns `Self`, which cannot be built around the other fields of `{ident}`; {}", way_out.of_rebuilding(ident))
            }
        };
        Error::new_spanned(payload, message)
    }
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::*;

    fn way_out(on_trait: bool, has_body: bool) -> WayOut {
        WayOut {
            on_trait,
            has_body,
            own_arms: false,
            words: Words::Enum,
        }
    }

    #[test]
    fn a_method_without_a_body_is_implemented_by_hand_or_given_one() {
        let variant: Ident = parse_quote!(Circle);
        let on_trait = way_out(true, false);
        assert_eq!(on_trait.of_method(), "implement the method by hand");
        assert_eq!(
            on_trait.of_variant(&variant),
            "implement the method by hand"
        );
        assert_eq!(
            on_trait.of_rebuilding(&variant),
            "write the method in a `#[whichever::dispatch] impl` block"
        );
        let inherent = way_out(false, false);
        assert_eq!(inherent.of_method(), "give it a body");
        assert_eq!(inherent.of_variant(&variant), "give it a body");
        assert_eq!(inherent.of_rebuilding(&variant), "give it a body instead");
    }

    #[test]
    fn a_method_with_a_body_leaves_the_variant_to_it_on_either_path() {
        let variant: Ident = parse_quote!(Circle);
        for on_trait in [true, false] {
            let with_body = way_out(on_trait, true);
            assert_eq!(
                with_body.of_method(),
                "drop its `#[dispatch(..)]`, and the body handles every variant"
            );
            assert_eq!(with_body.of_variant(&variant), "leave `Circle` to the body");
            assert_eq!(
                with_body.of_rebuilding(&variant),
                "leave `Circle` to the body"
            );
        }
    }

    #[test]
    fn a_structs_method_with_a_body_is_answered_by_the_body_alone() {
        for on_trait in [true, false] {
            let with_body = WayOut {
                words: Words::Struct,
                ..way_out(on_trait, true)
            };
            assert_eq!(
                with_body.of_method(),
                "drop its `#[dispatch(..)]`, and the body handles the call itself"
            );
        }
    }

    #[test]
    fn a_method_with_arms_of_its_own_is_given_one_more_on_either_path() {
        let variant: Ident = parse_quote!(Circle);
        for on_trait in [true, false] {
            let own_arms = WayOut {
                on_trait,
                has_body: true,
                own_arms: true,
                words: Words::Enum,
            };
            assert_eq!(
                own_arms.of_method(),
                "drop its `#[dispatch(*)]` and write every variant's arm in the body"
            );
            assert_eq!(
                own_arms.of_variant(&variant),
                "write the arm of `Circle` in the method's body"
            );
            assert_eq!(
                own_arms.of_rebuilding(&variant),
                "write the arm of `Circle` in the method's body"
            );
        }
    }

    #[test]
    fn a_signature_no_arm_is_written_for_is_written_in_a_block_or_by_the_methods_way() {
        let block = Some("impl Shape for Any");
        assert_eq!(
            way_out(true, false).in_a_block(block),
            "write the method in a `#[whichever::dispatch] impl Shape for Any` block",
            "a trait's method is written where the impl is, not by hand in full"
        );
        assert_eq!(
            way_out(true, false).in_a_block(None),
            "implement the method by hand",
            "without a block to name, the method's own way is offered"
        );
        assert_eq!(way_out(false, false).in_a_block(None), "give it a body");
        for on_trait in [true, false] {
            assert_eq!(
                way_out(on_trait, true).in_a_block(block.filter(|_| on_trait)),
                "drop its `#[dispatch(..)]`, and the body handles every variant"
            );
            let own_arms = WayOut {
                own_arms: true,
                ..way_out(on_trait, true)
            };
            assert_eq!(
                own_arms.in_a_block(block.filter(|_| on_trait)),
                "drop its `#[dispatch(*)]` and write every variant's arm in the body"
            );
            let on_a_struct = WayOut {
                words: Words::Struct,
                ..way_out(on_trait, true)
            };
            assert_eq!(
                on_a_struct.in_a_block(block.filter(|_| on_trait)),
                "drop its `#[dispatch(..)]`, and the body handles the call itself"
            );
        }
    }

    #[test]
    fn a_pointer_is_named_with_its_article() {
        let shapes = || -> crate::subject::Subject {
            parse_quote! {
                enum Any {
                    #[dispatch(deref)]
                    Counted(Rc<Circle>),
                    #[dispatch(deref)]
                    Atomic(Arc<Circle>),
                    #[dispatch(deref)]
                    Borrowed(&'static Circle),
                }
            }
        };
        assert_eq!(
            sentence(
                shapes(),
                "Counted",
                Refusal::SharedPointerBorrowedMutably(MutableBorrow::Takes(Taken::MutSelf))
            ),
            "`spawn` takes `&mut self`, and `Counted` dereferences an `Rc<Circle>`, which cannot be borrowed mutably; hold a `Box` or a `&mut`, or implement the method by hand",
            "`Rc` is read letter by letter"
        );
        assert_eq!(
            sentence(
                shapes(),
                "Atomic",
                Refusal::MovedOutOfPointer(Taken::SelfByValue)
            ),
            "`spawn` takes `self` by value, and `Atomic` dereferences an `Arc<Circle>`, which a value cannot be moved out of; hold a `Box`, or implement the method by hand"
        );
        assert_eq!(
            sentence(shapes(), "Atomic", Refusal::NoBoxToHandOver),
            "`spawn` takes `self: Box<Self>`, and `Atomic` dereferences an `Arc<Circle>`, which is no `Box` to hand over; hold a `Box`, or implement the method by hand"
        );
        assert_eq!(
            sentence(shapes(), "Borrowed", Refusal::NoBoxToHandOver),
            "`spawn` takes `self: Box<Self>`, and `Borrowed` dereferences a `&'static Circle`, which is no `Box` to hand over; hold a `Box`, or implement the method by hand"
        );
    }

    /// The sentence `refusal` gives on `variant` of `subject` for `method`.
    fn sentence(subject: crate::subject::Subject, variant: &str, refusal: Refusal) -> String {
        let entries = subject.read().unwrap();
        let target = entries
            .targets()
            .into_iter()
            .find(|target| target.ident() == variant)
            .expect("a target of that name");
        let method: Ident = parse_quote!(spawn);
        refusal
            .error(&method, &target, subject.ident(), way_out(true, false))
            .to_string()
    }

    #[test]
    fn a_shared_receiver_is_told_what_its_holder_lacks() {
        let shapes = || -> crate::subject::Subject {
            parse_quote! {
                enum Any {
                    #[dispatch(deref)]
                    Unmarked(Arc<Circle>),
                    #[dispatch(deref, clone)]
                    Cloned(Arc<Circle>),
                    #[dispatch(deref)]
                    Boxed(Box<Circle>),
                    Held(Arc<Circle>),
                    Plain(Circle),
                    #[dispatch(via = .inner*)]
                    Routed(Holder),
                }
            }
        };
        let arc = || Refusal::NoPointerToClone(SharedPointer::Arc);
        assert_eq!(
            sentence(shapes(), "Unmarked", arc()),
            "`spawn` takes `self: Arc<Self>`, and `Unmarked` dereferences an `Arc<Circle>`, which is handed over only as a clone, one more reference count a call; say so with `#[dispatch(deref, clone)]` on `Unmarked`, or implement the method by hand"
        );
        assert_eq!(
            sentence(shapes(), "Cloned", Refusal::NoPointerToClone(SharedPointer::Rc)),
            "`spawn` takes `self: Rc<Self>`, and `Cloned` dereferences an `Arc<Circle>`, which is no `Rc` to hand a clone of over; hold `Rc<..>` in a `#[dispatch(deref, clone)]` variant, or implement the method by hand",
            "the kinds have to match"
        );
        assert_eq!(
            sentence(shapes(), "Boxed", arc()),
            "`spawn` takes `self: Arc<Self>`, and `Boxed` dereferences a `Box<Circle>`, which is no `Arc` to hand a clone of over; hold `Arc<..>` in a `#[dispatch(deref, clone)]` variant, or implement the method by hand"
        );
        assert_eq!(
            sentence(shapes(), "Held", arc()),
            "`spawn` takes `self: Arc<Self>`, and `Held` holds a plain `Arc<Circle>`; add `#[dispatch(deref, clone)]` to `Held`, or implement the method by hand"
        );
        assert_eq!(
            sentence(shapes(), "Plain", arc()),
            "`spawn` takes `self: Arc<Self>`, and `Plain` holds a plain `Circle`; hold `Arc<Circle>` in a `#[dispatch(deref, clone)]` variant, or implement the method by hand"
        );
        assert_eq!(
            sentence(shapes(), "Routed", arc()),
            "`spawn` takes `self: Arc<Self>`, and `Routed` holds a plain `Holder`; hold `Arc<Holder>` in a `#[dispatch(deref, clone)]` variant, or implement the method by hand",
            "a route that ends in a deref goes through no pointer the payload is"
        );
        let through: crate::subject::Subject = parse_quote! {
            enum Any {
                #[dispatch(via = *.inner)]
                Through(Arc<Holder>),
                #[dispatch(via = *.get())]
                Got(Rc<Holder>),
            }
        };
        assert_eq!(
            sentence(through.clone(), "Through", arc()),
            "`spawn` takes `self: Arc<Self>`, and the route `*.inner` of `Through` goes on past its `Arc<Holder>`, the pointer that would be handed over; reach the target with `deref` alone, `#[dispatch(deref, clone)]`, or implement the method by hand",
            "the pointer is there, and the route goes past it"
        );
        assert_eq!(
            sentence(through.clone(), "Got", Refusal::NoPointerToClone(SharedPointer::Rc)),
            "`spawn` takes `self: Rc<Self>`, and the route `*.get()` of `Got` goes on past its `Rc<Holder>`, the pointer that would be handed over; reach the target with `deref` alone, `#[dispatch(deref, clone)]`, or implement the method by hand",
            "a route ending in a method call goes past it as well"
        );
        assert_eq!(
            sentence(through, "Got", arc()),
            "`spawn` takes `self: Arc<Self>`, and `Got` dereferences an `Rc<Holder>`, which is no `Arc` to hand a clone of over; hold `Arc<..>` in a `#[dispatch(deref, clone)]` variant, or implement the method by hand",
            "a pointer of another kind is no pointer to hand over, wherever the route goes"
        );
        let field: crate::subject::Subject = parse_quote! {
            struct Wrapper {
                #[dispatch(deref)]
                inner: Arc<Circle>,
            }
        };
        assert_eq!(
            sentence(field, "inner", arc()),
            "`spawn` takes `self: Arc<Self>`, and `Wrapper` dereferences an `Arc<Circle>`, which is handed over only as a clone, one more reference count a call; say so with `#[dispatch(deref, clone)]` on the field, or implement the method by hand"
        );
    }

    #[test]
    fn a_mutable_borrow_through_a_method_route_names_the_route_it_takes() {
        let subject: crate::subject::Subject = parse_quote! {
            enum Any {
                #[dispatch(via = .base())]
                Module(Account),
            }
        };
        let entries = subject.read().unwrap();
        let target = entries.targets().into_iter().next().unwrap();
        let method: Ident = parse_quote!(grow);
        let error = Refusal::MethodRouteBorrowedMutably(Taken::MutSelf).error(
            &method,
            &target,
            subject.ident(),
            way_out(true, false),
        );
        assert_eq!(
            error.to_string(),
            "`grow` takes `&mut self`, and the route `.base()` of `Module` ends in a method call, which may not lend mutably; give the route a mutable borrow takes, `via_mut = ..`, or implement the method by hand"
        );
    }

    #[test]
    fn what_a_method_takes_is_spelled_as_its_signature_has_it() {
        let other: Ident = parse_quote!(other);
        assert_eq!(Taken::MutSelf.to_string(), "`&mut self`");
        assert_eq!(Taken::PinnedMutSelf.to_string(), "`self: Pin<&mut Self>`");
        assert_eq!(Taken::MutArgument(&other).to_string(), "`other: &mut Self`");
        assert_eq!(Taken::SelfByValue.to_string(), "`self` by value");
        assert_eq!(Taken::BoxedSelf.to_string(), "`self: Box<Self>`");
        assert_eq!(
            Taken::ArgumentByValue(&other).to_string(),
            "`other` by value"
        );
        assert_eq!(
            MutableBorrow::Takes(Taken::MutSelf).to_string(),
            "takes `&mut self`"
        );
        assert_eq!(MutableBorrow::Returns.to_string(), "returns a `&mut`");
    }
}
