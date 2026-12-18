//! Classifying the shapes of receivers, arguments and return types.
use std::collections::HashSet;

use quote::ToTokens;
use syn::visit::Visit;
use syn::{
    Error, FnArg, GenericArgument, GenericParam, Ident, Pat, PatIdent, Path, PathArguments,
    PathSegment, Receiver, Result, ReturnType, Signature, Type, TypeParamBound, TypePath,
};

use crate::options::TraitOptions;
use crate::refusal::WayOut;
use crate::spelling;

/// Returns the identifier of a bare single-segment path type without
/// arguments, such as a type parameter or a primitive.
pub(crate) fn bare_ident(ty: &Type) -> Option<&Ident> {
    single_segment(ty)
        .filter(|segment| segment.arguments.is_none())
        .map(|segment| &segment.ident)
}

/// What the arms of a method do with the payload's result, as a tree over
/// the return type: nothing, a rewrap of `Self` into the variant, an `Into`
/// of an overridden `Self::X`, those through `.map(..)` and `.map_err(..)`
/// of an `Option` or a `Result`, or element by element through a tuple.
/// `Result<(Self, Self::Error), E>` is a `Map` of a `Tuple` of a `Rewrap`
/// and an `Into`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Conversion {
    /// The payload's result as it is.
    Keep,
    /// `Self`: the payload's result goes back into the variant that produced
    /// it.
    Rewrap,
    /// `Self::X` with `X` overridden: the payload's own type converts with
    /// `Into`.
    Into,
    /// `Option<T>`, or a `Result<T>` with one argument, as `io::Result<T>`:
    /// `.map(..)` of the inner conversion, which has to be a path.
    Map(Box<Conversion>),
    /// `Result<T, E>`: `.map(..)` of the first and `.map_err(..)` of the
    /// second, each a path.
    MapErr(Box<Conversion>, Box<Conversion>),
    /// `(A, B, ..)`: the tuple taken apart, each element converted, and the
    /// tuple built again.
    Tuple(Vec<Conversion>),
}

impl Conversion {
    /// Returns whether a `Self` is rewrapped anywhere in the result, which
    /// a routed target cannot do.
    pub(crate) fn rewraps(&self) -> bool {
        match self {
            Conversion::Keep | Conversion::Into => false,
            Conversion::Rewrap => true,
            Conversion::Map(inner) => inner.rewraps(),
            Conversion::MapErr(value, error) => value.rewraps() || error.rewraps(),
            Conversion::Tuple(items) => items.iter().any(Conversion::rewraps),
        }
    }

    /// Returns the conversion of the value under an `Option` or a `Result`,
    /// for a `with` that lifts the rebuilt value into the wrapper itself.
    pub(crate) fn unwrapped(self) -> Self {
        match self {
            Conversion::Map(inner) | Conversion::MapErr(inner, _) => *inner,
            other => other,
        }
    }

    /// Returns what rewrapping asks of a target: whether a `Self` is
    /// rebuilt around the payload's result as it stands, and whether one
    /// under an `Option` or a `Result` is rebuilt by the path `.map(..)`
    /// takes.
    pub(crate) fn rebuilds(&self) -> Rebuilds {
        match self {
            Conversion::Keep | Conversion::Into => Rebuilds::default(),
            Conversion::Rewrap => Rebuilds {
                whole: true,
                by_path: false,
            },
            Conversion::Map(inner) => Rebuilds {
                whole: false,
                by_path: **inner == Conversion::Rewrap,
            },
            Conversion::MapErr(value, error) => Rebuilds {
                whole: false,
                by_path: **value == Conversion::Rewrap || **error == Conversion::Rewrap,
            },
            Conversion::Tuple(items) => {
                items
                    .iter()
                    .map(Conversion::rebuilds)
                    .fold(Rebuilds::default(), |all, item| Rebuilds {
                        whole: all.whole || item.whole,
                        by_path: all.by_path || item.by_path,
                    })
            }
        }
    }

    /// Returns whether the conversion is a path a `.map(..)` can take:
    /// nothing, the variant's constructor, or `Into::into`.
    fn is_a_path(&self) -> bool {
        matches!(
            self,
            Conversion::Keep | Conversion::Rewrap | Conversion::Into
        )
    }

    /// Folds a tree whose every leaf keeps the value into `Keep`.
    fn simplified(self) -> Self {
        match self {
            Conversion::Map(inner) if *inner == Conversion::Keep => Conversion::Keep,
            Conversion::MapErr(value, error)
                if *value == Conversion::Keep && *error == Conversion::Keep =>
            {
                Conversion::Keep
            }
            Conversion::Tuple(items) if items.iter().all(|item| *item == Conversion::Keep) => {
                Conversion::Keep
            }
            other => other,
        }
    }
}

/// What a conversion that rewraps `Self` asks of the target it rewraps
/// into.
#[derive(Clone, Copy, Default)]
pub(crate) struct Rebuilds {
    /// The subject is built around a value: by the variant's or the
    /// struct's name, or by its braces.
    pub(crate) whole: bool,
    /// The subject is built by a path, which `.map(..)` takes.
    pub(crate) by_path: bool,
}

pub(crate) fn single_segment(ty: &Type) -> Option<&PathSegment> {
    match ty {
        Type::Path(TypePath {
            qself: None, path, ..
        }) if path.segments.len() == 1 => Some(&path.segments[0]),
        _ => None,
    }
}

pub(crate) fn is_self(ty: &Type) -> bool {
    single_segment(ty).is_some_and(|segment| segment.ident == "Self" && segment.arguments.is_none())
}

/// Returns the name of the associated type in a `Self::Name` type.
pub(crate) fn self_assoc(ty: &Type) -> Option<&Ident> {
    match ty {
        Type::Path(TypePath {
            qself: None, path, ..
        }) if path.segments.len() == 2 && path.segments[0].ident == "Self" => {
            Some(&path.segments[1].ident)
        }
        _ => None,
    }
}

