//! The forwarding engine: how one method of a subject becomes a `match`
//! with one arm per target.
//!
//! A trait method and an inherent method differ in what each arm calls, in
//! which targets take part and in what the remaining arms do, and agree on
//! the rest: how the receiver is reached, how the arguments are bound, what
//! an arm does with the payload's result, and how the `match` becomes a
//! body. What differs is the method's [`Origin`], which `implement.rs` and
//! `block.rs` name; everything else follows from it in [`forward`]: a
//! [`MethodPlan`] read off the signature, an arm per target, written in
//! `arm.rs`, and the [`Forwarding`] that renders them.
//!
//! Tokens the engine writes carry a `Site`, the subject's or the method's
//! own span: a proc macro's call site, inside the carrier's expansion, is
//! the trait's attribute, which may be in another crate. No module that
//! writes generated code uses a bare `quote!`; a unit test of the crate
//! reads the sources and says so.
use proc_macro2::{Delimiter, Group, Span, TokenStream as TokenStream2, TokenTree};
use quote::{quote_spanned, ToTokens};
use syn::spanned::Spanned;
use syn::{
    parse_quote_spanned, Block, Error, Expr, FnArg, Ident, Pat, PatIdent, PatType, Path, Receiver,
    Result, ReturnType, Signature, Token,
};

use crate::arm::{convert, hygienic, Arm, ArmContext, ArmKind, Declared};
use crate::options::{closest, listed, Call, ForwardingOptions, TraitOptions};
use crate::refusal::{Refusal, WayOut};
use crate::selection::{check_body, select_targets};
use crate::shape::{
    argument_kind, bindings, classify_receiver, classify_return, future_output, is_self,
    place_borrow, takes_self_argument, turbofish, unsupported_receiver, Access, ArgumentKind,
    Conversion, FutureShape, ReceiverKind, ReturnSite,
};
use crate::site::Site;
use crate::spelling;
use crate::subject::{Entries, Subject};

/// Where a method to forward comes from, with what each of the two paths
/// brings: a trait's, or an inherent block's.
// One per method, and short-lived; the size difference does not matter here.
#[allow(clippy::large_enum_variant)]
pub(crate) enum Origin<'a> {
    /// A method of a trait. Without a mark it is forwarded to every
    /// variant; a partial impl block's mark names the variants and gives
    /// the body for the rest.
    Trait {
        method: TraitMethod<'a>,
        mark: Option<Mark<'a>>,
    },
    /// A method of an inherent block, which always names its variants.
    Inherent { mark: Mark<'a> },
}

impl<'a> Origin<'a> {
    fn mark(&self) -> Option<Mark<'a>> {
        match self {
            Origin::Trait { mark, .. } => *mark,
            Origin::Inherent { mark } => Some(*mark),
        }
    }
}

/// What a trait brings to one of its methods.
pub(crate) struct TraitMethod<'a> {
    /// The trait as the impl names it, which every arm's call is
    /// qualified by.
    pub(crate) trait_path: &'a Path,
    /// The subject's real path, which patterns and values are written on:
    /// its own name, or the path a restatement names.
    pub(crate) subject_path: &'a Path,
    /// The method's signature as the trait declares it, which a sentence
    /// about the method points at.
    pub(crate) declared: &'a Signature,
    /// Whether the trait gives the method a default body, which a method
    /// that cannot be forwarded can be left to.
    pub(crate) has_default: bool,
    /// The partial impl block a sentence points at, spelled out.
    pub(crate) block_header: &'a str,
    /// The trait's options: its overrides decide what a `Self::X` in the
    /// return type converts to.
    pub(crate) options: &'a TraitOptions,
    /// The result for two different variants: the enum's `mismatch` over
    /// the trait method's.
    pub(crate) mismatch: Option<Expr>,
    /// Where the names a `mismatch` on the enum uses resolve.
    pub(crate) resolution: Option<Span>,
    /// Whether the impl is the subject's attribute's,
    /// `#[automatically_derived]`, rather than a partial impl block's,
    /// which is the user's.
    pub(crate) derived: bool,
}

/// A method's `#[dispatch(..)]`: the variants it names, with how each is
/// forwarded to, and the body for the variants it does not name.
#[derive(Clone, Copy)]
pub(crate) struct Mark<'a> {
    pub(crate) options: &'a ForwardingOptions,
    pub(crate) body: Option<&'a Block>,
}

/// One method to forward.
pub(crate) struct Forward<'a> {
    /// The signature the generated method has.
    pub(crate) signature: Signature,
    pub(crate) origin: Origin<'a>,
    pub(crate) entries: &'a Entries<'a>,
    pub(crate) subject: &'a Subject,
    /// The span the arms and the attributes carry.
    pub(crate) site: Site,
    /// The span the body's braces carry: the method's own, so that the
    /// item rustc points at as "defined here" is the method.
    pub(crate) body_site: Site,
}

/// A forwarded method, for its path to put its attributes around.
pub(crate) struct Generated {
    /// The signature, with its parameters bound as the body names them.
    pub(crate) signature: Signature,
    /// The lint allowances a hand writes on the method.
    pub(crate) allowances: TokenStream2,
    pub(crate) body: TokenStream2,
}