pub(crate) fn generic_type_args(segment: &PathSegment) -> Vec<&Type> {
    match &segment.arguments {
        PathArguments::AngleBracketed(arguments) => arguments
            .args
            .iter()
            .filter_map(|argument| match argument {
                GenericArgument::Type(ty) => Some(ty),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

/// Returns the last segment of a path type without a qualified self, so
/// that `Result<Self, E>`, `io::Result<Self>` and `core::option::Option<Self>`
/// are all seen by the name they end in.
pub(crate) fn last_segment(ty: &Type) -> Option<&PathSegment> {
    match ty {
        Type::Path(TypePath {
            qself: None, path, ..
        }) => path.segments.last(),
        _ => None,
    }
}

/// What a payload that points at its target is, by the name its path ends
/// in or by being a reference.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pointer {
    /// A `Box`, the one pointer a value is moved out of by dereferencing.
    Box,
    /// An `Rc`, an `Arc` or a `&T`, which lend what they point at shared
    /// and never exclusively.
    Shared,
    /// Anything else, a `&mut T` included, which is rustc's to judge.
    Other,
}

impl Pointer {
    /// Reads what kind of pointer `payload` is.
    pub(crate) fn of(payload: &Type) -> Self {
        match payload {
            Type::Reference(reference) if reference.mutability.is_none() => Pointer::Shared,
            Type::Reference(_) => Pointer::Other,
            other => match last_segment(other) {
                Some(segment) if segment.ident == "Box" => Pointer::Box,
                Some(segment) if segment.ident == "Rc" || segment.ident == "Arc" => Pointer::Shared,
                _ => Pointer::Other,
            },
        }
    }
}

/// Returns what a pointer type points at: the referent of a reference, or
/// the one type argument of a path, `T` of `Box<T>` or `Rc<T>`.
pub(crate) fn pointee(payload: &Type) -> Option<&Type> {
    match payload {
        Type::Reference(reference) => Some(&*reference.elem),
        other => match last_segment(other).map(generic_type_args) {
            Some(arguments) if arguments.len() == 1 => Some(arguments[0]),
            _ => None,
        },
    }
}

/// How a method spells the future it returns.
#[derive(Clone)]
pub(crate) enum FutureShape {
    /// `impl Future<Output = T>`: every arm's future is a type of its own,
    /// so the `match` sits in one `async move` block.
    Opaque,
    /// `Pin<Box<dyn Future<Output = T> + ..>>`, as `#[async_trait]` writes
    /// it: one type for every arm, forwarded as it is, or, when the output
    /// is converted, awaited in one `async move` block that is boxed and
    /// pinned with the `Box` the signature names, as the attribute itself
    /// writes. The path is the `Box` as written, without its arguments.
    Boxed(Path),
}

/// Returns the `Output` of a returned future and how the future is
/// spelled: `Some((Some(T), shape))` for `impl Future<Output = T>` with any
/// further bounds or for `Pin<Box<dyn Future<Output = T> + ..>>`,
/// `Some((None, shape))` for a future without an `Output` binding, and
/// `None` for any other type.
pub(crate) fn future_output(ty: &Type) -> Option<(Option<&Type>, FutureShape)> {
    let (bounds, shape) = match ty {
        Type::ImplTrait(impl_trait) => (&impl_trait.bounds, FutureShape::Opaque),
        _ => {
            let pin = last_segment(ty).filter(|segment| segment.ident == "Pin")?;
            let pin_arguments = generic_type_args(pin);
            let [boxed] = pin_arguments.as_slice() else {
                return None;
            };
            let boxed: &Type = boxed;
            let box_segment = last_segment(boxed).filter(|segment| segment.ident == "Box")?;
            let box_arguments = generic_type_args(box_segment);
            let [pointee] = box_arguments.as_slice() else {
                return None;
            };
            let Type::TraitObject(object) = *pointee else {
                return None;
            };
            let Type::Path(TypePath { path, .. }) = boxed else {
                return None;
            };
            let mut box_path = path.clone();
            if let Some(last) = box_path.segments.last_mut() {
                last.arguments = PathArguments::None;
            }
            (&object.bounds, FutureShape::Boxed(box_path))
        }
    };
    bounds.iter().find_map(|bound| {
        let TypeParamBound::Trait(bound) = bound else {
            return None;
        };
        let last = bound.path.segments.last()?;
        if last.ident != "Future" {
            return None;
        }
        let PathArguments::AngleBracketed(arguments) = &last.arguments else {
            return Some((None, shape.clone()));
        };
        let output = arguments.args.iter().find_map(|argument| match argument {
            GenericArgument::AssocType(assoc) if assoc.ident == "Output" => Some(&assoc.ty),
            _ => None,
        });
        Some((output, shape.clone()))
    })
}

/// What the classification of a return type depends on besides the type.
pub(crate) struct ReturnSite<'a> {
    /// The method's name, which a sentence about its signature names: the
    /// signature's own tokens may be another crate's, where the sentence
    /// lands on the block's header and nothing else says which method it
    /// means.
    pub(crate) method: &'a Ident,
    /// The subject's name, for the message about a `Self` that cannot be
    /// wrapped back into it.
    pub(crate) subject: &'a Ident,
    /// Whether the subject holds one target, as a struct does, so that the
    /// `match` over it has one arm and an opaque return type is the one
    /// type that arm returns.
    pub(crate) one_target: bool,
    /// The ways out a message offers: an impl by hand on the trait path, a
    /// body on the inherent path.
    pub(crate) way_out: WayOut,
    /// The trait's default a provided method can be left to: the method's
    /// name and the partial impl block that says so, spelled out. A
    /// required method has none, and neither has an inherent method.
    pub(crate) default: Option<(&'a Ident, &'a str)>,
    /// The partial impl block a trait's method is written in, spelled out,
    /// which a sentence about a signature no arm is written for names. An
    /// inherent method has none.
    pub(crate) block: Option<&'a str>,
}

/// Classifies what the arms of a method must do with the payload's result,
/// and whether the method returns a future the arms are awaited inside, in
/// which case the classification applies to the future's `Output`. `options`
/// carries the associated type overrides of a trait; inherent methods have
/// none.
///
/// A `match` with several arms does not return `impl Trait`, since the arms
/// of variants of different types return different opaque types, and the
/// variants that reach one type cannot be told from them; a future is the
/// exception, because one `async` block around the `match` is one future. A boxed future is one
/// type already and is forwarded as it is, unless its `Output` has to be
/// converted, in which case the `async` block, boxed and pinned again, is
/// where the conversion happens. A `match` with one arm returns that arm's
/// type, so a struct forwards any opaque type as it is, a future included,
/// unless its `Output` has to be converted.
pub(crate) fn classify_return(
    output: &ReturnType,
    options: Option<&TraitOptions>,
    site: &ReturnSite,
) -> Result<(Conversion, Option<FutureShape>)> {
    let ReturnType::Type(_, ty) = output else {
        return Ok((Conversion::Keep, None));
    };
    let declared = ty;
    let (ty, future) = match future_output(ty) {
        Some((Some(output), shape)) => (output, Some(shape)),
        // A future without an `Output` has nothing to convert; an opaque
        // one still needs the one `async` block on an enum.
        Some((None, FutureShape::Opaque)) => {
            return Ok((
                Conversion::Keep,
                (!site.one_target).then_some(FutureShape::Opaque),
            ));
        }
        Some((None, FutureShape::Boxed(_))) => return Ok((Conversion::Keep, None)),
        None => (&**ty, None),
    };
    if site.one_target {
        if let Type::ImplTrait(_) = ty {
            return Ok((Conversion::Keep, None));
        }
        let conversion = return_model(ty, options, site)?;
        let awaited = future.filter(|_| conversion != Conversion::Keep);
        return Ok((conversion, awaited));
    }
    // The arms agree where every variant reaches a target of one type, as
    // variants routed to a field of the same type do, and nothing here
    // tells: a field's or a method's type cannot be read off the payload.
    if let Some(opaque) = first_impl_trait(ty) {
        return Err(Error::new_spanned(
            opaque,
            format!("`{}` returns `{}`, and a return-position `impl Trait` is not forwarded by a `match`: the arms of a `match` must return one type, and the attribute cannot tell that the variants' opaque types are one; return a concrete type or a boxed trait object, or `impl Future<Output = T>`, which is awaited like an `async fn`, or {} where every variant reaches one type", site.method, spelling::spelled(declared), site.way_out.of_method()),
        ));
    }
    let conversion = return_model(ty, options, site)?;
    let future = match future {
        Some(FutureShape::Boxed(_)) if conversion == Conversion::Keep => None,
        other => other,
    };
    Ok((conversion, future))
}

/// Returns the first `impl Trait` in `ty`, at any depth: the type itself,
/// or one inside `Result<impl Stream, E>`.
fn first_impl_trait(ty: &Type) -> Option<&Type> {
    struct Finder<'ast>(Option<&'ast Type>);
    impl<'ast> Visit<'ast> for Finder<'ast> {
        fn visit_type(&mut self, ty: &'ast Type) {
            if self.0.is_some() {
                return;
            }
            if let Type::ImplTrait(_) = ty {
                self.0 = Some(ty);
                return;
            }
            syn::visit::visit_type(self, ty);
        }
    }
    let mut finder = Finder(None);
    finder.visit_type(ty);
    finder.0
}

/// Classifies a return type as the conversion its arms apply, and checks
/// that the conversion is one a hand writes without a closure: a path
/// under `.map(..)` and `.map_err(..)`, an `Into` or nothing in a
/// `Result`'s error position, and anything through a tuple. Errors are
/// reported on the whole type, since the message speaks of the return
/// type.
pub(crate) fn return_model(
    ty: &Type,
    options: Option<&TraitOptions>,
    site: &ReturnSite,
) -> Result<Conversion> {
    let conversion = classify(ty, ty, options, site)?;
    check_expressible(&conversion, ty, site)?;
    Ok(conversion)
}

/// Classifies one position of the return type `whole`.
fn classify(
    ty: &Type,
    whole: &Type,
    options: Option<&TraitOptions>,
    site: &ReturnSite,
) -> Result<Conversion> {
    if is_self(ty) {
        return Ok(Conversion::Rewrap);
    }
    if let Some(name) = self_assoc(ty) {
        let overridden = options.is_some_and(|options| options.is_overridden(name));
        return Ok(if overridden {
            Conversion::Into
        } else {
            Conversion::Keep
        });
    }
    if let Some(segment) = last_segment(ty) {
        let arguments = generic_type_args(segment);
        let wrapped = match (segment.ident.to_string().as_str(), arguments.as_slice()) {
            ("Option", [inner]) => Some(Conversion::Map(Box::new(classify(
                inner, whole, options, site,
            )?))),
            // `io::Result<T>`: the alias fixes the error type.
            ("Result", [inner]) => Some(Conversion::Map(Box::new(classify(
                inner, whole, options, site,
            )?))),
            ("Result", [inner, error]) => Some(Conversion::MapErr(
                Box::new(classify(inner, whole, options, site)?),
                Box::new(classify(error, whole, options, site)?),
            )),
            _ => None,
        };
        if let Some(conversion) = wrapped {
            return Ok(conversion.simplified());
        }
    }
    if let Type::Tuple(tuple) = ty {
        let items = tuple
            .elems
            .iter()
            .map(|item| classify(item, whole, options, site))
            .collect::<Result<Vec<_>>>()?;
        return Ok(Conversion::Tuple(items).simplified());
    }
    if mentions_self(ty) {
        return Err(self_limit(whole, site));
    }
    Ok(Conversion::Keep)
}

/// How an arm that is a place, the target itself or a field of it, is
/// handed to what takes it: the method's return, or the lift.
#[derive(Clone, Copy)]
pub(crate) enum PlaceBorrow {
    /// By `&` or `&mut`: what takes the place is a reference.
    Reference(Borrow),
    /// By value: what takes the place is read, and is not a reference.
    Value,
    /// As it stands: what takes the place cannot be read off the return
    /// type, so neither a borrow nor a read is written.
    Unread,
}

/// Returns how an arm that is a place, the target itself or a field of it,
/// is handed over. The declared return type says: a reference borrows the
/// place, and any other type takes it by value. Under `with = Some` or
/// `with = Ok` the place is what the constructor is handed, whose type is
/// the return type's first type argument, read the way the `Self` under an
/// `Option` is, so `-> Option<&T>` borrows the place for `Some`. The two
/// are recognised by the name the lift's path ends in, like `Option` and
/// `Result` in a return type. Any other lift leaves the place unread, as
/// does one of the two over a return type that shows no first argument: a
/// function's parameter cannot be read off the return type, and a lift
/// through a trait, `Option::from` or `Into::into`, takes a field that is
/// itself a reference as it is and would refuse a reference to it. A raw
/// pointer and an opaque type are unread as well: a reference coerces to
/// the first and may implement what the second names, so neither says
/// whether the arm is the reference or the value.
pub(crate) fn place_borrow(output: &ReturnType, lift: Option<&Path>) -> PlaceBorrow {
    let read = |ty: &Type| match ungrouped(ty) {
        Type::Reference(reference) => PlaceBorrow::Reference(Borrow::of(reference)),
        Type::Ptr(_) | Type::ImplTrait(_) => PlaceBorrow::Unread,
        _ => PlaceBorrow::Value,
    };
    let returned = match output {
        ReturnType::Type(_, ty) => Some(ungrouped(ty)),
        ReturnType::Default => None,
    };
    if let Some(reference @ Type::Reference(_)) = returned {
        return read(reference);
    }
    let Some(lift) = lift else {
        // Without a lift the return type itself takes the place, and a
        // method that returns nothing takes a value.
        return returned.map_or(PlaceBorrow::Value, read);
    };
    let constructs = lift
        .segments
        .last()
        .is_some_and(|constructor| constructor.ident == "Some" || constructor.ident == "Ok");
    if !constructs {
        return PlaceBorrow::Unread;
    }
    returned
        .and_then(last_segment)
        .and_then(|segment| generic_type_args(segment).into_iter().next())
        .map_or(PlaceBorrow::Unread, read)
}

/// Returns `ty` without the parentheses, or the invisible group a
/// `macro_rules!` fragment leaves, around it.
fn ungrouped(mut ty: &Type) -> &Type {
    loop {
        ty = match ty {
            Type::Group(group) => &*group.elem,
            Type::Paren(paren) => &*paren.elem,
            _ => return ty,
        };
    }
}

/// The sentence for a `Self` the arms cannot wrap back into the subject. A
/// provided method is offered the trait's default first, which is what a
/// hand leaves a combinator such as `fn buffered(self) -> Buffered<Self>`
/// to: the payload's `Buffered<Payload>` is not the subject's.
fn self_limit(whole: &Type, site: &ReturnSite) -> Error {
    let ReturnSite {
        method,
        subject,
        way_out,
        default,
        ..
    } = site;
    let by_hand = way_out.of_method();
    let returned = spelling::spelled(whole);
    let message = match default {
        Some((_, block_header)) => format!("`{method}` returns `{returned}`, which mentions `Self` where `whichever` cannot wrap the payload's result back into `{subject}`; leave it to the trait's default with `#[dispatch(default)] fn {method}(..);` in a `#[whichever::dispatch] {block_header}` block, return `Self`, `Option<Self>`, `Result<Self, E>` or a tuple of those, spelled with those names, or {by_hand}"),
        None => format!("`{method}` returns `{returned}`, which mentions `Self` where `whichever` cannot wrap the payload's result back into `{subject}`; return `Self`, `Option<Self>`, `Result<Self, E>` or a tuple of those, spelled with those names, or {by_hand}"),
    };
    Error::new_spanned(whole, message)
}

/// Checks that the arms can apply `conversion` without a closure, which a
/// hand would write and the attribute does not: `.map(..)` takes a path,
/// so the value under an `Option` or a `Result` converts as one, and a
/// `Result`'s error converts with `Into` or not at all.
fn check_expressible(conversion: &Conversion, whole: &Type, site: &ReturnSite) -> Result<()> {
    match conversion {
        Conversion::Keep | Conversion::Rewrap | Conversion::Into => Ok(()),
        Conversion::Map(inner) if inner.is_a_path() => Ok(()),
        Conversion::MapErr(value, error)
            if value.is_a_path() && matches!(**error, Conversion::Keep | Conversion::Into) =>
        {
            Ok(())
        }
        Conversion::Tuple(items) => items
            .iter()
            .try_for_each(|item| check_expressible(item, whole, site)),
        _ => Err(self_limit(whole, site)),
    }
}

/// Returns whether `ty` names the implementing type itself anywhere; the
/// `Self` of a projection such as `Self::Item` or `<Self as Trait>::Item`
/// names an associated type instead and does not count.
pub(crate) fn mentions_self(ty: &Type) -> bool {
    let mut finder = SelfFinder(false);
    finder.visit_type(ty);
    finder.0
}

pub(crate) struct SelfFinder(bool);

impl<'ast> Visit<'ast> for SelfFinder {
    fn visit_type_path(&mut self, type_path: &'ast TypePath) {
        if let Some(qself) = &type_path.qself {
            if !is_self(&qself.ty) {
                self.visit_type(&qself.ty);
            }
            self.visit_path(&type_path.path);
            return;
        }
        if type_path.path.segments.len() == 1 && type_path.path.segments[0].ident == "Self" {
            self.0 = true;
        }
        syn::visit::visit_type_path(self, type_path);
    }
}

/// How a reference borrows what it points at.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Borrow {
    Shared,
    Exclusive,
}

impl Borrow {
    /// Reads how `reference` borrows.
    pub(crate) fn of(reference: &syn::TypeReference) -> Self {
        if reference.mutability.is_some() {
            Borrow::Exclusive
        } else {
            Borrow::Shared
        }
    }
}

/// How a method takes its receiver or a `Self` argument: by one of the two
/// borrows, or by value.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    Shared,
    Exclusive,
    Owned,
}