/// Forwards one method, which has a receiver: reads its signature, selects
/// its targets, writes an arm for each and the arm for the rest, and
/// renders the `match`.
pub(crate) fn forward(request: Forward) -> Result<Generated> {
    let Forward {
        mut signature,
        origin,
        entries,
        subject,
        site,
        body_site,
    } = request;
    let method = signature.ident.clone();
    let mark = origin.mark();
    // Under `*` an enum's method leaves no variant to a body for the rest,
    // so a body there holds the arms the method writes itself.
    let own_arms = mark.is_some_and(|mark| mark.options.all && mark.body.is_some())
        && !subject.has_one_target();
    let way_out = WayOut {
        on_trait: matches!(origin, Origin::Trait { .. }),
        has_body: mark.is_some_and(|mark| mark.body.is_some()),
        own_arms,
        words: subject.words(),
    };
    let (kind, prefix, lift, declared) = match &origin {
        Origin::Trait {
            method: of_trait, ..
        } => (
            ArmKind::QualifiedCall {
                trait_path: of_trait.trait_path,
                method: &method,
            },
            of_trait.subject_path.clone(),
            None,
            Some(Declared {
                signature: of_trait.declared,
                block_header: of_trait.block_header,
            }),
        ),
        Origin::Inherent { mark } => {
            let options = mark.options;
            // `field` and `value` make the arm a place instead of a call,
            // borrowed as the declared return type asks: `&inner.f` for
            // `-> &T`, `inner.f` for a value, and under `with = Some` or
            // `with = Ok` as what the constructor is handed has to be,
            // `Some(&inner.f)` for `-> Option<&T>`.
            let kind = if options.value || options.field.is_some() {
                ArmKind::Place {
                    field: options.field.as_ref(),
                    borrow: place_borrow(&signature.output, options.with.as_ref()),
                }
            } else {
                ArmKind::MethodCall {
                    name: options.call.as_ref().map_or(&method, |call| &call.name),
                }
            };
            (
                kind,
                parse_quote_spanned!(*site => Self),
                options.with.as_ref(),
                None,
            )
        }
    };
    let context = ArmContext {
        kind,
        method: &method,
        subject: subject.ident(),
        prefix,
        lift,
        way_out,
        declared,
        site,
    };
    let (names, self_arguments, options, default, resolution) = match &origin {
        // A block method's parameter names are the user's; the trait's are
        // kept where they are plain identifiers and generated otherwise.
        Origin::Trait {
            method: of_trait,
            mark,
        } => (
            match mark {
                Some(_) => ArgumentNames::Written,
                None => ArgumentNames::WrittenOrGenerated,
            },
            SelfArguments::Dispatch,
            Some(of_trait.options),
            of_trait
                .has_default
                .then_some((&method, of_trait.block_header)),
            of_trait.resolution,
        ),
        // In an inherent method `Self` is the subject. For an enum the
        // argument is handed over as it is: a payload method taking the
        // enum is a legitimate target, and matching it on the same variant
        // would need a mismatch the method cannot declare. Two values of a
        // struct always hold the same field, so there the argument is
        // unwrapped to the field, as trait dispatch unwraps it.
        Origin::Inherent { .. } => (
            ArgumentNames::Written,
            if subject.has_one_target() {
                SelfArguments::Dispatch
            } else {
                SelfArguments::PassThrough
            },
            None,
            None,
            None,
        ),
    };
    let block = match &origin {
        Origin::Trait {
            method: of_trait, ..
        } => Some(of_trait.block_header),
        Origin::Inherent { .. } => None,
    };
    let method_name = signature.ident.clone();
    let plan = MethodPlan::read(
        &mut signature,
        names,
        self_arguments,
        options,
        &ReturnSite {
            method: &method_name,
            subject: subject.ident(),
            one_target: subject.has_one_target(),
            way_out,
            default,
            block,
        },
        resolution,
        entries,
        mark.and_then(|mark| mark.options.call.as_ref()),
    )?;
    // A marked method selects its variants and gives the body for the
    // rest, or under `*` the arms it writes itself; the trait's attribute
    // forwards to every variant.
    let selection = match mark {
        Some(mark) => {
            let selection = select_targets(
                mark.options,
                mark.body,
                plan.matches_self_alone(),
                entries,
                &context.prefix,
                &method,
                subject,
            )?;
            check_body(&selection, mark.body, &signature, subject.words())?;
            Some(selection)
        }
        None => None,
    };
    let own = selection
        .as_ref()
        .and_then(|selection| selection.own.as_ref());
    if let (Some(_), Some(body)) = (own, mark.and_then(|mark| mark.body)) {
        plan.takes_own_arms(&method, subject.ident(), body)?;
    }
    let mut arms = vec![];
    match &selection {
        Some(selection) => {
            for target in &selection.targets {
                let mut arm = plan.arm(target, &context);
                arm.attributes
                    .extend(selection.forwarded_where(target.ident(), site));
                arms.push(arm);
            }
        }
        None => {
            for entry in entries.iter() {
                match entry.target() {
                    Some(target) => arms.push(plan.arm(&target, &context)),
                    // The variant is reported elsewhere, under its `cfg`;
                    // this arm keeps the `match` exhaustive while that
                    // error stands, and reads the arguments, which the
                    // arm for two different variants does not: in a build
                    // that leaves no forwarding arm nothing else would.
                    None => arms.push(plan.beside_arguments(Arm::unforwardable(
                        &context.prefix,
                        entry,
                        plan.standing_in(site),
                        site,
                    ))),
                }
            }
        }
    }
    // A body that holds the method's own arms is no arm for the rest.
    let rest = mark.and_then(|mark| mark.body).filter(|_| own.is_none());
    let Fallback {
        arm: fallback,
        allow_unreachable,
    } = plan.fallback_for(entries, subject, &origin, rest, &context)?;
    let written = own.map(|own| own.tokens(site)).unwrap_or_default();
    if let Some(selection) = selection {
        arms.extend(
            selection
                .unforwardable_arms
                .into_iter()
                .map(|arm| plan.beside_arguments(arm)),
        );
    }
    let allow_unreachable =
        allow_unreachable.then(|| quote_spanned! { *site => #[allow(unreachable_patterns)] });
    // A body for the rest uses the arguments, or is the user's to quiet;
    // the impl the enum's attribute writes is automatically derived.
    let derived = matches!(&origin, Origin::Trait { method, .. } if method.derived);
    let allow_unused = match derived || way_out.has_body {
        true => None,
        false => plan.allow_unused_when_empty(site),
    };
    let body = Forwarding {
        scrutinee: plan.scrutinee(site),
        arms,
        written,
        fallback,
        future: plan.future.clone(),
    }
    .body(body_site);
    Ok(Generated {
        signature,
        allowances: quote_spanned! { *site => #allow_unreachable #allow_unused },
        body,
    })
}

/// What became of a method without a receiver.
// One per method, and short-lived; the size difference does not matter here.
#[allow(clippy::large_enum_variant)]
pub(crate) enum Associated {
    /// Forwarded to the type of the struct's target.
    Forwarded(Generated),
    /// Nothing that type can be asked, as the sentence says; a trait's
    /// provided method is then left to its default, as every method
    /// without a receiver is on an enum.
    Left(Error),
}

/// Forwards one method without a receiver over a struct. A struct has one
/// target, whose type its declaration names, so the function is that
/// type's: `<Target as Trait>::name(arguments..)` for a trait's, and
/// `<Target>::name(arguments..)` for an inherent one, which resolves an
/// inherent function before a trait's as method-call syntax does. The
/// result is converted as a method's is, a `Self` built around it. An enum
/// has no variant to ask before it has a value, and does not come here.
pub(crate) fn forward_associated(request: Forward) -> Result<Associated> {
    let Forward {
        mut signature,
        origin,
        entries,
        subject,
        site,
        body_site,
    } = request;
    let method = signature.ident.clone();
    let mark = origin.mark();
    let way_out = WayOut {
        on_trait: matches!(origin, Origin::Trait { .. }),
        has_body: mark.is_some_and(|mark| mark.body.is_some()),
        own_arms: false,
        words: subject.words(),
    };
    let prefix: Path = match &origin {
        Origin::Trait {
            method: of_trait, ..
        } => of_trait.subject_path.clone(),
        Origin::Inherent { .. } => parse_quote_spanned!(*site => Self),
    };
    // What the sentence about the method points at, and the way around it
    // that the method's path offers.
    let (declared, way): (&dyn ToTokens, String) = match &origin {
        Origin::Trait {
            method: of_trait, ..
        } => (
            of_trait.declared,
            format!(
                "give it a default body, or write it in a `#[whichever::dispatch] {}` block",
                of_trait.block_header
            ),
        ),
        Origin::Inherent { .. } => (&signature, String::from("give it a body")),
    };
    let selection;
    let targets;
    let target = match mark {
        Some(mark) => {
            selection = select_targets(
                mark.options,
                mark.body,
                false,
                entries,
                &prefix,
                &method,
                subject,
            )?;
            check_body(&selection, mark.body, &signature, subject.words())?;
            selection.targets.first().copied()
        }
        None => {
            targets = entries.targets();
            targets.first().copied()
        }
    };
    let Some(target) = target else {
        return Err(Error::new_spanned(
            subject.ident(),
            "a dispatch struct needs a field to forward to",
        ));
    };
    let subject_ident = subject.ident();
    if let Some(Mark { options, .. }) = mark {
        if options.value || options.field.is_some() {
            return Err(Error::new_spanned(
                &signature,
                format!("`{method}` has no receiver, so there is no field of a value to read; `field` and `value` hand over what a receiver holds"),
            ));
        }
    }
    // A call written in full hands on the parameters it names, and a
    // `Self` among the ones it leaves out is not forwarded at all.
    let handed = match mark.and_then(|mark| mark.options.call.as_ref()) {
        Some(Call {
            name,
            arguments: Some(call),
        }) => Some(Handed::read(call, name, &method, &typed(&signature, 0))?),
        _ => None,
    };
    let forwards_self = match &handed {
        Some(handed) => {
            let parameters = typed(&signature, 0);
            handed.arguments.iter().any(|(_, index)| {
                matches!(
                    argument_kind(&parameters[*index].ty),
                    Some(ArgumentKind::SameVariant(_))
                )
            })
        }
        None => takes_self_argument(&signature),
    };
    if forwards_self {
        return Ok(Associated::Left(Error::new_spanned(
            declared,
            format!("`{method}` has no receiver and takes `Self` arguments, which are forwarded beside a receiver only; {way}"),
        )));
    }
    if target.is_trait_object() {
        return Ok(Associated::Left(Error::new_spanned(
            declared,
            format!("`{method}` has no receiver, and `{subject_ident}` holds a trait object, which has no function to call without a value; {way}"),
        )));
    }
    let Some(target_type) = target.target_type() else {
        return Ok(Associated::Left(Error::new_spanned(
            declared,
            format!("`{method}` has no receiver, and the field of `{subject_ident}` is reached through a field or a method, so its type cannot be named to call `{method}` on; {way}"),
        )));
    };
    let (names, options, default, lift) = match &origin {
        Origin::Trait {
            method: of_trait,
            mark,
        } => (
            match mark {
                Some(_) => ArgumentNames::Written,
                None => ArgumentNames::WrittenOrGenerated,
            },
            Some(of_trait.options),
            of_trait
                .has_default
                .then_some((&method, of_trait.block_header)),
            None,
        ),
        Origin::Inherent { mark } => (
            ArgumentNames::Written,
            None,
            None,
            mark.options.with.as_ref(),
        ),
    };
    let block = match &origin {
        Origin::Trait {
            method: of_trait, ..
        } => Some(of_trait.block_header),
        Origin::Inherent { .. } => None,
    };
    let arguments = match handed {
        Some(handed) => handed
            .arguments
            .into_iter()
            .map(|(binding, _)| binding)
            .collect(),
        None => {
            let mut arguments = vec![];
            for (index, input) in signature.inputs.iter_mut().enumerate() {
                let FnArg::Typed(pat_type) = input else {
                    unreachable!("the method has no receiver")
                };
                arguments.push(bind(pat_type, index, names, &|ident| ident)?);
            }
            arguments
        }
    };
    let (conversion, future) = classify_return(
        &signature.output,
        options,
        &ReturnSite {
            method: &signature.ident,
            subject: subject_ident,
            one_target: true,
            way_out,
            default,
            block,
        },
    )?;
    // Under a lift the function returns the plain value and the lift wraps
    // the rebuilt struct, as for a method with a receiver.
    let conversion = if lift.is_some() {
        conversion.unwrapped()
    } else {
        conversion
    };
    if !target.route.is_direct() && conversion.rewraps() {
        return Err(Refusal::RewrapThroughRoute.error(&method, &target, subject_ident, way_out));
    }
    let rebuilds = conversion.rebuilds();
    if (rebuilds.whole && !target.is_rebuilt())
        || (rebuilds.by_path && !target.is_built_by_a_path())
    {
        return Err(Refusal::NotRebuilt.error(&method, &target, subject_ident, way_out));
    }
    let awaited = signature.asyncness.is_some() || future.is_some();
    let turbofish =
        turbofish(&signature).map(|parameters| quote_spanned!(*site => ::<#(#parameters),*>));
    let mut value = match &origin {
        Origin::Trait {
            method: of_trait, ..
        } => {
            let trait_path = of_trait.trait_path;
            quote_spanned! { *site =>
                <#target_type as #trait_path>::#method #turbofish (#(#arguments),*)
            }
        }
        Origin::Inherent { mark } => {
            let name = mark
                .options
                .call
                .as_ref()
                .map_or(&method, |call| &call.name);
            quote_spanned! { *site => <#target_type>::#name #turbofish (#(#arguments),*) }
        }
    };
    if matches!(signature.safety, syn::Safety::Unsafe(_)) {
        value = quote_spanned! { *site => unsafe { #value } };
    }
    if awaited {
        value = quote_spanned! { *site => #value.await };
    }
    value = convert(value, &conversion, &target, &prefix, site);
    if let Some(lift) = lift {
        value = quote_spanned! { *site => #lift(#value) };
    }
    Ok(Associated::Forwarded(Generated {
        signature,
        allowances: TokenStream2::new(),
        body: enclose(value, future.as_ref(), body_site),
    }))
}

/// How the arguments after the receiver are bound in the generated
/// signature.
#[derive(Clone, Copy)]
enum ArgumentNames {
    /// The identifiers written, so that the generated signature reads like
    /// the trait's; a pattern that is not a plain identifier, which a trait
    /// method with a default body may have, gets a fresh hygienic
    /// `__argument<n>` instead.
    WrittenOrGenerated,
    /// The identifiers written, and an error for any other pattern: an
    /// inherent method's parameters are the user's to rename.
    Written,
}

/// What an argument typed `Self`, `&Self` or `&mut Self` means.
#[derive(Clone, Copy)]
enum SelfArguments {
    /// The argument holds the same kind of target as the receiver: it is
    /// matched beside the receiver, on the same variant, and two different
    /// variants take the fallback arm. This is every trait method, where
    /// `Self` is the implementor, and an inherent method of a struct, whose
    /// two values always hold the same field.
    Dispatch,
    /// `Self` is the enum itself, in an inherent method of one: the
    /// argument is handed over as it is, and a payload method taking the
    /// enum is a legitimate target.
    PassThrough,
}

/// Returns whether the signature's `where` clause has `Self: Sized`, the
/// bound a provided method takes to be left out of a trait object's
/// vtable, which a `dyn` payload therefore cannot satisfy.
fn requires_sized(signature: &Signature) -> bool {
    let Some(where_clause) = &signature.generics.where_clause else {
        return false;
    };
    where_clause.predicates.iter().any(|predicate| {
        let syn::WherePredicate::Type(predicate) = predicate else {
            return false;
        };
        is_self(&predicate.bounded_ty)
            && predicate.bounds.iter().any(|bound| match bound {
                syn::TypeParamBound::Trait(bound) => {
                    bound.maybe.is_none()
                        && bound
                            .path
                            .segments
                            .last()
                            .is_some_and(|segment| segment.ident == "Sized")
                }
                _ => false,
            })
    })
}

/// Binds the argument `pat_type`, the `index`th after the receiver, as
/// `names` says, and returns the identifier the body names it by, which
/// `resolve` places where the names of a `mismatch` expression resolve.
fn bind(
    pat_type: &mut PatType,
    index: usize,
    names: ArgumentNames,
    resolve: &impl Fn(Ident) -> Ident,
) -> Result<Ident> {
    match (&*pat_type.pat, names) {
        (Pat::Ident(pattern), ArgumentNames::Written) => Ok(pattern.ident.clone()),
        // The identifier alone: a `mut` or `ref` the trait wrote would be
        // unused or wrong around a plain forward.
        (Pat::Ident(pattern), ArgumentNames::WrittenOrGenerated)
            if pattern.by_ref.is_none() && pattern.subpat.is_none() =>
        {
            let ident = resolve(pattern.ident.clone());
            *pat_type.pat = plain(ident.clone());
            Ok(ident)
        }
        (pattern, ArgumentNames::WrittenOrGenerated) => {
            let ident = hygienic(&format!("__argument{index}"), Site::at(pattern.span()));
            *pat_type.pat = plain(ident.clone());
            Ok(ident)
        }
        (other, ArgumentNames::Written) => Err(Error::new_spanned(
            other,
            "a forwarded parameter must be a plain identifier",
        )),
    }
}

/// Returns the pattern that binds `ident` and nothing else.
fn plain(ident: Ident) -> Pat {
    Pat::Ident(PatIdent {
        attrs: vec![],
        by_ref: None,
        mutability: None,
        ident,
        subpat: None,
    })
}

/// Returns the parameters of `signature` after its first `skip` inputs,
/// which are the receiver where it has one.
fn typed(signature: &Signature, skip: usize) -> Vec<&PatType> {
    signature
        .inputs
        .iter()
        .skip(skip)
        .map(|input| match input {
            FnArg::Typed(pat_type) => pat_type,
            FnArg::Receiver(_) => unreachable!("the receiver is the first input"),
        })
        .collect()
}

/// What a call written in full, `call = name(a, b)`, is handed, read off
/// the marked method's parameters.
struct Handed {
    /// Each argument of the call, in the call's order: the binding of the
    /// parameter it names, and that parameter's index among the ones
    /// after the receiver.
    arguments: Vec<(Ident, usize)>,
    /// The bindings of the parameters the call leaves to the method.
    kept: Vec<Ident>,
}

impl Handed {
    /// Reads `call`, the arguments of `call = called(..)` on `method`,
    /// against `parameters`. The list is the call's own, as a hand writes
    /// it in an arm: it names parameters in any order, one of them more
    /// than once or not at all, and rustc judges the call it makes. An
    /// argument names a parameter written as a plain identifier. A
    /// parameter no argument names is the method's own, read by its arms
    /// or its body for the rest and written as any pattern.
    fn read(
        call: &[Ident],
        called: &Ident,
        method: &Ident,
        parameters: &[&PatType],
    ) -> Result<Self> {
        let named = |parameter: &PatType| match &*parameter.pat {
            Pat::Ident(pattern) => Some(pattern.ident.clone()),
            _ => None,
        };
        let mut arguments = vec![];
        for argument in call {
            let found = parameters
                .iter()
                .enumerate()
                .find_map(|(index, parameter)| {
                    named(parameter)
                        .filter(|ident| ident == argument)
                        .map(|ident| (ident, index))
                });
            let Some((mut binding, index)) = found else {
                let names: Vec<String> = parameters
                    .iter()
                    .filter_map(|parameter| named(parameter))
                    .map(|ident| ident.to_string())
                    .collect();
                // A name a pattern binds is the likeliest slip of all, and
                // no other name is closer to what was meant.
                let destructured: Vec<Ident> = parameters
                    .iter()
                    .filter(|parameter| named(parameter).is_none())
                    .flat_map(|parameter| bindings(&parameter.pat))
                    .collect();
                let hint = match closest(&argument.to_string(), names.iter().map(String::as_str)) {
                    _ if destructured.contains(argument) => format!("`{argument}` is part of one written as a pattern, which has no name of its own"),
                    Some(near) => format!("did you mean `{near}`?"),
                    None if names.is_empty() => format!("`{method}` has none to hand on"),
                    None => format!("`{method}` takes {}", listed(&names)),
                };
                return Err(Error::new(
                    argument.span(),
                    format!("`{argument}` is not a parameter of `{method}`, and `call = {called}(..)` hands on the method's parameters by name; {hint}"),
                ));
            };
            // The parameter's own identifier, so that the argument
            // resolves as the parameter does, located where the call
            // names it, so that what rustc says of the argument is said
            // there.
            binding.set_span(binding.span().located_at(argument.span()));
            arguments.push((binding, index));
        }
        let kept = parameters
            .iter()
            .enumerate()
            .filter(|(index, _)| !arguments.iter().any(|(_, named)| named == index))
            .flat_map(|(_, parameter)| bindings(&parameter.pat))
            .collect();
        Ok(Handed { arguments, kept })
    }
}

/// What is known about a method before any target is looked at: what its
/// signature says, and what the entries its `match` is over say.
pub(crate) struct MethodPlan {
    pub(crate) receiver: ReceiverKind,
    /// `self` resolves like a local variable, so the generated `match` uses
    /// the receiver's own token to share its hygiene.
    pub(crate) self_token: Token![self],
    /// The binding of every argument the call is handed after the
    /// receiver, in the call's order: every parameter in the method's
    /// order, or the ones `call = name(..)` names, as it names them.
    pub(crate) arguments: Vec<Ident>,
    /// The bindings of the parameters a call written in full leaves to the
    /// method, which no forwarding arm reads.
    pub(crate) kept: Vec<Ident>,
    /// The arguments matched on the same variant as the receiver, by
    /// their index among `arguments`.
    pub(crate) same_variant: Vec<(usize, Access)>,
    /// The generic arguments a call spells out, when inference could not.
    pub(crate) turbofish: Option<Vec<Ident>>,
    /// What an arm does with the payload's result.
    pub(crate) conversion: Conversion,
    /// The future the method returns, when the `match` sits in one `async
    /// move` block and every arm is awaited inside it.
    pub(crate) future: Option<FutureShape>,
    pub(crate) awaited: bool,
    pub(crate) unsafety: bool,
    /// Whether the method's `where` clause requires `Self: Sized`, which a
    /// trait object payload cannot satisfy.
    pub(crate) requires_sized: bool,
    /// Whether the `match` looks at the subject itself where the receiver
    /// is a reference, `match *self` with `ref` bindings.
    pub(crate) by_place: bool,
    /// Whether every entry the `match` is over is under `#[cfg]`, so that
    /// some build leaves no arm to use the arguments.
    may_be_empty: bool,
}

/// Returns the sentence for a receiver no arm can be written for. It names
/// the method and the receiver, since the receiver's own tokens may be
/// another crate's, where the sentence lands on the block's header and says
/// nothing of which method it means, and it names the ways out the
/// method's path offers.
fn receiver_not_forwarded(receiver: &Receiver, site: &ReturnSite) -> Error {
    let method = site.method;
    let spelled = spelling::spelled(receiver);
    Error::new_spanned(
        unsupported_receiver(receiver),
        format!("`{method}` takes `{spelled}`, a receiver that is not forwarded; the receivers are `self`, `&self`, `&mut self`, `self: Box<Self>`, `self: Pin<&Self>` and `self: Pin<&mut Self>`, and `self: Rc<Self>` or `self: Arc<Self>` over a pointer marked `clone`; {}", way_out_of_a_signature(site)),
    )
}

/// Returns the way out a sentence about a signature no arm is written for
/// offers: the trait's default first, where the method has one and no
/// body of its own in a block, and then the block the method is written
/// in.
fn way_out_of_a_signature(site: &ReturnSite) -> String {
    match site.default {
        Some((method, block_header)) if !site.way_out.has_body => format!(
            "leave it to the trait's default with `#[dispatch(default)] fn {method}(..);` in a `#[whichever::dispatch] {block_header}` block, or write it there"
        ),
        _ => site.way_out.in_a_block(site.block),
    }
}

impl MethodPlan {
    /// Reads `signature`, which must have a receiver, and binds its
    /// arguments as `names` says. `options` carries a trait's associated
    /// type overrides; an inherent method has none. `site` is what the
    /// return type's classification depends on besides the type, and
    /// `entries` are what the `match` is over.
    ///
    /// An enum whose every variant is under `#[cfg]` holds no variant at
    /// all in some build, and a reference to it still counts as inhabited
    /// there, so `match self {}` is not exhaustive while `match *self {}`
    /// is. A hand writes the second over such an enum, `match *self {
    /// Variant(ref inner) => .. }`, and so does the engine, for a reference
    /// receiver. A `Self` argument is matched beside the receiver in a
    /// tuple, which has the fallback arm in every build and stays as it is.
    ///
    /// `call` is an inherent mark's `call`. Written in full, `call =
    /// name(a, b)`, it is the argument list of every forwarding arm: the
    /// parameters it names are what the `match` is planned over, a `Self`
    /// among them matched beside the receiver, and the ones it leaves out
    /// are the method's own, which the plan only keeps the names of.
    #[allow(clippy::too_many_arguments)]
    fn read(
        signature: &mut Signature,
        names: ArgumentNames,
        self_arguments: SelfArguments,
        options: Option<&TraitOptions>,
        site: &ReturnSite,
        resolution: Option<Span>,
        entries: &Entries,
        call: Option<&Call>,
    ) -> Result<Self> {
        let (receiver, mut self_token) = match signature.receiver() {
            Some(receiver) => match classify_receiver(receiver) {
                Some(kind) => (kind, receiver.self_token),
                None => return Err(receiver_not_forwarded(receiver, site)),
            },
            None => {
                return Err(Error::new_spanned(
                    &*signature,
                    "a forwarded method needs a receiver",
                ))
            }
        };
        // The receiver and the written arguments resolve where the
        // `mismatch` expression was written, so that an expression on the
        // enum sees names that came through the trait's carrier.
        let resolve = |mut ident: Ident| {
            if let Some(resolution) = resolution {
                ident.set_span(ident.span().resolved_at(resolution));
            }
            ident
        };
        if let Some(resolution) = resolution {
            self_token.span = self_token.span.resolved_at(resolution);
            if let Some(FnArg::Receiver(receiver)) = signature.inputs.first_mut() {
                receiver.self_token = self_token;
            }
        }
        // Reads how an argument handed on takes part in the `match`: a
        // `Self` the method dispatches on is matched beside the receiver.
        // `written` is the parameter as the signature writes it.
        let matched_beside = |pat_type: &PatType, written: &str| -> Result<Option<Access>> {
            let SelfArguments::Dispatch = self_arguments else {
                return Ok(None);
            };
            match argument_kind(&pat_type.ty) {
                Some(ArgumentKind::SameVariant(access)) => Ok(Some(access)),
                Some(ArgumentKind::Plain) => Ok(None),
                None => Err(Error::new_spanned(
                    &pat_type.ty,
                    format!("`{}` takes `{written}`, which mentions `Self` where no arm can match it: only `Self`, `&Self` and `&mut Self` arguments are forwarded; {}", site.method, way_out_of_a_signature(site)),
                )),
            }
        };
        let mut arguments = vec![];
        let mut same_variant = vec![];
        let mut kept = vec![];
        match call {
            Some(Call {
                name,
                arguments: Some(call),
            }) => {
                let parameters = typed(signature, 1);
                let handed = Handed::read(call, name, &signature.ident, &parameters)?;
                for (position, (binding, index)) in handed.arguments.into_iter().enumerate() {
                    let parameter = parameters[index];
                    if let Some(access) = matched_beside(parameter, &spelling::spelled(parameter))?
                    {
                        same_variant.push((position, access));
                    }
                    arguments.push(binding);
                }
                kept = handed.kept;
            }
            _ => {
                for (index, input) in signature.inputs.iter_mut().skip(1).enumerate() {
                    let FnArg::Typed(pat_type) = input else {
                        unreachable!("the receiver is the first input")
                    };
                    // The argument as the signature writes it, before it
                    // is bound.
                    let written = spelling::spelled(&*pat_type);
                    let binding = bind(pat_type, index, names, &resolve)?;
                    if let Some(access) = matched_beside(pat_type, &written)? {
                        same_variant.push((index, access));
                    }
                    arguments.push(binding);
                }
            }
        }
        let (conversion, future) = classify_return(&signature.output, options, site)?;
        // A method that takes the subject in a shared pointer and returns a
        // boxed future is forwarded inside a future of its own, as the
        // `async fn` a hand writes under `#[async_trait]` is: the subject's
        // pointer moves into the future and lives until the forwarded call
        // completes. Handed the payload's future as it is, the subject and
        // everything it holds beside the target would be dropped when the
        // method returns, before the first poll.
        let future = match (future, receiver, &signature.output) {
            (None, ReceiverKind::Shared(_), ReturnType::Type(_, ty)) => future_output(ty)
                .map(|(_, shape)| shape)
                .filter(|shape| matches!(shape, FutureShape::Boxed(_))),
            (future, ..) => future,
        };
        let awaited = signature.asyncness.is_some() || future.is_some();
        let always_present = entries.iter().any(|entry| !entry.is_conditional());
        Ok(Self {
            by_place: receiver.borrow().is_some() && same_variant.is_empty() && !always_present,
            may_be_empty: !always_present,
            receiver,
            self_token,
            arguments,
            kept,
            same_variant,
            turbofish: turbofish(signature),
            conversion,
            future,
            awaited,
            unsafety: matches!(signature.safety, syn::Safety::Unsafe(_)),
            requires_sized: requires_sized(signature),
        })
    }

    /// Returns the attribute a hand writes on a method over an enum that
    /// may be empty, where a build that leaves no variant leaves the
    /// arguments unused: `#[allow(unused_variables)]`, for a method that
    /// has arguments. An impl the enum's own attribute writes is
    /// `#[automatically_derived]`, under which rustc does not report it,
    /// and takes none.
    fn allow_unused_when_empty(&self, site: Site) -> Option<TokenStream2> {
        (self.may_be_empty && !(self.arguments.is_empty() && self.kept.is_empty()))
            .then(|| quote_spanned! { *site => #[allow(unused_variables)] })
    }

    /// Returns whether a pattern over the receiver binds references: the
    /// receiver is one, plain or pinned, where `self` and `self: Box<Self>`
    /// are matched by value and bind the payload itself.
    pub(crate) fn binds_references(&self) -> bool {
        self.receiver.borrow().is_some()
    }

    /// Returns the first `Self` argument matched beside the receiver that
    /// the method takes as `access` says, for a sentence that names what
    /// the method takes.
    pub(crate) fn taken(&self, access: Access) -> Option<&Ident> {
        self.same_variant
            .iter()
            .find(|(_, taken)| *taken == access)
            .map(|(index, _)| &self.arguments[*index])
    }

    /// Returns whether the `match` is `match self` over the receiver
    /// alone, with default binding modes, which is the `match` an arm of
    /// the method's own is written for. A `Self` argument is matched
    /// beside the receiver in a tuple, and an enum whose every variant is
    /// under `#[cfg]` is matched by place with `ref` bindings.
    pub(crate) fn matches_self_alone(&self) -> bool {
        !self.has_same_variant() && !self.by_place
    }

    /// Checks that the method can take arms of its own, which go into the
    /// `match` as they stand: it has to be the `match` they were written
    /// for, see `matches_self_alone`. No surveyed project writes arms of
    /// its own in a method that is matched otherwise, so each is a
    /// sentence, and the named list with a body writes both.
    fn takes_own_arms(&self, method: &Ident, subject: &Ident, body: &Block) -> Result<()> {
        if self.has_same_variant() {
            return Err(Error::new_spanned(
                body,
                format!("`{method}` takes `Self` arguments, which are matched beside `self`, and an arm of its own is written for `self` alone; name the variants in `#[dispatch(..)]` and give the method a body for the rest"),
            ));
        }
        if self.by_place {
            return Err(Error::new_spanned(
                body,
                format!("every variant of `{subject}` is under `#[cfg]`, so `{method}` is matched as `match *self` with `ref` bindings, which arms written for `match self` are not; name the variants in `#[dispatch(..)]` and give the method a body for the rest"),
            ));
        }
        Ok(())
    }

    /// Returns whether a `Self` argument takes part in the `match`, so that
    /// two different variants need a fallback arm.
    pub(crate) fn has_same_variant(&self) -> bool {
        !self.same_variant.is_empty()
    }

    /// Decides the arm for everything the targets' arms leave. A marked
    /// method's body for the rest, `rest`, is the arm for every variant it
    /// does not name, the mismatch of two different variants included, so
    /// it needs no `mismatch`; under `*` the trait's rule applies. Two
    /// values of a struct always hold the same field, so only an enum
    /// needs the arm for two different variants, and an enum with one
    /// variant that is always compiled in has no second variant to meet: a
    /// hand writes no fallback arm there, and neither does the engine. The
    /// arm stays unreachable in some builds when a variant is under `cfg`,
    /// which is the one case the lint is allowed for.
    fn fallback_for(
        &self,
        entries: &Entries,
        subject: &Subject,
        origin: &Origin,
        rest: Option<&Block>,
        context: &ArmContext,
    ) -> Result<Fallback> {
        let none = Fallback {
            arm: None,
            allow_unreachable: false,
        };
        if let Some(body) = rest {
            return Ok(Fallback {
                arm: Some(Arm::rest(body.to_token_stream(), context.site)),
                allow_unreachable: false,
            });
        }
        let always_present = entries
            .iter()
            .filter(|entry| entry.target().is_some() && !entry.is_conditional())
            .count();
        let conditional = entries
            .iter()
            .any(|entry| entry.is_conditional() || entry.unforwardable().is_some());
        let needs_fallback = self.has_same_variant()
            && subject.can_mismatch()
            && (always_present >= 2 || conditional);
        // An inherent method of an enum hands a `Self` argument over as it
        // is, so only a trait's method has two variants to meet.
        let Origin::Trait { method, mark } = origin else {
            return Ok(none);
        };
        if !needs_fallback {
            return Ok(none);
        }
        let Some(mismatch) = &method.mismatch else {
            let name = context.method;
            // The enum's side of the option is read beside the trait: on
            // the enum's attribute that names it, or on the partial block
            // that is the impl.
            let beside_the_trait = if method.derived {
                "on the enum"
            } else {
                "on this block's attribute"
            };
            // A provided method has a third answer, which looks at both
            // values where an expression cannot: the trait's default,
            // which calls the forwarded methods on each.
            let default = match (method.has_default, method.derived) {
                (false, _) => String::new(),
                (true, true) => format!(", or leave the method to the trait's default with `#[dispatch(default)] fn {name}(..);` in a `#[whichever::dispatch] {}` block", method.block_header),
                (true, false) => format!(", or leave the method to the trait's default with `#[dispatch(default)] fn {name}(..);` in this block"),
            };
            return Err(Error::new_spanned(
                method.declared,
                format!("`{name}` takes `Self` arguments; give the result for two different variants with `#[dispatch(mismatch = <expr>)]` on the trait method or `mismatch({name} = <expr>)` {beside_the_trait}{default}"),
            ));
        };
        Ok(Fallback {
            arm: Some(self.fallback(mismatch.to_token_stream(), context.site)),
            allow_unreachable: mark.is_none() && always_present < 2,
        })
    }
}

/// The arm for everything the targets' arms leave, and whether the lint
/// about an unreachable pattern is allowed on the `match`.
struct Fallback {
    arm: Option<Arm>,
    allow_unreachable: bool,
}

/// One generated method body: a `match` over the subject.
pub(crate) struct Forwarding {
    pub(crate) scrutinee: TokenStream2,
    pub(crate) arms: Vec<Arm>,
    /// The arms the method writes itself under `*`, as written, after the
    /// forwarding arms.
    pub(crate) written: TokenStream2,
    /// The arm for everything the others leave: the mismatch of a trait
    /// method, or the fallback body of an inherent one.
    pub(crate) fallback: Option<Arm>,
    /// The future the method returns, when every arm is awaited inside one
    /// `async move` block: an opaque one, or a boxed one pinned again with
    /// the `Box` the signature names.
    pub(crate) future: Option<FutureShape>,
}

impl Forwarding {
    /// Renders the body: the `match`, inside an `async move` block when the
    /// method returns a future the arms are awaited in, so that every arm
    /// is awaited where an `async fn` would await it, in braces carrying the
    /// method's own span, so that the item rustc points at as "defined here"
    /// is the method and not the attribute that generated it.
    pub(crate) fn body(&self, site: Site) -> TokenStream2 {
        let span = *site;
        let Forwarding {
            scrutinee,
            arms,
            written,
            fallback,
            future,
        } = self;
        let body = quote_spanned! { span => match #scrutinee { #(#arms)* #written #fallback } };
        enclose(body, future.as_ref(), site)
    }
}

/// Renders `body`, an expression, as a method's body: inside an `async
/// move` block when the method returns a future the expression is awaited
/// in, in braces carrying `site`.
fn enclose(mut body: TokenStream2, future: Option<&FutureShape>, site: Site) -> TokenStream2 {
    let span = *site;
    match future {
        None => {}
        Some(FutureShape::Opaque) => {
            body = quote_spanned! { span => async move { #body } };
        }
        Some(FutureShape::Boxed(path)) => {
            body = quote_spanned! { span => #path::pin(async move { #body }) };
        }
    }
    let mut group = Group::new(Delimiter::Brace, body);
    group.set_span(span);
    TokenTree::Group(group).into()
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::*;
    use crate::refusal::Refusal;
    use crate::words::Words;

    fn site() -> Site {
        Site::at(Span::call_site())
    }

    /// An enum with a target of every kind the refusals tell apart.
    fn shapes() -> Subject {
        parse_quote! {
            enum Any {
                Plain(Circle),
                #[dispatch(deref)]
                Boxed(Box<Circle>),
                #[dispatch(deref)]
                Shared(Rc<Circle>),
                #[dispatch(deref)]
                Dyn(Box<dyn Shape>),
                #[dispatch(via = .0)]
                Routed(Wrapper),
                #[dispatch(via = .get())]
                Got(Holder),
                #[dispatch(via = .get(), via_mut = .get_mut())]
                Lent(Holder),
                Tagged(#[dispatch] Circle, u32),
                Named {
                    #[dispatch]
                    inner: Circle,
                },
                #[dispatch(deref, clone)]
                Counted(Rc<Circle>),
                #[dispatch(deref, clone)]
                Cloned(Arc<Circle>),
                #[dispatch(deref, clone)]
                DynCloned(Arc<dyn Shape>),
                #[dispatch(deref)]
                Unmarked(Arc<Circle>),
                Held(Arc<Circle>),
            }
        }
    }

    fn way_out() -> WayOut {
        WayOut {
            on_trait: true,
            has_body: false,
            own_arms: false,
            words: Words::Enum,
        }
    }

    /// Reads `signature` over `entries` as a trait's method is read.
    fn plan(signature: &Signature, subject: &Subject, entries: &Entries) -> MethodPlan {
        let mut signature = signature.clone();
        let method = signature.ident.clone();
        let read = MethodPlan::read(
            &mut signature,
            ArgumentNames::WrittenOrGenerated,
            SelfArguments::Dispatch,
            None,
            &ReturnSite {
                method: &method,
                subject: subject.ident(),
                one_target: subject.has_one_target(),
                way_out: way_out(),
                default: None,
                block: None,
            },
            None,
            entries,
            None,
        );
        match read {
            Ok(plan) => plan,
            Err(error) => panic!("a plan: {error}"),
        }
    }

    /// The refusal a trait's method `signature` meets at `variant` of
    /// `shapes()`, in words.
    fn refusal(signature: Signature, variant: &str) -> &'static str {
        let subject = shapes();
        let entries = subject.read().unwrap();
        let plan = plan(&signature, &subject, &entries);
        let trait_path: Path = parse_quote!(Shape);
        let method = signature.ident.clone();
        let context = ArmContext {
            kind: ArmKind::QualifiedCall {
                trait_path: &trait_path,
                method: &method,
            },
            method: &method,
            subject: subject.ident(),
            prefix: parse_quote!(Any),
            lift: None,
            way_out: way_out(),
            declared: Some(Declared {
                signature: &signature,
                block_header: "impl Shape for Any",
            }),
            site: site(),
        };
        let target = entries
            .targets()
            .into_iter()
            .find(|target| target.ident() == variant)
            .expect("a variant of `shapes()`");
        match plan.refusal(&target, &context) {
            None => "none",
            Some(Refusal::TraitObject { .. }) => "trait object",
            Some(Refusal::RewrapThroughRoute) => "rewrap through a route",
            Some(Refusal::MethodRouteBorrowedMutably(_)) => "method route borrowed mutably",
            Some(Refusal::SharedPointerBorrowedMutably(_)) => "shared pointer borrowed mutably",
            Some(Refusal::MovedOutOfPointer(_)) => "moved out of a pointer",
            Some(Refusal::NoBoxToHandOver) => "no box to hand over",
            Some(Refusal::NoPointerToClone(_)) => "no pointer to clone",
            Some(Refusal::NotRebuilt) => "not rebuilt",
        }
    }

    #[test]
    fn a_plain_target_takes_any_method() {
        for signature in [
            parse_quote!(fn area(&self) -> u32),
            parse_quote!(fn grow(&mut self)),
            parse_quote!(fn into_area(self) -> u32),
            parse_quote!(fn grown(&self) -> Self),
            parse_quote!(fn halved(&self) -> Option<Self>),
        ] {
            assert_eq!(refusal(signature, "Plain"), "none");
        }
    }

    #[test]
    fn each_target_refuses_what_it_cannot_give() {
        assert_eq!(
            refusal(
                parse_quote!(fn sized(&self) -> u32 where Self: Sized),
                "Dyn"
            ),
            "trait object"
        );
        assert_eq!(
            refusal(
                parse_quote!(fn sized(&self) -> u32 where Self: Sized),
                "Boxed"
            ),
            "none"
        );
        assert_eq!(
            refusal(parse_quote!(fn grown(&self) -> Self), "Boxed"),
            "rewrap through a route"
        );
        assert_eq!(
            refusal(parse_quote!(fn grown(&self) -> Self), "Routed"),
            "rewrap through a route"
        );
        assert_eq!(
            refusal(parse_quote!(fn grow(&mut self)), "Got"),
            "method route borrowed mutably"
        );
        assert_eq!(
            refusal(parse_quote!(fn grow(&mut self)), "Routed"),
            "none",
            "a field is a place"
        );
        assert_eq!(
            refusal(parse_quote!(fn grow(&mut self)), "Shared"),
            "shared pointer borrowed mutably"
        );
        assert_eq!(refusal(parse_quote!(fn grow(&mut self)), "Boxed"), "none");
        assert_eq!(
            refusal(parse_quote!(fn into_area(self) -> u32), "Shared"),
            "moved out of a pointer"
        );
        assert_eq!(
            refusal(parse_quote!(fn into_area(self) -> u32), "Boxed"),
            "none"
        );
        assert_eq!(
            refusal(parse_quote!(fn boxed(self: Box<Self>) -> u32), "Plain"),
            "no box to hand over"
        );
        assert_eq!(
            refusal(parse_quote!(fn boxed(self: Box<Self>) -> u32), "Boxed"),
            "none"
        );
        assert_eq!(
            refusal(parse_quote!(fn grown(&self) -> Self), "Tagged"),
            "not rebuilt"
        );
        assert_eq!(
            refusal(parse_quote!(fn grown(&self) -> Self), "Named"),
            "none"
        );
        assert_eq!(
            refusal(parse_quote!(fn halved(&self) -> Option<Self>), "Named"),
            "not rebuilt",
            "a `Self` under an `Option` is rebuilt by a path, and braces are none"
        );
    }

    #[test]
    fn a_mutable_borrow_through_a_route_of_its_own_is_forwarded() {
        for signature in [
            parse_quote!(fn grow(&mut self)),
            parse_quote!(fn grow(self: Pin<&mut Self>)),
            parse_quote!(fn absorb(&mut self, other: &Self)),
            parse_quote!(fn drain_into(&self, other: &mut Self)),
            parse_quote!(fn area(&self) -> u32),
        ] {
            assert_eq!(refusal(signature, "Lent"), "none");
        }
        for signature in [
            parse_quote!(fn grow(self: Pin<&mut Self>)),
            parse_quote!(fn drain_into(&self, other: &mut Self)),
        ] {
            assert_eq!(
                refusal(signature, "Got"),
                "method route borrowed mutably",
                "no route is named for the mutable borrow"
            );
        }
        assert_eq!(
            refusal(parse_quote!(fn grown(&mut self) -> Self), "Lent"),
            "rewrap through a route"
        );
    }

    #[test]
    fn the_first_reason_that_holds_is_the_one_given() {
        // A trait object is named before the route it is reached by.
        assert_eq!(
            refusal(
                parse_quote!(fn grown(&self) -> Self where Self: Sized),
                "Dyn"
            ),
            "trait object"
        );
        // A route that cannot rewrap is named before the method call that
        // ends it.
        assert_eq!(
            refusal(parse_quote!(fn grown(&mut self) -> Self), "Got"),
            "rewrap through a route"
        );
        // A shared pointer lent mutably is named before the box it is not.
        assert_eq!(
            refusal(
                parse_quote!(fn boxed(self: Box<Self>, other: &mut Self) -> u32),
                "Shared"
            ),
            "shared pointer borrowed mutably"
        );
        // A value moved out of a shared pointer is named before the box it
        // is not.
        assert_eq!(
            refusal(
                parse_quote!(fn boxed(self: Box<Self>, other: Self) -> u32),
                "Shared"
            ),
            "moved out of a pointer"
        );
        // A missing box is named before the variant it cannot rebuild.
        assert_eq!(
            refusal(parse_quote!(fn boxed(self: Box<Self>) -> Self), "Tagged"),
            "no box to hand over"
        );
    }

    #[test]
    fn a_shared_receiver_is_handed_a_clone_of_the_pointer_marked_for_it() {
        let rc: Signature = parse_quote!(fn spawn(self: Rc<Self>) -> u32);
        let arc: Signature = parse_quote!(fn spawn(self: Arc<Self>) -> u32);
        assert_eq!(refusal(rc.clone(), "Counted"), "none");
        assert_eq!(refusal(arc.clone(), "Cloned"), "none");
        assert_eq!(
            refusal(arc.clone(), "DynCloned"),
            "none",
            "a trait object behind the pointer is handed the clone as well"
        );
        assert_eq!(
            refusal(rc.clone(), "Cloned"),
            "no pointer to clone",
            "an `Arc` is no `Rc`"
        );
        assert_eq!(refusal(arc.clone(), "Counted"), "no pointer to clone");
        for variant in [
            "Unmarked", "Held", "Plain", "Boxed", "Shared", "Routed", "Named",
        ] {
            assert_eq!(
                refusal(arc.clone(), variant),
                "no pointer to clone",
                "`{variant}` has no `Arc` marked `clone`"
            );
        }
        assert_eq!(
            refusal(
                parse_quote!(fn spawn(self: Arc<Self>, other: &Self) -> u32),
                "Cloned"
            ),
            "none",
            "a `Self` argument by reference is matched beside it"
        );
    }

    #[test]
    fn a_shared_receiver_is_refused_after_what_its_other_arguments_ask() {
        assert_eq!(
            refusal(
                parse_quote!(fn spawn(self: Arc<Self>, other: &mut Self) -> u32),
                "Shared"
            ),
            "shared pointer borrowed mutably"
        );
        assert_eq!(
            refusal(
                parse_quote!(fn spawn(self: Arc<Self>, other: Self) -> u32),
                "Cloned"
            ),
            "moved out of a pointer",
            "a `Self` argument by value moves out of the pointer it is matched through"
        );
        assert_eq!(
            refusal(
                parse_quote!(fn spawn(self: Arc<Self>) -> u32 where Self: Sized),
                "DynCloned"
            ),
            "trait object"
        );
    }

    #[test]
    fn a_shared_receivers_boxed_future_is_forwarded_inside_a_future_of_its_own() {
        let subject = shapes();
        let entries = subject.read().unwrap();
        let future = |signature: Signature| {
            let plan = plan(&signature, &subject, &entries);
            let shape = match &plan.future {
                None => String::from("none"),
                Some(FutureShape::Opaque) => String::from("opaque"),
                Some(FutureShape::Boxed(path)) => format!("boxed by {}", path.to_token_stream()),
            };
            (shape, plan.awaited)
        };
        let boxed = |text: &str| (format!("boxed by {text}"), true);
        for receiver in ["Rc", "Arc"] {
            let kept: Signature = syn::parse_str(&format!(
                "fn start(self: {receiver}<Self>, delay: u32) -> Pin<Box<dyn Future<Output = u32> + Send + 'async_trait>>"
            ))
            .unwrap();
            assert_eq!(
                future(kept),
                boxed("Box"),
                "a future kept as it is is forwarded inside one of its own under `self: {receiver}<Self>`"
            );
            let converted: Signature = syn::parse_str(&format!(
                "fn start(self: {receiver}<Self>) -> ::core::pin::Pin<std::boxed::Box<dyn Future<Output = Self>>>"
            ))
            .unwrap();
            assert_eq!(
                future(converted),
                boxed("std :: boxed :: Box"),
                "a converted future is boxed with the `Box` the signature names"
            );
            let plain: Signature =
                syn::parse_str(&format!("fn start(self: {receiver}<Self>) -> u32")).unwrap();
            assert_eq!(future(plain), (String::from("none"), false));
            let opaque: Signature = syn::parse_str(&format!(
                "fn start(self: {receiver}<Self>) -> impl Future<Output = u32>"
            ))
            .unwrap();
            assert_eq!(future(opaque), (String::from("opaque"), true));
            let pinned_reference: Signature = syn::parse_str(&format!(
                "fn start(self: {receiver}<Self>) -> Pin<&'static mut u32>"
            ))
            .unwrap();
            assert_eq!(
                future(pinned_reference),
                (String::from("none"), false),
                "a pinned value that is no boxed future is returned as it is"
            );
        }
        assert_eq!(
            future(parse_quote!(
                fn start(&self) -> Pin<Box<dyn Future<Output = u32> + Send + '_>>
            )),
            (String::from("none"), false),
            "under a reference the payload's future is returned as it is"
        );
        assert_eq!(
            future(parse_quote!(
                fn start(self: Box<Self>) -> Pin<Box<dyn Future<Output = u32>>>
            )),
            (String::from("none"), false),
            "under `self: Box<Self>` the payload's future is returned as it is"
        );
    }

    #[test]
    fn a_shared_receiver_is_matched_through_its_pointer() {
        let subject = shapes();
        let entries = subject.read().unwrap();
        for signature in [
            parse_quote!(fn spawn(self: Rc<Self>) -> u32),
            parse_quote!(fn spawn(self: Arc<Self>) -> u32),
        ] {
            let plan = plan(&signature, &subject, &entries);
            assert!(!plan.by_place, "the pointer is matched, not a place");
            assert_eq!(
                plan.scrutinee(site()).to_string(),
                quote::quote!(&*self).to_string()
            );
        }
        let beside = plan(
            &parse_quote!(fn same(self: Arc<Self>, other: &Self) -> bool),
            &subject,
            &entries,
        );
        assert_eq!(
            beside.scrutinee(site()).to_string(),
            quote::quote!((&*self, other)).to_string(),
            "a `Self` argument is matched beside it"
        );
        let conditional: Subject = parse_quote! {
            enum Any {
                #[cfg(unix)]
                #[dispatch(deref, clone)]
                Unix(Arc<Circle>),
            }
        };
        let entries = conditional.read().unwrap();
        let place = plan(
            &parse_quote!(fn spawn(self: Arc<Self>) -> u32),
            &conditional,
            &entries,
        );
        assert!(place.by_place && place.may_be_empty);
        assert_eq!(
            place.scrutinee(site()).to_string(),
            quote::quote!(*&*self).to_string(),
            "an enum that may be empty is matched as the place the pointer lends"
        );
    }

    /// The error `signature` is read with on the path `way_out` names, in
    /// the block with the header given, with the trait's default offered
    /// when the method is `provided`.
    fn unread(
        signature: Signature,
        way_out: WayOut,
        block: Option<&str>,
        provided: bool,
    ) -> String {
        let subject = shapes();
        let entries = subject.read().unwrap();
        let mut signature = signature;
        let ident = signature.ident.clone();
        let read = MethodPlan::read(
            &mut signature,
            ArgumentNames::WrittenOrGenerated,
            SelfArguments::Dispatch,
            None,
            &ReturnSite {
                method: &ident,
                subject: subject.ident(),
                one_target: subject.has_one_target(),
                way_out,
                default: block.filter(|_| provided).map(|header| (&ident, header)),
                block,
            },
            None,
            &entries,
            None,
        );
        match read {
            Ok(_) => panic!("expected an error"),
            Err(error) => error.to_string(),
        }
    }

    /// The ways out a sentence about a signature no arm is written for
    /// offers, with the case that draws each: a required method of a
    /// trait, a provided one, a marked method with a body in a block, and
    /// an inherent method with and without a body.
    fn ways_out() -> [(WayOut, Option<&'static str>, bool, &'static str); 5] {
        let block = Some("impl Shape for Any");
        let inherent = WayOut {
            on_trait: false,
            ..way_out()
        };
        [
            (
                way_out(),
                block,
                false,
                "write the method in a `#[whichever::dispatch] impl Shape for Any` block",
            ),
            (
                way_out(),
                block,
                true,
                "leave it to the trait's default with `#[dispatch(default)] fn {method}(..);` in a `#[whichever::dispatch] impl Shape for Any` block, or write it there",
            ),
            (
                WayOut {
                    has_body: true,
                    ..way_out()
                },
                block,
                true,
                "drop its `#[dispatch(..)]`, and the body handles every variant",
            ),
            (inherent, None, false, "give it a body"),
            (
                WayOut {
                    has_body: true,
                    ..inherent
                },
                None,
                false,
                "drop its `#[dispatch(..)]`, and the body handles every variant",
            ),
        ]
    }

    #[test]
    fn a_receiver_that_is_not_forwarded_is_named_with_its_method_and_way_out() {
        let receivers = "the receivers are `self`, `&self`, `&mut self`, `self: Box<Self>`, `self: Pin<&Self>` and `self: Pin<&mut Self>`, and `self: Rc<Self>` or `self: Arc<Self>` over a pointer marked `clone`";
        for (way_out, block, provided, expected) in ways_out() {
            let expected = expected.replace("{method}", "pinned");
            assert_eq!(
                unread(
                    parse_quote!(fn pinned(self: Pin<Box<Self>>) -> u32),
                    way_out,
                    block,
                    provided
                ),
                format!("`pinned` takes `self: Pin<Box<Self>>`, a receiver that is not forwarded; {receivers}; {expected}")
            );
        }
        assert_eq!(
            unread(
                parse_quote!(fn weak(self: Weak<Self>)),
                WayOut {
                    on_trait: false,
                    ..way_out()
                },
                None,
                false
            ),
            format!("`weak` takes `self: Weak<Self>`, a receiver that is not forwarded; {receivers}; give it a body")
        );
    }

    #[test]
    fn an_argument_that_mentions_self_elsewhere_is_named_with_its_method_and_way_out() {
        for (way_out, block, provided, expected) in ways_out() {
            let expected = expected.replace("{method}", "merge");
            assert_eq!(
                unread(
                    parse_quote!(fn merge(&self, others: Option<&Self>) -> u32),
                    way_out,
                    block,
                    provided
                ),
                format!("`merge` takes `others: Option<&Self>`, which mentions `Self` where no arm can match it: only `Self`, `&Self` and `&mut Self` arguments are forwarded; {expected}")
            );
        }
        assert_eq!(
            unread(
                parse_quote!(fn merge(&self, (left, right): (Self, u32)) -> u32),
                way_out(),
                Some("impl Shape for Any"),
                false
            ),
            "`merge` takes `(left, right): (Self, u32)`, which mentions `Self` where no arm can match it: only `Self`, `&Self` and `&mut Self` arguments are forwarded; write the method in a `#[whichever::dispatch] impl Shape for Any` block",
            "a pattern is named as the signature writes it"
        );
    }

    #[test]
    fn a_reference_receiver_over_an_enum_that_may_be_empty_matches_the_place() {
        let conditional: Subject = parse_quote! {
            enum Any {
                #[cfg(unix)]
                Unix(Circle),
                #[cfg(not(unix))]
                Other(Circle),
            }
        };
        let entries = conditional.read().unwrap();
        let read = |signature: Signature| plan(&signature, &conditional, &entries);
        let by_reference = read(parse_quote!(fn scaled(&self, by: u32) -> u32));
        assert!(by_reference.by_place && by_reference.may_be_empty);
        assert!(
            by_reference.allow_unused_when_empty(site()).is_some(),
            "a build without a variant leaves `by` unused"
        );
        assert!(read(parse_quote!(fn area(&mut self) -> u32)).by_place);
        assert!(
            !read(parse_quote!(fn area(self) -> u32)).by_place,
            "a value is matched as it is"
        );
        assert!(
            !read(parse_quote!(fn same(&self, other: &Self) -> bool)).by_place,
            "a `Self` argument is matched beside the receiver in a tuple"
        );
        assert!(read(parse_quote!(fn area(&self) -> u32))
            .allow_unused_when_empty(site())
            .is_none());
        let subject = shapes();
        let entries = subject.read().unwrap();
        let always = plan(
            &parse_quote!(fn scaled(&self, by: u32) -> u32),
            &subject,
            &entries,
        );
        assert!(!always.by_place && !always.may_be_empty);
        assert!(always.allow_unused_when_empty(site()).is_none());
    }

    /// The fallback arm a trait method `signature` over `subject` gets,
    /// with its mark's body when given, in words: the arm's value and
    /// whether the lint about an unreachable pattern is allowed, or the
    /// error.
    fn fallback(
        subject: Subject,
        signature: Signature,
        mismatch: Option<Expr>,
        body: Option<Block>,
    ) -> std::result::Result<(Option<String>, bool), String> {
        let entries = subject.read().unwrap();
        let plan = plan(&signature, &subject, &entries);
        let trait_path: Path = parse_quote!(Shape);
        let subject_path: Path = parse_quote!(Any);
        let method = signature.ident.clone();
        let options = TraitOptions {
            overrides: vec![],
            mismatch: vec![],
            routes: vec![],
            mutable_routes: vec![],
            forward: None,
        };
        // The body is the arm for the variants a named list leaves; under
        // `*` an enum's body holds the method's own arms instead, and
        // `forward` passes no rest.
        let forwarding: ForwardingOptions = syn::parse_str("A").unwrap();
        let mark = body.as_ref().map(|body| Mark {
            options: &forwarding,
            body: Some(body),
        });
        let origin = Origin::Trait {
            method: TraitMethod {
                trait_path: &trait_path,
                subject_path: &subject_path,
                declared: &signature,
                has_default: false,
                block_header: "impl Shape for Any",
                options: &options,
                mismatch,
                resolution: None,
                derived: true,
            },
            mark,
        };
        let context = ArmContext {
            kind: ArmKind::QualifiedCall {
                trait_path: &trait_path,
                method: &method,
            },
            method: &method,
            subject: subject.ident(),
            prefix: subject_path.clone(),
            lift: None,
            way_out: way_out(),
            declared: None,
            site: site(),
        };
        let rest = origin.mark().and_then(|mark| mark.body);
        match plan.fallback_for(&entries, &subject, &origin, rest, &context) {
            Ok(Fallback {
                arm,
                allow_unreachable,
            }) => Ok((arm.map(|arm| arm.value.to_string()), allow_unreachable)),
            Err(error) => Err(error.to_string()),
        }
    }

    #[test]
    fn the_rest_is_the_marks_body_the_mismatch_or_nothing() {
        let two: Subject = parse_quote!(
            enum Any {
                A(Circle),
                B(Square),
            }
        );
        let same: Signature = parse_quote!(fn same(&self, other: &Self) -> bool);
        let area: Signature = parse_quote!(fn area(&self) -> u32);
        assert_eq!(
            fallback(two.clone(), area.clone(), None, Some(parse_quote!({ 0 }))),
            Ok((Some(quote::quote!({ 0 }).to_string()), false)),
            "a marked method's body answers for the rest"
        );
        assert_eq!(fallback(two.clone(), area, None, None), Ok((None, false)));
        assert_eq!(
            fallback(two.clone(), same.clone(), Some(parse_quote!(false)), None),
            Ok((Some("false".to_owned()), false))
        );
        let error = fallback(two, same.clone(), None, None).unwrap_err();
        assert!(
            error.starts_with(
                "`same` takes `Self` arguments; give the result for two different variants"
            ),
            "{error}"
        );
        let one: Subject = parse_quote!(
            enum Any {
                A(Circle),
            }
        );
        assert_eq!(
            fallback(one, same.clone(), None, None),
            Ok((None, false)),
            "one variant always compiled in has no second to meet"
        );
        let conditional: Subject = parse_quote!(
            enum Any {
                A(Circle),
                #[cfg(unix)]
                B(Square),
            }
        );
        assert_eq!(
            fallback(conditional, same, Some(parse_quote!(false)), None),
            Ok((Some("false".to_owned()), true)),
            "the arm is unreachable in a build without `B`"
        );
    }

    /// Reads `call`, written as in `call = forward(..)`, against the
    /// parameters of `signature` after its receiver.
    fn handed(signature: &Signature, call: &[&str]) -> Result<Handed> {
        let call: Vec<Ident> = call
            .iter()
            .map(|name| Ident::new(name, Span::call_site()))
            .collect();
        let called = Ident::new("forward", Span::call_site());
        let skip = usize::from(signature.receiver().is_some());
        Handed::read(&call, &called, &signature.ident, &typed(signature, skip))
    }

    /// The names of `idents`, in order.
    fn names<'a>(idents: impl IntoIterator<Item = &'a Ident>) -> Vec<String> {
        idents.into_iter().map(Ident::to_string).collect()
    }

    #[test]
    fn a_call_written_in_full_keeps_its_order_and_its_repeats() {
        let signature: Signature =
            parse_quote!(fn pair(&self, left: u32, right: u32, unused: u8) -> u32);
        let read = handed(&signature, &["right", "left", "left"]).unwrap();
        assert_eq!(
            names(read.arguments.iter().map(|(binding, _)| binding)),
            ["right", "left", "left"]
        );
        assert_eq!(
            read.arguments
                .iter()
                .map(|(_, index)| *index)
                .collect::<Vec<_>>(),
            [1, 0, 0],
            "each argument carries the index of the parameter it names"
        );
        assert_eq!(names(&read.kept), ["unused"]);
        let none = handed(&signature, &[]).unwrap();
        assert!(
            none.arguments.is_empty(),
            "`call = name()` hands on nothing"
        );
        assert_eq!(names(&none.kept), ["left", "right", "unused"]);
        let all = handed(&signature, &["left", "right", "unused"]).unwrap();
        assert!(all.kept.is_empty());
        let free: Signature = parse_quote!(fn make(scale: f32, bias: f32) -> Self);
        let read = handed(&free, &["bias"]).unwrap();
        assert_eq!(
            read.arguments
                .iter()
                .map(|(binding, index)| (binding.to_string(), *index))
                .collect::<Vec<_>>(),
            [("bias".to_owned(), 1)],
            "a function without a receiver counts its parameters from the first"
        );
        assert_eq!(names(&read.kept), ["scale"]);
    }

    #[test]
    fn a_parameter_the_call_leaves_out_may_be_any_pattern() {
        let signature: Signature = parse_quote!(
            fn forward(
                &self,
                operands: &[u32],
                (scale, bias): (f32, f32),
                Point { x, y: height }: Point,
                whole @ (first, _): (u8, u8),
                [head, ref tail @ ..]: [u8; 3],
                _: u8,
            ) -> u32
        );
        let read = handed(&signature, &["operands"]).unwrap();
        assert_eq!(
            names(read.arguments.iter().map(|(binding, _)| binding)),
            ["operands"]
        );
        assert_eq!(
            names(&read.kept),
            ["scale", "bias", "x", "height", "whole", "first", "head", "tail"],
            "every binding of a left-out pattern is kept, and a wildcard binds none"
        );
        let whole = handed(&signature, &["whole"]).unwrap();
        assert_eq!(
            whole.arguments[0].1, 3,
            "a parameter bound to a name beside its pattern is named by it"
        );
        assert!(!names(&whole.kept).contains(&"first".to_owned()));
    }

    #[test]
    fn an_argument_that_names_no_parameter_says_what_the_method_takes() {
        let opening = |argument: &str, method: &str| {
            format!("`{argument}` is not a parameter of `{method}`, and `call = forward(..)` hands on the method's parameters by name; ")
        };
        let error = |signature: &Signature, call: &[&str]| match handed(signature, call) {
            Ok(_) => panic!("expected an error"),
            Err(error) => error.to_string(),
        };
        let misspelt: Signature =
            parse_quote!(fn misspelt(&self, operands: &[u32], slots: &[u32]) -> u32);
        assert_eq!(
            error(&misspelt, &["operand"]),
            opening("operand", "misspelt") + "did you mean `operands`?"
        );
        let far: Signature = parse_quote!(fn far(&self, operands: &[u32], slots: &[u32]) -> u32);
        assert_eq!(
            error(&far, &["inputs"]),
            opening("inputs", "far") + "`far` takes `operands` and `slots`"
        );
        assert_eq!(
            error(&far, &["operands", "inputs"]),
            opening("inputs", "far") + "`far` takes `operands` and `slots`",
            "the first argument that names nothing is the one reported"
        );
        let pattern: Signature =
            parse_quote!(fn pattern(&self, operands: &[u32], (scale, bias): (f32, f32)) -> u32);
        assert_eq!(
            error(&pattern, &["scale"]),
            opening("scale", "pattern")
                + "`scale` is part of one written as a pattern, which has no name of its own"
        );
        let close_but_bound: Signature =
            parse_quote!(fn close(&self, scales: f32, (scale, bias): (f32, f32)) -> u32);
        assert_eq!(
            error(&close_but_bound, &["scale"]),
            opening("scale", "close")
                + "`scale` is part of one written as a pattern, which has no name of its own",
            "a name a pattern binds is said before a close name"
        );
        let nothing: Signature = parse_quote!(fn m(&self) -> u32);
        assert_eq!(
            error(&nothing, &["x"]),
            opening("x", "m") + "`m` has none to hand on"
        );
        let only_patterns: Signature = parse_quote!(fn m(&self, (a, b): (u8, u8)) -> u32);
        assert_eq!(
            error(&only_patterns, &["c"]),
            opening("c", "m") + "`m` has none to hand on"
        );
    }

    #[test]
    fn a_plan_over_a_call_written_in_full_matches_the_self_it_hands_on() {
        // A struct's inherent method matches a `Self` beside the receiver.
        let subject: Subject = parse_quote!(
            struct Gauge(Level);
        );
        let entries = subject.read().unwrap();
        let mut signature: Signature = parse_quote!(
            fn blend(&self, weight: f32, other: &Self, ignored: &Self, (r, g): (u8, u8)) -> u32
        );
        let method = signature.ident.clone();
        let call: Call = syn::parse_str("mix(other, weight)").unwrap();
        let read = MethodPlan::read(
            &mut signature,
            ArgumentNames::WrittenOrGenerated,
            SelfArguments::Dispatch,
            None,
            &ReturnSite {
                method: &method,
                subject: subject.ident(),
                one_target: subject.has_one_target(),
                way_out: way_out(),
                default: None,
                block: None,
            },
            None,
            &entries,
            Some(&call),
        );
        let plan = match read {
            Ok(plan) => plan,
            Err(error) => panic!("a plan: {error}"),
        };
        assert_eq!(names(&plan.arguments), ["other", "weight"]);
        assert_eq!(
            plan.same_variant
                .iter()
                .map(|(position, _)| *position)
                .collect::<Vec<_>>(),
            [0],
            "a `Self` the call names is matched beside the receiver, by its place in the call"
        );
        assert_eq!(
            names(&plan.kept),
            ["ignored", "r", "g"],
            "a `Self` the call leaves out is the method's own"
        );
    }
}