impl Access {
    /// Returns the borrow the value is taken by; nothing for one taken by
    /// value.
    pub(crate) fn borrow(self) -> Option<Borrow> {
        match self {
            Access::Shared => Some(Borrow::Shared),
            Access::Exclusive => Some(Borrow::Exclusive),
            Access::Owned => None,
        }
    }
}

impl From<Borrow> for Access {
    fn from(borrow: Borrow) -> Self {
        match borrow {
            Borrow::Shared => Access::Shared,
            Borrow::Exclusive => Access::Exclusive,
        }
    }
}

pub(crate) enum ArgumentKind {
    Plain,
    SameVariant(Access),
}

/// The receivers a method can be dispatched on.
#[derive(Clone, Copy)]
pub(crate) enum ReceiverKind {
    /// `self`, `&self` and `&mut self`, in the shorthand or the explicit
    /// spelling: the payload is reached by matching on the value.
    Value(Access),
    /// `self: Box<Self>`: the box is moved out of and the payload's own box,
    /// held by a `deref` variant, is handed over.
    Boxed,
    /// `self: Pin<&Self>` and `self: Pin<&mut Self>`: unpinned, matched, and
    /// the payload pinned again, which needs every payload to be `Unpin`.
    Pinned(Borrow),
    /// `self: Rc<Self>` and `self: Arc<Self>`: the subject is matched
    /// through the pointer, and a `deref` target that holds the same kind
    /// of pointer and is marked `clone` hands a clone of its own over, one
    /// reference count a call, which is why it has to be asked for.
    Shared(SharedPointer),
}

/// A pointer that shares what it points at and is handed on by cloning it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SharedPointer {
    /// `Rc`.
    Rc,
    /// `Arc`.
    Arc,
}

impl SharedPointer {
    /// Reads the pointer a path names, by the name it ends in.
    fn named(ident: &Ident) -> Option<Self> {
        if ident == "Rc" {
            return Some(SharedPointer::Rc);
        }
        (ident == "Arc").then_some(SharedPointer::Arc)
    }

    /// Reads what shared pointer `payload` is, when it is one.
    pub(crate) fn of(payload: &Type) -> Option<Self> {
        Self::named(&last_segment(payload)?.ident)
    }

    /// Returns the pointer's name, as a sentence spells it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            SharedPointer::Rc => "Rc",
            SharedPointer::Arc => "Arc",
        }
    }
}

impl ReceiverKind {
    /// Returns how the receiver takes the subject: by one of the two
    /// borrows, plain or pinned, or by value, as `self` and `self:
    /// Box<Self>` do.
    pub(crate) fn access(self) -> Access {
        match self {
            ReceiverKind::Value(access) => access,
            ReceiverKind::Boxed => Access::Owned,
            ReceiverKind::Pinned(borrow) => borrow.into(),
            // The pointer lends the subject shared, and nothing more.
            ReceiverKind::Shared(_) => Access::Shared,
        }
    }

    /// Returns the borrow the receiver takes the subject by, plain or
    /// pinned, so that a pattern over it binds references; nothing for
    /// `self` and `self: Box<Self>`, which are matched by value and bind
    /// the payload itself.
    pub(crate) fn borrow(self) -> Option<Borrow> {
        match self {
            ReceiverKind::Value(access) => access.borrow(),
            ReceiverKind::Boxed => None,
            ReceiverKind::Pinned(borrow) => Some(borrow),
            ReceiverKind::Shared(_) => Some(Borrow::Shared),
        }
    }
}

/// Classifies a receiver: the shorthands by their spelling, and a receiver
/// with a type by that type; nothing for one no arm can be written for,
/// which the caller reports in the words of the method it is reading.
pub(crate) fn classify_receiver(receiver: &Receiver) -> Option<ReceiverKind> {
    match &receiver.kind {
        syn::ReceiverKind::Value => Some(ReceiverKind::Value(Access::Owned)),
        syn::ReceiverKind::Reference(_, _, None) => Some(ReceiverKind::Value(Access::Shared)),
        syn::ReceiverKind::Reference(_, _, Some(_)) => Some(ReceiverKind::Value(Access::Exclusive)),
        syn::ReceiverKind::Typed(_, ty) => typed_receiver(ty),
        // `syn` leaves room for shorthands the language may gain.
        _ => None,
    }
}

/// Returns the tokens of a receiver no arm can be written for, which its
/// sentence is written on: the receiver's type, or the receiver itself.
pub(crate) fn unsupported_receiver(receiver: &Receiver) -> &dyn ToTokens {
    match &receiver.kind {
        syn::ReceiverKind::Typed(_, ty) => &**ty,
        _ => receiver,
    }
}

/// Classifies a receiver written with a type, `self: Box<Self>`, by that
/// type; nothing for a type no arm can be written for.
fn typed_receiver(ty: &Type) -> Option<ReceiverKind> {
    if is_self(ty) {
        return Some(ReceiverKind::Value(Access::Owned));
    }
    if let Type::Reference(reference) = ty {
        if is_self(&reference.elem) {
            return Some(ReceiverKind::Value(Borrow::of(reference).into()));
        }
    }
    let segment = last_segment(ty)?;
    let arguments = generic_type_args(segment);
    let [argument] = arguments.as_slice() else {
        return None;
    };
    if segment.ident == "Box" && is_self(argument) {
        return Some(ReceiverKind::Boxed);
    }
    if let Some(pointer) = SharedPointer::named(&segment.ident) {
        if is_self(argument) {
            return Some(ReceiverKind::Shared(pointer));
        }
    }
    if segment.ident == "Pin" {
        if let Type::Reference(reference) = argument {
            if is_self(&reference.elem) {
                return Some(ReceiverKind::Pinned(Borrow::of(reference)));
            }
        }
    }
    None
}

/// Returns the generic arguments a call of the method has to spell out:
/// every type and const parameter, when at least one of them is named by
/// no argument's type, so that inference could not find it. A hand writes
/// the turbofish only then, and so does the generated call, which writes
/// its punctuation where the rest of the arm is.
pub(crate) fn turbofish(signature: &Signature) -> Option<Vec<Ident>> {
    let mut named = IdentCollector::default();
    for input in &signature.inputs {
        if let FnArg::Typed(pat_type) = input {
            named.visit_type(&pat_type.ty);
        }
    }
    let parameters: Vec<Ident> = signature
        .generics
        .params
        .iter()
        .filter_map(|param| match param {
            GenericParam::Type(param) => Some(param.ident.clone()),
            GenericParam::Const(param) => Some(param.ident.clone()),
            GenericParam::Lifetime(_) => None,
        })
        .collect();
    let inferred = parameters
        .iter()
        .all(|parameter| named.0.contains(&parameter.to_string()));
    if parameters.is_empty() || inferred {
        return None;
    }
    Some(parameters)
}

/// Every identifier a type names: in its paths, their generic arguments,
/// and the expressions of its array lengths.
#[derive(Default)]
struct IdentCollector(HashSet<String>);

impl<'ast> Visit<'ast> for IdentCollector {
    fn visit_ident(&mut self, ident: &'ast Ident) {
        self.0.insert(ident.to_string());
    }
}

/// Returns the identifiers `pattern` binds, in the order it writes them:
/// the one name of a plain parameter, or every name a parameter written
/// as a pattern takes apart.
pub(crate) fn bindings(pattern: &Pat) -> Vec<Ident> {
    let mut bindings = Bindings::default();
    bindings.visit_pat(pattern);
    bindings.0
}

/// The identifiers a pattern binds.
#[derive(Default)]
struct Bindings(Vec<Ident>);

impl<'ast> Visit<'ast> for Bindings {
    fn visit_pat_ident(&mut self, pattern: &'ast PatIdent) {
        self.0.push(pattern.ident.clone());
        if let Some((_, subpattern)) = &pattern.subpat {
            self.visit_pat(subpattern);
        }
    }
}

/// Returns whether a method takes a `Self`, `&Self` or `&mut Self` argument,
/// which the generated `match` looks at beside the receiver.
pub(crate) fn takes_self_argument(signature: &Signature) -> bool {
    signature.inputs.iter().any(|input| match input {
        FnArg::Typed(pat_type) => {
            matches!(
                argument_kind(&pat_type.ty),
                Some(ArgumentKind::SameVariant(_))
            )
        }
        FnArg::Receiver(_) => false,
    })
}

/// Reads an argument's type: `Self`, `&Self` or `&mut Self`, which the
/// `match` looks at beside the receiver, or a type that does not mention
/// `Self`, which is passed on as it is. `None` is a type that mentions
/// `Self` anywhere else, which no arm can match; the caller holds the
/// method's name and says so.
pub(crate) fn argument_kind(ty: &Type) -> Option<ArgumentKind> {
    let (inner, access) = match ty {
        Type::Reference(reference) if reference.mutability.is_some() => {
            (&*reference.elem, Access::Exclusive)
        }
        Type::Reference(reference) => (&*reference.elem, Access::Shared),
        other => (other, Access::Owned),
    };
    if is_self(inner) {
        return Some(ArgumentKind::SameVariant(access));
    }
    if mentions_self(ty) {
        return None;
    }
    Some(ArgumentKind::Plain)
}

#[cfg(test)]
mod tests {
    use quote::{quote, ToTokens};
    use syn::parse_quote;

    use super::*;
    use crate::words::Words;

    /// The site of a trait's required `method` on `subject`, an enum, or
    /// on a struct.
    fn site<'a>(method: &'a Ident, subject: &'a Ident, one_target: bool) -> ReturnSite<'a> {
        ReturnSite {
            method,
            subject,
            one_target,
            way_out: WayOut {
                on_trait: true,
                has_body: false,
                own_arms: false,
                words: Words::Enum,
            },
            default: None,
            block: None,
        }
    }

    fn kind() -> Ident {
        Ident::new("Kind", proc_macro2::Span::call_site())
    }

    /// The method the sentences about a return type name.
    fn buffered() -> Ident {
        Ident::new("buffered", proc_macro2::Span::call_site())
    }

    fn model(ty: Type, options: Option<&TraitOptions>) -> Result<Conversion> {
        return_model(&ty, options, &site(&buffered(), &kind(), false))
    }

    /// A options fixing the associated type `name` on the enum.
    fn overriding(name: &str) -> TraitOptions {
        syn::parse_str(&format!("{name} = Fixed")).expect("valid options")
    }

    #[test]
    fn wrappers_are_recognised_by_their_last_segment() {
        assert_eq!(model(parse_quote!(u32), None).unwrap(), Conversion::Keep);
        assert_eq!(model(parse_quote!(Self), None).unwrap(), Conversion::Rewrap);
        assert_eq!(
            model(parse_quote!(io::Result<Self>), None).unwrap(),
            Conversion::Map(Box::new(Conversion::Rewrap))
        );
        assert_eq!(
            model(parse_quote!(::core::option::Option<Self>), None).unwrap(),
            Conversion::Map(Box::new(Conversion::Rewrap))
        );
        assert_eq!(
            model(parse_quote!(Option<u32>), None).unwrap(),
            Conversion::Keep,
            "a wrapper around nothing to convert is nothing to convert"
        );
    }

    #[test]
    fn an_overridden_associated_type_converts_in_every_position() {
        let options = overriding("Error");
        let options = Some(&options);
        assert_eq!(
            model(parse_quote!(Self::Error), options).unwrap(),
            Conversion::Into
        );
        assert_eq!(
            model(parse_quote!(Option<Self::Error>), options).unwrap(),
            Conversion::Map(Box::new(Conversion::Into))
        );
        assert_eq!(
            model(parse_quote!(Result<Self, Self::Error>), options).unwrap(),
            Conversion::MapErr(Box::new(Conversion::Rewrap), Box::new(Conversion::Into))
        );
        assert_eq!(
            model(parse_quote!(Self::Other), options).unwrap(),
            Conversion::Keep
        );
    }

    #[test]
    fn a_tuple_converts_element_by_element() {
        let options = overriding("Out");
        assert_eq!(
            model(parse_quote!((Self, u32)), None).unwrap(),
            Conversion::Tuple(vec![Conversion::Rewrap, Conversion::Keep])
        );
        assert_eq!(
            model(parse_quote!((Self::Out, Option<Self>)), Some(&options)).unwrap(),
            Conversion::Tuple(vec![
                Conversion::Into,
                Conversion::Map(Box::new(Conversion::Rewrap))
            ])
        );
        assert_eq!(
            model(parse_quote!((u32, bool)), None).unwrap(),
            Conversion::Keep
        );
        assert!(
            model(parse_quote!(Option<(Self, u32)>), None).is_err(),
            "a tuple under a wrapper needs a closure"
        );
    }

    #[test]
    fn self_anywhere_else_is_a_limit() {
        assert!(model(parse_quote!(Vec<Self>), None).is_err());
        assert!(model(parse_quote!(Result<u32, Self>), None).is_err());
        assert!(model(parse_quote!(Option<Option<Self>>), None).is_err());
    }

    #[test]
    fn receivers_are_classified_by_their_spelling_or_type() {
        let receiver = |receiver: Receiver| classify_receiver(&receiver).ok_or(());
        assert!(matches!(
            receiver(parse_quote!(&self)),
            Ok(ReceiverKind::Value(Access::Shared))
        ));
        assert!(matches!(
            receiver(parse_quote!(&mut self)),
            Ok(ReceiverKind::Value(Access::Exclusive))
        ));
        assert!(matches!(
            receiver(parse_quote!(self)),
            Ok(ReceiverKind::Value(Access::Owned))
        ));
        assert!(matches!(
            receiver(parse_quote!(mut self)),
            Ok(ReceiverKind::Value(Access::Owned))
        ));
        assert!(matches!(
            receiver(parse_quote!(&'a self)),
            Ok(ReceiverKind::Value(Access::Shared))
        ));
        assert!(matches!(
            receiver(parse_quote!(&'a mut self)),
            Ok(ReceiverKind::Value(Access::Exclusive))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: Self)),
            Ok(ReceiverKind::Value(Access::Owned))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: &Self)),
            Ok(ReceiverKind::Value(Access::Shared))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: &mut Self)),
            Ok(ReceiverKind::Value(Access::Exclusive))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: &'a mut Self)),
            Ok(ReceiverKind::Value(Access::Exclusive))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: Box<Self>)),
            Ok(ReceiverKind::Boxed)
        ));
        assert!(matches!(
            receiver(parse_quote!(mut self: Box<Self>)),
            Ok(ReceiverKind::Boxed)
        ));
        assert!(matches!(
            receiver(parse_quote!(self: Pin<&mut Self>)),
            Ok(ReceiverKind::Pinned(Borrow::Exclusive))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: Pin<&Self>)),
            Ok(ReceiverKind::Pinned(Borrow::Shared))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: Rc<Self>)),
            Ok(ReceiverKind::Shared(SharedPointer::Rc))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: Arc<Self>)),
            Ok(ReceiverKind::Shared(SharedPointer::Arc))
        ));
        assert!(receiver(parse_quote!(self: &Rc<Self>)).is_err());
        assert!(receiver(parse_quote!(self: Pin<Box<Self>>)).is_err());
    }

    #[test]
    fn a_shared_receiver_is_read_by_the_name_its_pointer_ends_in() {
        let receiver = |receiver: Receiver| classify_receiver(&receiver);
        assert!(matches!(
            receiver(parse_quote!(self: std::rc::Rc<Self>)),
            Some(ReceiverKind::Shared(SharedPointer::Rc))
        ));
        assert!(matches!(
            receiver(parse_quote!(self: ::std::sync::Arc<Self>)),
            Some(ReceiverKind::Shared(SharedPointer::Arc))
        ));
        assert!(matches!(
            receiver(parse_quote!(mut self: Arc<Self>)),
            Some(ReceiverKind::Shared(SharedPointer::Arc))
        ));
        assert!(
            receiver(parse_quote!(self: Arc<Circle>)).is_none(),
            "a pointer to another type is no receiver of the subject"
        );
        assert!(
            receiver(parse_quote!(self: Arc<Self, Global>)).is_none(),
            "a pointer with an allocator is not read"
        );
        assert!(receiver(parse_quote!(self: Weak<Self>)).is_none());
        assert!(receiver(parse_quote!(self: Pin<Arc<Self>>)).is_none());
        assert!(receiver(parse_quote!(self: Arc<&Self>)).is_none());
    }

    #[test]
    fn a_shared_receiver_lends_the_subject_shared() {
        for pointer in [SharedPointer::Rc, SharedPointer::Arc] {
            assert!(ReceiverKind::Shared(pointer).access() == Access::Shared);
            assert!(ReceiverKind::Shared(pointer).borrow() == Some(Borrow::Shared));
        }
    }

    #[test]
    fn the_receivers_sentence_is_on_its_type_or_on_the_receiver() {
        let spelled = |receiver: Receiver| {
            unsupported_receiver(&receiver)
                .to_token_stream()
                .to_string()
        };
        let ty = |ty: Type| ty.to_token_stream().to_string();
        assert_eq!(
            spelled(parse_quote!(self: Pin<Box<Self>>)),
            ty(parse_quote!(Pin<Box<Self>>))
        );
        assert_eq!(
            spelled(parse_quote!(self: Weak<Self>)),
            ty(parse_quote!(Weak<Self>))
        );
    }

    #[test]
    fn a_shared_pointer_is_read_by_the_name_its_path_ends_in() {
        let of = |ty: Type| SharedPointer::of(&ty);
        assert!(of(parse_quote!(Rc<Circle>)) == Some(SharedPointer::Rc));
        assert!(of(parse_quote!(std::rc::Rc<dyn Shape>)) == Some(SharedPointer::Rc));
        assert!(of(parse_quote!(Arc<Circle>)) == Some(SharedPointer::Arc));
        assert!(of(parse_quote!(::std::sync::Arc<dyn Shape + Send>)) == Some(SharedPointer::Arc));
        assert!(of(parse_quote!(Box<Circle>)).is_none());
        assert!(
            of(parse_quote!(&'a Circle)).is_none(),
            "a reference shares what it points at, and cloning it hands over no pointer"
        );
        assert!(of(parse_quote!(Weak<Circle>)).is_none());
        assert!(of(parse_quote!(Circle)).is_none());
        assert_eq!(SharedPointer::Rc.name(), "Rc");
        assert_eq!(SharedPointer::Arc.name(), "Arc");
    }

    #[test]
    fn self_arguments_are_told_from_the_rest() {
        assert!(matches!(
            argument_kind(&parse_quote!(&Self)),
            Some(ArgumentKind::SameVariant(Access::Shared))
        ));
        assert!(matches!(
            argument_kind(&parse_quote!(&mut Self)),
            Some(ArgumentKind::SameVariant(Access::Exclusive))
        ));
        assert!(matches!(
            argument_kind(&parse_quote!(Self)),
            Some(ArgumentKind::SameVariant(Access::Owned))
        ));
        assert!(matches!(
            argument_kind(&parse_quote!(u32)),
            Some(ArgumentKind::Plain)
        ));
        assert!(argument_kind(&parse_quote!(Option<&Self>)).is_none());
    }

    #[test]
    fn futures_are_awaited_and_other_opaque_returns_are_limits() {
        let kind = kind();
        let returns =
            |output: ReturnType| classify_return(&output, None, &site(&buffered(), &kind, false));
        let (model, future) = returns(parse_quote!(-> impl Future<Output = Self> + Send)).unwrap();
        assert!(matches!(future, Some(FutureShape::Opaque)));
        assert_eq!(model, Conversion::Rewrap);
        let (model, future) = returns(parse_quote!(-> impl Future)).unwrap();
        assert!(matches!(future, Some(FutureShape::Opaque)));
        assert_eq!(model, Conversion::Keep);
        assert!(returns(parse_quote!(-> impl Iterator<Item = u32>)).is_err());
        assert!(
            returns(parse_quote!(-> Result<impl Iterator<Item = u32>, E>)).is_err(),
            "an opaque type is found at any depth"
        );
        let (_, future) = returns(parse_quote!()).unwrap();
        assert!(future.is_none());
    }

    #[test]
    fn a_boxed_future_is_awaited_only_to_convert_its_output() {
        let kind = kind();
        let options = overriding("Error");
        let returns = |output: ReturnType| {
            classify_return(&output, Some(&options), &site(&buffered(), &kind, false)).unwrap()
        };
        let (model, future) = returns(parse_quote!(
            -> ::core::pin::Pin<Box<dyn ::core::future::Future<Output = u32> + Send + 'async_trait>>
        ));
        assert_eq!(model, Conversion::Keep);
        assert!(
            future.is_none(),
            "one type for every arm, forwarded as it is"
        );
        let (model, future) = returns(parse_quote!(
            -> Pin<alloc::boxed::Box<dyn Future<Output = Result<u32, Self::Error>> + Send + 'a>>
        ));
        assert_eq!(
            model,
            Conversion::MapErr(Box::new(Conversion::Keep), Box::new(Conversion::Into))
        );
        let Some(FutureShape::Boxed(path)) = future else {
            panic!("a converted output is awaited in a boxed block");
        };
        assert_eq!(
            path.to_token_stream().to_string().replace(' ', ""),
            "alloc::boxed::Box"
        );
        let (_, future) = returns(parse_quote!(-> Pin<Box<dyn Iterator<Item = u32>>>));
        assert!(future.is_none(), "a boxed trait object that is no future");
    }

    #[test]
    fn one_target_forwards_an_opaque_return_as_it_is() {
        let kind = kind();
        let returns = |output: ReturnType| {
            classify_return(&output, None, &site(&buffered(), &kind, true)).unwrap()
        };
        let (model, future) = returns(parse_quote!(-> impl Iterator<Item = u32>));
        assert!(model == Conversion::Keep && future.is_none());
        let (model, future) = returns(parse_quote!(-> impl Future<Output = u32> + Send));
        assert!(
            model == Conversion::Keep && future.is_none(),
            "a future whose output needs nothing is forwarded without an `async` block"
        );
        let (model, future) = returns(parse_quote!(-> impl Future<Output = Self>));
        assert!(
            matches!(future, Some(FutureShape::Opaque)),
            "a future whose output is rewrapped is awaited in an `async` block"
        );
        assert_eq!(model, Conversion::Rewrap);
    }

    #[test]
    fn the_self_limit_names_the_subject_and_the_way_out() {
        let error = model(parse_quote!(Vec<Self>), None)
            .unwrap_err()
            .to_string();
        assert!(error.contains("back into `Kind`"), "{error}");
        assert!(
            error.ends_with("or implement the method by hand"),
            "{error}"
        );
    }

    #[test]
    fn the_self_limit_offers_a_provided_method_the_default() {
        let kind = kind();
        let method = buffered();
        let output: Type = parse_quote!(Buffered<Self>);
        let provided = ReturnSite {
            default: Some((&method, "impl Source for Kind")),
            block: Some("impl Source for Kind"),
            ..site(&method, &kind, false)
        };
        assert_eq!(
            return_model(&output, None, &provided)
                .unwrap_err()
                .to_string(),
            "`buffered` returns `Buffered<Self>`, which mentions `Self` where `whichever` cannot wrap the payload's result back into `Kind`; leave it to the trait's default with `#[dispatch(default)] fn buffered(..);` in a `#[whichever::dispatch] impl Source for Kind` block, return `Self`, `Option<Self>`, `Result<Self, E>` or a tuple of those, spelled with those names, or implement the method by hand"
        );
        assert_eq!(
            return_model(&output, None, &site(&method, &kind, false))
                .unwrap_err()
                .to_string(),
            "`buffered` returns `Buffered<Self>`, which mentions `Self` where `whichever` cannot wrap the payload's result back into `Kind`; return `Self`, `Option<Self>`, `Result<Self, E>` or a tuple of those, spelled with those names, or implement the method by hand",
            "a required method is offered no default"
        );
    }

    #[test]
    fn the_self_limit_names_the_whole_return_type() {
        let error = model(parse_quote!(Option<(Self, Vec<Self>)>), None)
            .unwrap_err()
            .to_string();
        assert!(
            error.starts_with(
                "`buffered` returns `Option<(Self, Vec<Self>)>`, which mentions `Self`"
            ),
            "{error}"
        );
    }

    #[test]
    fn an_opaque_return_type_is_named_with_its_method_and_declared_type() {
        let kind = kind();
        let method = buffered();
        let refused =
            |output: ReturnType| match classify_return(&output, None, &site(&method, &kind, false))
            {
                Ok(_) => panic!("expected an error"),
                Err(error) => error.to_string(),
            };
        let rest = "and a return-position `impl Trait` is not forwarded by a `match`: the arms of a `match` must return one type, and the attribute cannot tell that the variants' opaque types are one; return a concrete type or a boxed trait object, or `impl Future<Output = T>`, which is awaited like an `async fn`, or implement the method by hand where every variant reaches one type";
        assert_eq!(
            refused(parse_quote!(-> impl Iterator<Item = u32>)),
            format!("`buffered` returns `impl Iterator<Item = u32>`, {rest}")
        );
        assert_eq!(
            refused(parse_quote!(-> Result<impl Iterator<Item = u32>, E>)),
            format!("`buffered` returns `Result<impl Iterator<Item = u32>, E>`, {rest}"),
            "the type is named as declared, not the opaque part alone"
        );
        assert_eq!(
            refused(parse_quote!(-> impl Future<Output = impl Iterator<Item = u32>>)),
            format!("`buffered` returns `impl Future<Output = impl Iterator<Item = u32>>`, {rest}"),
            "a future is named whole, not by its output"
        );
    }

    /// The way a place is handed over under `lift`, spelled `"&"`, `"&mut"`,
    /// `"by value"` or `"unread"`.
    fn borrow(output: ReturnType, lift: Option<&Path>) -> &'static str {
        match place_borrow(&output, lift) {
            PlaceBorrow::Reference(Borrow::Shared) => "&",
            PlaceBorrow::Reference(Borrow::Exclusive) => "&mut",
            PlaceBorrow::Value => "by value",
            PlaceBorrow::Unread => "unread",
        }
    }

    /// The lifts that read the return type's first argument: `Some` and
    /// `Ok`, however their path is spelled.
    fn constructors() -> [Path; 4] {
        [
            parse_quote!(Some),
            parse_quote!(Ok),
            parse_quote!(Option::Some),
            parse_quote!(::core::result::Result::Ok),
        ]
    }

    /// Lifts that do not: a trait's function, a tuple struct's constructor
    /// and the variant for the other side.
    fn other_lifts() -> [Path; 4] {
        [
            parse_quote!(Option::from),
            parse_quote!(Into::into),
            parse_quote!(Wrapper),
            parse_quote!(Err),
        ]
    }

    /// No lift, then every lift above.
    fn every_lift() -> Vec<Option<Path>> {
        let lifts = constructors().into_iter().chain(other_lifts());
        core::iter::once(None).chain(lifts.map(Some)).collect()
    }

    #[test]
    fn a_reference_return_borrows_the_place_under_any_lift_or_none() {
        for lift in every_lift() {
            let lift = lift.as_ref();
            assert_eq!(borrow(parse_quote!(-> &T), lift), "&");
            assert_eq!(borrow(parse_quote!(-> &'a T), lift), "&");
            assert_eq!(borrow(parse_quote!(-> &mut T), lift), "&mut");
            assert_eq!(borrow(parse_quote!(-> &'a mut T), lift), "&mut");
        }
    }

    #[test]
    fn a_reference_as_the_first_argument_borrows_under_some_or_ok() {
        for lift in constructors() {
            let lift = Some(&lift);
            assert_eq!(borrow(parse_quote!(-> Option<&T>), lift), "&");
            assert_eq!(borrow(parse_quote!(-> Option<&mut T>), lift), "&mut");
            assert_eq!(
                borrow(parse_quote!(-> ::core::option::Option<&dyn Named>), lift),
                "&"
            );
            assert_eq!(borrow(parse_quote!(-> Result<&T, E>), lift), "&");
        }
    }

    #[test]
    fn a_value_as_the_first_argument_is_read_under_some_or_ok() {
        for lift in constructors() {
            let lift = Some(&lift);
            assert_eq!(borrow(parse_quote!(-> Option<T>), lift), "by value");
            assert_eq!(
                borrow(parse_quote!(-> ::core::option::Option<T>), lift),
                "by value"
            );
            assert_eq!(
                borrow(parse_quote!(-> Result<T, &E>), lift),
                "by value",
                "only the first argument is what the lift is handed"
            );
        }
    }

    #[test]
    fn without_a_lift_a_return_that_is_not_a_reference_is_read() {
        assert_eq!(borrow(parse_quote!(-> T), None), "by value");
        assert_eq!(borrow(parse_quote!(-> Option<T>), None), "by value");
        assert_eq!(
            borrow(parse_quote!(-> Option<&T>), None),
            "by value",
            "without a lift the return type itself is what the arm is"
        );
        assert_eq!(borrow(parse_quote!(-> Result<&T, E>), None), "by value");
        assert_eq!(borrow(ReturnType::Default, None), "by value");
    }

    #[test]
    fn any_other_lift_leaves_a_return_that_is_not_a_reference_unread() {
        for lift in other_lifts() {
            let lift = Some(&lift);
            assert_eq!(borrow(parse_quote!(-> T), lift), "unread");
            assert_eq!(borrow(parse_quote!(-> Option<T>), lift), "unread");
            assert_eq!(borrow(parse_quote!(-> Option<&T>), lift), "unread");
            assert_eq!(borrow(parse_quote!(-> Option<&mut T>), lift), "unread");
            assert_eq!(borrow(parse_quote!(-> Result<&T, E>), lift), "unread");
            assert_eq!(borrow(parse_quote!(-> Wrapper<&T>), lift), "unread");
            assert_eq!(borrow(ReturnType::Default, lift), "unread");
        }
    }

    #[test]
    fn some_or_ok_over_a_return_with_no_type_argument_is_unread() {
        for lift in constructors() {
            let lift = Some(&lift);
            assert_eq!(
                borrow(parse_quote!(-> Maybe<'a>), lift),
                "unread",
                "an alias that hides its first argument cannot be read"
            );
            assert_eq!(borrow(parse_quote!(-> Maybe), lift), "unread");
            assert_eq!(borrow(ReturnType::Default, lift), "unread");
        }
    }

    #[test]
    fn a_raw_pointer_or_an_opaque_return_is_unread_under_any_lift_or_none() {
        for lift in every_lift() {
            let lift = lift.as_ref();
            assert_eq!(borrow(parse_quote!(-> *const T), lift), "unread");
            assert_eq!(borrow(parse_quote!(-> *mut T), lift), "unread");
            assert_eq!(borrow(parse_quote!(-> impl Display + '_), lift), "unread");
        }
    }

    #[test]
    fn a_raw_pointer_or_an_opaque_first_argument_is_unread_under_some_or_ok() {
        for lift in constructors() {
            let lift = Some(&lift);
            assert_eq!(borrow(parse_quote!(-> Option<*const T>), lift), "unread");
            assert_eq!(borrow(parse_quote!(-> Option<*mut T>), lift), "unread");
            assert_eq!(
                borrow(parse_quote!(-> Option<impl Display>), lift),
                "unread"
            );
            assert_eq!(
                borrow(parse_quote!(-> Result<impl Display + '_, E>), lift),
                "unread"
            );
        }
    }

    #[test]
    fn parentheses_around_a_type_are_looked_through() {
        for lift in every_lift() {
            let lift = lift.as_ref();
            assert_eq!(borrow(parse_quote!(-> (&T)), lift), "&");
            assert_eq!(borrow(parse_quote!(-> (&mut T)), lift), "&mut");
            assert_eq!(borrow(parse_quote!(-> ((&T))), lift), "&");
        }
        assert_eq!(borrow(parse_quote!(-> (T)), None), "by value");
        for lift in constructors() {
            let lift = Some(&lift);
            assert_eq!(borrow(parse_quote!(-> Option<(&T)>), lift), "&");
            assert_eq!(borrow(parse_quote!(-> Option<(&mut T)>), lift), "&mut");
            assert_eq!(borrow(parse_quote!(-> Option<(T)>), lift), "by value");
            assert_eq!(
                borrow(parse_quote!(-> (Option<&T>)), lift),
                "&",
                "the return type is looked through before its first argument is read"
            );
        }
    }

    #[test]
    fn an_invisible_group_around_a_type_is_looked_through() {
        let grouped = |elem: Type| {
            let group = Type::Group(syn::TypeGroup {
                attrs: Default::default(),
                group_token: Default::default(),
                elem: Box::new(elem),
            });
            ReturnType::Type(Default::default(), Box::new(group))
        };
        for lift in every_lift() {
            let lift = lift.as_ref();
            assert_eq!(borrow(grouped(parse_quote!(&T)), lift), "&");
            assert_eq!(borrow(grouped(parse_quote!(&mut T)), lift), "&mut");
            assert_eq!(borrow(grouped(parse_quote!(*const T)), lift), "unread");
        }
        assert_eq!(borrow(grouped(parse_quote!(T)), None), "by value");
        for lift in constructors() {
            let lift = Some(&lift);
            assert_eq!(
                borrow(grouped(parse_quote!(Option<&T>)), lift),
                "&",
                "a group around the whole return type"
            );
            assert_eq!(borrow(grouped(parse_quote!(Option<T>)), lift), "by value");
        }
    }

    #[test]
    fn a_turbofish_is_written_only_when_no_argument_fixes_a_parameter() {
        let spelled = |signature: Signature| {
            turbofish(&signature).map(|parameters| quote!(::<#(#parameters),*>).to_string())
        };
        assert_eq!(
            spelled(parse_quote!(fn parse<T: FromStr>(&self) -> Option<T>)),
            Some(quote!(::<T>).to_string())
        );
        assert_eq!(
            spelled(parse_quote!(fn apply<F: Fn(u32) -> u32>(&self, f: F) -> u32)),
            None
        );
        assert_eq!(
            spelled(parse_quote!(fn zeros<const N: usize>(&self) -> [u8; N])),
            Some(quote!(::<N>).to_string())
        );
        assert_eq!(
            spelled(parse_quote!(fn pick<'a, T>(&'a self, from: &'a [T]) -> &'a T)),
            None
        );
        assert_eq!(
            spelled(parse_quote!(fn both<T, U>(&self, t: T) -> U)),
            Some(quote!(::<T, U>).to_string())
        );
    }

    #[test]
    fn a_pointer_is_read_by_the_name_its_path_ends_in_or_by_being_a_reference() {
        let of = |ty: Type| Pointer::of(&ty);
        assert!(of(parse_quote!(Box<Circle>)) == Pointer::Box);
        assert!(of(parse_quote!(std::boxed::Box<dyn Shape>)) == Pointer::Box);
        assert!(of(parse_quote!(Rc<Circle>)) == Pointer::Shared);
        assert!(of(parse_quote!(std::sync::Arc<Circle>)) == Pointer::Shared);
        assert!(of(parse_quote!(&'a Circle)) == Pointer::Shared);
        assert!(
            of(parse_quote!(&'a mut Circle)) == Pointer::Other,
            "a `&mut` is rustc's to judge"
        );
        assert!(of(parse_quote!(Circle)) == Pointer::Other);
    }

    #[test]
    fn a_pointer_points_at_its_referent_or_its_one_type_argument() {
        let pointee_of = |ty: Type| pointee(&ty).map(|ty| ty.to_token_stream().to_string());
        let spelled = |ty: Type| Some(ty.to_token_stream().to_string());
        assert_eq!(
            pointee_of(parse_quote!(&'a Circle)),
            spelled(parse_quote!(Circle))
        );
        assert_eq!(
            pointee_of(parse_quote!(Box<dyn Shape>)),
            spelled(parse_quote!(dyn Shape))
        );
        assert_eq!(
            pointee_of(parse_quote!(Rc<'a, Circle>)),
            spelled(parse_quote!(Circle)),
            "a lifetime is no type argument"
        );
        assert_eq!(pointee_of(parse_quote!(Circle)), None);
        assert_eq!(pointee_of(parse_quote!(HashMap<K, V>)), None);
    }

    #[test]
    fn a_rewrap_is_rebuilt_whole_or_by_the_path_a_map_takes() {
        let rebuilds = |conversion: Conversion| {
            let rebuilds = conversion.rebuilds();
            (rebuilds.whole, rebuilds.by_path)
        };
        let rewrap = || Box::new(Conversion::Rewrap);
        assert_eq!(rebuilds(Conversion::Keep), (false, false));
        assert_eq!(rebuilds(Conversion::Into), (false, false));
        assert_eq!(rebuilds(Conversion::Rewrap), (true, false));
        assert_eq!(rebuilds(Conversion::Map(rewrap())), (false, true));
        assert_eq!(
            rebuilds(Conversion::Map(Box::new(Conversion::Into))),
            (false, false)
        );
        assert_eq!(
            rebuilds(Conversion::MapErr(Box::new(Conversion::Keep), rewrap())),
            (false, true),
            "a `Self` in the error is mapped with a path too"
        );
        assert_eq!(
            rebuilds(Conversion::Tuple(vec![
                Conversion::Rewrap,
                Conversion::Map(rewrap())
            ])),
            (true, true)
        );
    }

    #[test]
    fn a_receiver_borrows_as_it_is_written_plain_or_pinned() {
        assert!(Access::Shared.borrow() == Some(Borrow::Shared));
        assert!(Access::Exclusive.borrow() == Some(Borrow::Exclusive));
        assert!(Access::Owned.borrow().is_none());
        assert!(ReceiverKind::Value(Access::Shared).borrow() == Some(Borrow::Shared));
        assert!(ReceiverKind::Value(Access::Exclusive).borrow() == Some(Borrow::Exclusive));
        assert!(ReceiverKind::Value(Access::Owned).borrow().is_none());
        assert!(
            ReceiverKind::Boxed.borrow().is_none(),
            "`self: Box<Self>` is matched by value"
        );
        assert!(ReceiverKind::Pinned(Borrow::Shared).borrow() == Some(Borrow::Shared));
        assert!(ReceiverKind::Pinned(Borrow::Exclusive).borrow() == Some(Borrow::Exclusive));
    }

    #[test]
    fn a_pattern_binds_its_names_in_the_order_it_writes_them() {
        let bound = |pattern: Pat| -> Vec<String> {
            bindings(&pattern).iter().map(Ident::to_string).collect()
        };
        assert_eq!(bound(parse_quote!(operands)), ["operands"]);
        assert_eq!(bound(parse_quote!(mut operands)), ["operands"]);
        assert_eq!(bound(parse_quote!((scale, bias))), ["scale", "bias"]);
        assert_eq!(
            bound(parse_quote!(Point { x, y: height, .. })),
            ["x", "height"],
            "a shorthand field binds its own name, and a written one the name after the colon"
        );
        assert_eq!(
            bound(parse_quote!(whole @ (first, second))),
            ["whole", "first", "second"],
            "the name before `@` comes first, then the names after it"
        );
        assert_eq!(bound(parse_quote!([head, ref tail @ ..])), ["head", "tail"]);
        assert!(bound(parse_quote!(_)).is_empty());
        assert!(bound(parse_quote!((_, _))).is_empty());
        assert_eq!(bound(parse_quote!(&(a, ref b))), ["a", "b"]);
        assert_eq!(bound(parse_quote!(&mut value)), ["value"]);
    }
}
