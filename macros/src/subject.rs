//! The subject an impl is written for, an enum over implementors or a struct
//! wrapping one; its entries, the variants or fields as they are read; and
//! the targets its methods forward to.
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote_spanned, ToTokens};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::visit_mut::{self, VisitMut};
use syn::{
    parse_quote_spanned, Attribute, Error, Field, Fields, GenericParam, Ident, Index, Item,
    ItemEnum, ItemStruct, Member, Path, Result, Type, Variant,
};

use crate::options::{
    closest, is_dispatch_attribute, recover_conditional_marks, trait_key, Carries, Position,
    TargetOptions, TryFromForms,
};
use crate::route::Route;
use crate::shape::{bare_ident, is_self, pointee, Access, Pointer, SharedPointer};
use crate::site::Site;
use crate::spelling;
use crate::words::Words;

/// The item an impl is written for: an enum over implementors, or a struct
/// wrapping one.
#[derive(Clone)]
pub(crate) enum Subject {
    Enum(ItemEnum),
    Struct(ItemStruct),
}

impl Subject {
    pub(crate) fn ident(&self) -> &Ident {
        match self {
            Subject::Enum(item) => &item.ident,
            Subject::Struct(item) => &item.ident,
        }
    }

    pub(crate) fn generics(&self) -> &syn::Generics {
        match self {
            Subject::Enum(item) => &item.generics,
            Subject::Struct(item) => &item.generics,
        }
    }

    pub(crate) fn attrs_mut(&mut self) -> &mut Vec<Attribute> {
        match self {
            Subject::Enum(item) => &mut item.attrs,
            Subject::Struct(item) => &mut item.attrs,
        }
    }

    /// Returns whether two values of the subject can hold different
    /// targets, so that a method taking `Self` arguments needs an arm for
    /// the mismatch. Two values of a struct always hold the same field.
    pub(crate) fn can_mismatch(&self) -> bool {
        matches!(self, Subject::Enum(_))
    }

    /// Returns whether the subject gets `From` and `TryFrom` impls: an enum
    /// converts from and into its payloads, a struct does not.
    pub(crate) fn has_conversions(&self) -> bool {
        matches!(self, Subject::Enum(_))
    }

    /// Returns whether every value of the subject holds the one target a
    /// struct's field is, so that the `match` over it has one arm.
    pub(crate) fn has_one_target(&self) -> bool {
        matches!(self, Subject::Struct(_))
    }

    /// Returns the words a sentence about the subject speaks: an enum's,
    /// with its variants, or a struct's, with its field.
    pub(crate) fn words(&self) -> Words {
        match self {
            Subject::Enum(_) => Words::Enum,
            Subject::Struct(_) => Words::Struct,
        }
    }

    /// Returns what the subject's targets are called in messages.
    pub(crate) fn target_noun(&self) -> &'static str {
        self.words().target()
    }

    /// Returns the subject with `field` naming `home` as well, as `home`
    /// spells its trait. A home that finds its trait on a field in another
    /// spelling says so, and hands the struct on as it was meant, so that
    /// the impl goes to that field and the sentence stands alone.
    pub(crate) fn naming(&self, field: &Ident, home: &Path) -> Self {
        let mut subject = self.clone();
        if let Subject::Struct(item) = &mut subject {
            let found = item
                .fields
                .iter_mut()
                .enumerate()
                .find(|(index, candidate)| match &candidate.ident {
                    Some(ident) => ident == field,
                    None => *field == format!("_{index}"),
                });
            if let Some((_, found)) = found {
                found
                    .attrs
                    .push(parse_quote_spanned!(field.span() => #[dispatch(#home)]));
            }
        }
        subject
    }

    /// Reads the marks written under `cfg_attr` on the variants, their
    /// fields, or the struct's fields as they were meant, and returns the
    /// sentence for each.
    pub(crate) fn recover_conditional_marks(&mut self) -> Vec<Error> {
        let mut errors = vec![];
        match self {
            Subject::Enum(item) => {
                for variant in &mut item.variants {
                    errors.extend(recover_conditional_marks(
                        &mut variant.attrs,
                        Carries::Variant,
                    ));
                    for field in &mut variant.fields {
                        errors.extend(recover_conditional_marks(
                            &mut field.attrs,
                            Carries::Variant,
                        ));
                    }
                }
            }
            Subject::Struct(item) => {
                for field in &mut item.fields {
                    errors.extend(recover_conditional_marks(&mut field.attrs, Carries::Field));
                }
            }
        }
        errors
    }

    /// Returns the subject without the `#[dispatch]` attributes on its
    /// variants, their fields, or its fields.
    pub(crate) fn without_inner_attributes(mut self) -> Self {
        match &mut self {
            Subject::Enum(item) => {
                for variant in &mut item.variants {
                    variant
                        .attrs
                        .retain(|attribute| !is_dispatch_attribute(attribute));
                    for field in &mut variant.fields {
                        field
                            .attrs
                            .retain(|attribute| !is_dispatch_attribute(attribute));
                    }
                }
            }
            Subject::Struct(item) => {
                for field in &mut item.fields {
                    field
                        .attrs
                        .retain(|attribute| !is_dispatch_attribute(attribute));
                }
            }
        }
        self
    }

    /// Reads the subject: every variant of the enum, or every field of the
    /// struct. A variant that is not `Name(Payload)` is an entry too, so
    /// that the methods which do not forward to it can tell.
    pub(crate) fn read(&self) -> Result<Entries<'_>> {
        match self {
            Subject::Enum(item) => Ok(Entries {
                subject: self,
                entries: item
                    .variants
                    .iter()
                    .map(variant_entry)
                    .collect::<Result<_>>()?,
                marks: None,
            }),
            Subject::Struct(item) => {
                let count = item.fields.len();
                let mut entries = vec![];
                let mut marks = vec![];
                for (index, field) in item.fields.iter().enumerate() {
                    let options = TargetOptions::read(&field.attrs, Position::StructField)?;
                    entries.push(field_entry(member_of(field, index), field, &options, count));
                    marks.push(Marks {
                        marked: field.attrs.iter().any(is_dispatch_attribute),
                        traits: options.traits,
                    });
                }
                Ok(Entries {
                    subject: self,
                    entries,
                    marks: Some(marks),
                })
            }
        }
    }
}

impl Parse for Subject {
    fn parse(input: ParseStream) -> Result<Self> {
        match input.parse::<Item>()? {
            Item::Enum(item) => Ok(Subject::Enum(item)),
            Item::Struct(item) => Ok(Subject::Struct(item)),
            other => Err(Error::new_spanned(other, "expected an enum or a struct")),
        }
    }
}

impl ToTokens for Subject {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self {
            Subject::Enum(item) => item.to_tokens(tokens),
            Subject::Struct(item) => item.to_tokens(tokens),
        }
    }
}

/// The entries of a subject as read: every variant of an enum, or the
/// fields of a struct, each a target when it holds a payload.
pub(crate) struct Entries<'a> {
    subject: &'a Subject,
    entries: Vec<Entry>,
    /// What each field of a struct is marked with, in the fields' order,
    /// until one field is chosen for a trait; nothing on an enum.
    marks: Option<Vec<Marks>>,
}

/// How a field's trait spells the trait of a home another way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Respelt {
    /// The one name with more or fewer path segments in front, or with or
    /// without its generic arguments.
    Path,
    /// The same path in front of a name within a typo of the home's.
    Typo,
}

/// What a struct's field is marked with.
struct Marks {
    /// Whether the field carries `#[dispatch]` in any form.
    marked: bool,
    /// The traits the field is named the target of, `#[dispatch(Rom)]`.
    traits: Vec<Path>,
}

impl<'a> Entries<'a> {
    /// Returns the sentence of every `clone` that is not written as it has
    /// to be, on the word: one beside no `deref`, since the pointer it
    /// speaks of is the one `deref` reaches the target through, and one on
    /// a payload that is no `Rc` and no `Arc` by the name its type ends in,
    /// which is how the pointer's kind is read. Neither rejects the
    /// subject, see `CloneMark`, so the sentence stands alone; it is told
    /// once, where the subject is.
    pub(crate) fn misplaced_clones(&self) -> Vec<Error> {
        self.entries
            .iter()
            .filter_map(|entry| match &entry.holds {
                Holds::Payload {
                    ty,
                    clone: Some(mark),
                    ..
                } => Some((ty, mark)),
                _ => None,
            })
            .filter(|(ty, mark)| mark.is_misplaced(ty))
            .map(|(ty, CloneMark { key, beside_deref })| {
                if !beside_deref {
                    return Error::new(
                        key.span(),
                        "`clone` goes with `deref`: a method that takes `self: Rc<Self>` or `self: Arc<Self>` is handed a clone of the pointer `deref` reaches the target through; write `#[dispatch(deref, clone)]`",
                    );
                }
                Error::new(
                    key.span(),
                    format!("`clone` hands a method that takes `self: Rc<Self>` or `self: Arc<Self>` a clone of the pointer it is written on, which is read by the name its type ends in, and `{}` ends in neither; drop `clone`, or spell the pointer `Rc<..>` or `Arc<..>`", spelling::spelled(ty)),
                )
            })
            .collect()
    }

    /// Returns the entries of a struct whose fields choose no one field
    /// for a trait: none, for an impl that is written around no field.
    pub(crate) fn none(subject: &'a Subject) -> Self {
        Self {
            subject,
            entries: vec![],
            marks: None,
        }
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, Entry> {
        self.entries.iter()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the targets among the entries, each with the route its
    /// variant or field gives.
    pub(crate) fn targets(&self) -> Vec<Target<'_>> {
        self.entries.iter().filter_map(Entry::target).collect()
    }

    /// Returns the entries `trait_path` is forwarded to: every variant of
    /// an enum, or the one field of a struct that names the trait,
    /// `#[dispatch(Rom)] rom: Rom`; else the one marked bare, `#[dispatch]`,
    /// which every trait not named elsewhere goes to; else its one field.
    pub(crate) fn for_trait(mut self, trait_path: &Path) -> Result<Self> {
        let Some(marks) = self.marks.take() else {
            return Ok(self);
        };
        let chosen = self.chosen(&marks, Some(trait_path))?;
        let entry = self.entries.swap_remove(chosen);
        self.entries = vec![entry];
        Ok(self)
    }

    /// Returns the targets `*` names: every one of an enum, or of the one
    /// field a trait is forwarded to; and among all the fields of a
    /// struct, which an inherent block sees, the field marked bare or its
    /// one field, or the error for a struct that has neither.
    pub(crate) fn star(&self) -> Result<Vec<Target<'_>>> {
        let Some(marks) = &self.marks else {
            return Ok(self.targets());
        };
        let chosen = self.chosen(marks, None)?;
        Ok(self.entries[chosen].target().into_iter().collect())
    }

    /// Returns the index of the struct's field `trait_path` is forwarded
    /// to, or without a trait the field that stands for the struct.
    fn chosen(&self, marks: &[Marks], trait_path: Option<&Path>) -> Result<usize> {
        let Subject::Struct(item) = self.subject else {
            unreachable!("only a struct's fields are marked")
        };
        let field = |index: usize| {
            item.fields
                .iter()
                .nth(index)
                .expect("every mark is a field's")
        };
        let marked: Vec<usize> = (0..marks.len())
            .filter(|index| marks[*index].marked)
            .collect();
        let bare: Vec<usize> = marked
            .iter()
            .copied()
            .filter(|index| marks[*index].traits.is_empty())
            .collect();
        let wanted = trait_path.map(trait_key);
        let same_trait = |path: &Path| {
            wanted
                .as_ref()
                .is_some_and(|wanted| *wanted == trait_key(path))
        };
        let named: Vec<usize> = marked
            .iter()
            .copied()
            .filter(|index| marks[*index].traits.iter().any(same_trait))
            .collect();
        if let [_, second, ..] = bare.as_slice() {
            return Err(Error::new_spanned(
                field(*second),
                "only one field can be the target of every trait not named elsewhere; name the traits on the others",
            ));
        }
        if let [_, second, ..] = named.as_slice() {
            let trait_ident = trait_path
                .and_then(|path| path.segments.last())
                .expect("named a trait");
            return Err(Error::new_spanned(
                field(*second),
                format!(
                    "`{}` is named on two fields; one is its target",
                    trait_ident.ident
                ),
            ));
        }
        match (marks.len(), named.first(), bare.first()) {
            (0, _, _) => Err(Error::new_spanned(
                &item.ident,
                "a dispatch struct needs a field to forward to",
            )),
            (_, Some(named), _) => Ok(*named),
            (_, None, Some(bare)) => Ok(*bare),
            (1, None, None) => Ok(0),
            // Under `*` with no trait, several fields each naming their traits
            // and none marked bare name no field; the method names one.
            (_, None, None) if trait_path.is_none() && !marked.is_empty() => {
                Err(Error::new_spanned(
                    &item.ident,
                    format!(
                        "`{}` names traits on its fields and marks none bare, so `*` names no field; mark the field to forward to with `#[dispatch]`, or name it on the method, `#[dispatch(field)]`",
                        item.ident
                    ),
                ))
            }
            (_, None, None) => {
                let about = match trait_path.and_then(|path| path.segments.last()) {
                    Some(segment) => format!(" `{}` to", segment.ident),
                    None => String::new(),
                };
                // A bare mark forwards to the field itself, and a field
                // spelled as a pointer is more often there for what it
                // points at, which is another mark.
                let pointer = item
                    .fields
                    .iter()
                    .enumerate()
                    .find(|(_, field)| points_at_a_target(&field.ty))
                    .map(|(index, field)| member_of(field, index));
                let deref = match pointer {
                    Some(member) => format!(
                        ", or with `#[dispatch(deref)]` to forward to what a pointer such as `{}` points at",
                        member.to_token_stream()
                    ),
                    None => String::new(),
                };
                Err(Error::new_spanned(
                    &item.ident,
                    format!(
                        "`{}` has several fields; mark the one to forward{about} with `#[dispatch]`{deref}, or name the trait on it, `#[dispatch(Trait)]`",
                        item.ident
                    ),
                ))
            }
        }
    }

    /// Marks the entries as those of a restatement: a struct restated on
    /// behalf of another crate lists the fields its impls forward to, and
    /// the real struct may have more, which its patterns leave to `..`. An
    /// enum's restatement lists every variant, as its `match` has to, and
    /// each variant as it is.
    pub(crate) fn restated(&mut self) {
        for entry in &mut self.entries {
            if let Holds::Payload { place, .. } = &mut entry.holds {
                if matches!(place.holder, Holder::Struct) {
                    place.open = true;
                }
            }
        }
    }

    /// Spells the payloads with the names `renaming` gives the subject's
    /// parameters: a partial block's header may name them as it likes,
    /// `impl<U> Trait for Kind<U>` over `enum Kind<T>`.
    pub(crate) fn rename(&mut self, renaming: &mut impl VisitMut) {
        for entry in &mut self.entries {
            if let Holds::Payload { ty, .. } = &mut entry.holds {
                renaming.visit_type_mut(ty);
            }
        }
    }

    /// Gives the variants `routes` name a trait's own routes, `via(Variant
    /// = ..)`, over the ones they give themselves, and the variants
    /// `mutable` names the trait's own routes for a mutable borrow,
    /// `via_mut(Variant = ..)`; returns the error for each route that names
    /// no variant. A trait's route replaces both of a variant's own, so
    /// that the two it follows are the trait's to say.
    pub(crate) fn route(
        &mut self,
        routes: &[(Ident, Route)],
        mutable: &[(Ident, Route)],
    ) -> Vec<Error> {
        let mut errors = vec![];
        for (variant, route) in routes {
            match self.routes_of(variant) {
                Some((own, own_mutable)) => {
                    *own = route.clone();
                    *own_mutable = None;
                }
                None => errors.push(self.no_such_target(variant)),
            }
        }
        for (variant, route) in mutable {
            match self.routes_of(variant) {
                Some((_, own_mutable)) => *own_mutable = Some(route.clone()),
                None => errors.push(self.no_such_target(variant)),
            }
        }
        errors
    }

    /// Returns the routes of the variant or field `name`, to set.
    fn routes_of(&mut self, name: &Ident) -> Option<(&mut Route, &mut Option<Route>)> {
        self.entries
            .iter_mut()
            .find_map(|entry| match &mut entry.holds {
                Holds::Payload { route, mutable, .. } if entry.ident == *name => {
                    Some((route, mutable))
                }
                _ => None,
            })
    }

    /// Returns the error for a route keyed by `name`, which is no variant
    /// or field the trait is forwarded to.
    fn no_such_target(&self, name: &Ident) -> Error {
        let subject = self.subject.ident();
        let message = match self.forwarded_elsewhere(name) {
            Some(kept) => format!("`{name}` is a field of `{subject}`, but this trait is forwarded to `{kept}`, which is the field its route goes through; name the trait on `{name}`, `#[dispatch(Trait)]`, to forward it there"),
            None => format!(
                "`{subject}` has no {} `{name}` to route through",
                self.subject.target_noun()
            ),
        };
        Error::new(name.span(), message)
    }

    /// Returns the field that names the trait of `home` in another
    /// spelling, with the trait as the field spells it and how. A trait is
    /// forwarded to the field that names it as its impl's home spells it,
    /// the struct's attribute or a partial impl block's header, and a macro
    /// cannot resolve names, so another spelling is another trait: the home
    /// finds no field and the field's mark is the target of nothing. That
    /// is undecidable in general, a field's trait the struct's attributes
    /// do not name being a partial block's, which the struct does not see;
    /// what can be told is one name spelled two ways, and a name within a
    /// typo of the home's on the same path, where the struct has another
    /// field the trait would go to instead. `dispatched` are the traits the
    /// struct's own attributes name, whose fields are spoken for.
    pub(crate) fn spelt_otherwise(
        &self,
        home: &Path,
        dispatched: &[&Path],
    ) -> Option<(&Ident, &Path, Respelt)> {
        let traits = self.field_traits();
        let key = trait_key(home);
        if traits.iter().any(|(_, path)| trait_key(path) == key) {
            return None;
        }
        let unclaimed = |path: &Path| {
            let spelled = trait_key(path);
            !dispatched.iter().any(|known| trait_key(known) == spelled)
        };
        if let Some((field, path)) = traits
            .iter()
            .find(|(_, path)| unclaimed(path) && same_name(path, home))
        {
            return Some((field, path, Respelt::Path));
        }
        // The one field of a struct takes every trait, so a typo on it
        // sends nothing elsewhere.
        if self.entries.len() < 2 {
            return None;
        }
        traits
            .into_iter()
            .find(|(_, path)| unclaimed(path) && misspelt(path, home))
            .map(|(field, path)| (field, path, Respelt::Typo))
    }

    /// Returns the field the trait is forwarded to when `name` is another
    /// field of the struct, one `for_trait` left out: a sentence about it
    /// says where the trait goes, where one about a name the struct lacks
    /// says so.
    pub(crate) fn forwarded_elsewhere(&self, name: &Ident) -> Option<&Ident> {
        let Subject::Struct(item) = self.subject else {
            return None;
        };
        if self.marks.is_some() {
            return None;
        }
        let [kept] = self.entries.as_slice() else {
            return None;
        };
        let is_field = item
            .fields
            .iter()
            .enumerate()
            .any(|(index, field)| match &field.ident {
                Some(ident) => ident == name,
                None => *name == format!("_{index}"),
            });
        (is_field && kept.ident != *name).then_some(&kept.ident)
    }

    /// Returns the traits the struct's fields name, with the field each is
    /// named on.
    pub(crate) fn field_traits(&self) -> Vec<(&Ident, &Path)> {
        let Some(marks) = &self.marks else {
            return vec![];
        };
        self.entries
            .iter()
            .zip(marks)
            .flat_map(|(entry, marks)| marks.traits.iter().map(move |path| (&entry.ident, path)))
            .collect()
    }

    /// Returns the errors of the entries no method can forward to, each
    /// under its own `cfg`, so that a variant compiled out is no error, and
    /// under `builds`, the `#[cfg]` of the builds in which something
    /// forwards to every variant, when that is not every build.
    pub(crate) fn shape_errors(&self, builds: Option<&TokenStream2>) -> TokenStream2 {
        self.entries
            .iter()
            .filter_map(|entry| {
                let error = entry.unforwardable()?.error.to_compile_error();
                let cfgs = &entry.cfgs;
                Some(quote_spanned! { entry.ident.span() => #builds #(#cfgs)* #error })
            })
            .collect()
    }
}

/// A variant of the enum, or a field of the struct.
pub(crate) struct Entry {
    /// The variant's name, or the field's name; an unnamed field is
    /// `_<index>`.
    pub(crate) ident: Ident,
    pub(crate) cfgs: Vec<Attribute>,
    /// Whether the variant or field is `#[deprecated]`, so that the arms
    /// and the conversions that name it are written under
    /// `#[allow(deprecated)]`, as a hand writes them.
    pub(crate) deprecated: bool,
    pub(crate) holds: Holds,
}

/// What an entry holds.
// Short-lived and few; the size difference does not matter here.
#[allow(clippy::large_enum_variant)]
pub(crate) enum Holds {
    /// One payload a method can forward to.
    Payload {
        place: Place,
        ty: Type,
        /// How an arm reaches the value the trait is called on from the
        /// payload, as the variant or field says: the payload itself, what
        /// it dereferences to, a field, or what a method returns.
        route: Route,
        /// How an arm that borrows that value mutably reaches it, where
        /// the variant or field names another route for it, `via_mut`.
        mutable: Option<Route>,
        /// Where the variant or field says `clone`: the pointer `deref`
        /// reaches the target through may be cloned for a method that
        /// takes the subject in such a pointer.
        clone: Option<CloneMark>,
    },
    /// Another shape, which no method can forward to. Inherent methods
    /// leave it to their fallback body; a dispatched trait reports it,
    /// under its own `cfg`.
    Other(Unforwardable),
}

/// `clone` on a variant or a field, as it was written.
pub(crate) struct CloneMark {
    /// The word, which a sentence about it is written on.
    key: Ident,
    /// Whether it was written beside `deref`, the route whose pointer it
    /// speaks of. Beside no route at all it is read as if `deref` were
    /// there, which is what its sentence says to write, so that the target
    /// is the one that was meant and the sentence stands alone; beside
    /// another route it is read as if it were not there.
    beside_deref: bool,
}

impl CloneMark {
    /// Reads `clone`, when it is written, beside `route`, the route as the
    /// variant or field gives it, and returns it with the route to follow.
    fn beside(key: Option<Ident>, route: Option<Route>) -> (Option<Self>, Route) {
        let beside_deref = route.as_ref().is_some_and(Route::is_deref);
        let followed = match (&key, route) {
            (Some(_), None) => Route::deref(),
            (_, route) => route.unwrap_or_default(),
        };
        let mark = key.map(|key| CloneMark { key, beside_deref });
        (mark, followed)
    }

    /// Returns whether the word is one `Entries::misplaced_clones` tells
    /// about, on `payload`: written beside no `deref`, or on a payload
    /// that is no shared pointer by its name.
    fn is_misplaced(&self, payload: &Type) -> bool {
        !self.beside_deref || SharedPointer::of(payload).is_none()
    }
}

/// Why no method can forward to a variant that is not `Name(Payload)`.
pub(crate) struct Unforwardable {
    /// What the variant holds instead of one payload, as a predicate of its
    /// name: "holds no payload", "holds 2 fields, not one payload".
    pub(crate) reason: String,
    /// What follows the variant's name in the pattern a hand writes for it
    /// whatever it holds: nothing, `(..)` or ` { .. }`.
    pub(crate) rest: &'static str,
    pub(crate) error: Error,
}

impl Entry {
    /// Returns the target the entry is, reached by the route its variant
    /// or field gives; nothing for an entry that holds no payload.
    pub(crate) fn target(&self) -> Option<Target<'_>> {
        match &self.holds {
            Holds::Payload {
                place,
                ty,
                route,
                mutable,
                clone,
            } => Some(Target {
                entry: self,
                place,
                payload: ty,
                route,
                mutable: mutable.as_ref(),
                clones: clone.is_some(),
                clone_told: clone.as_ref().is_some_and(|mark| mark.is_misplaced(ty)),
            }),
            Holds::Other(_) => None,
        }
    }

    /// Returns why no method can forward to the entry, when none can.
    pub(crate) fn unforwardable(&self) -> Option<&Unforwardable> {
        match &self.holds {
            Holds::Payload { .. } => None,
            Holds::Other(unforwardable) => Some(unforwardable),
        }
    }

    /// Returns whether some build leaves the entry out.
    pub(crate) fn is_conditional(&self) -> bool {
        !self.cfgs.is_empty()
    }

    /// Returns the attributes an arm or an impl naming the entry carries:
    /// its `#[cfg]`, and `#[allow(deprecated)]` when it is deprecated, the
    /// attribute a hand writes on the arm of a deprecated variant, so that
    /// the deprecation reaches the code that names the variant and not the
    /// forwarding that has to.
    pub(crate) fn arm_attributes(&self, site: Site) -> Vec<Attribute> {
        let mut attributes = self.cfgs.clone();
        if self.deprecated {
            attributes.push(allow_deprecated(site));
        }
        attributes
    }

    /// Returns the pattern that matches the variant, or the struct,
    /// whatever it holds, binding nothing: the pattern of an arm that does
    /// not reach the payload.
    pub(crate) fn whole(&self, prefix: &Path, site: Site) -> TokenStream2 {
        let ident = &self.ident;
        match &self.holds {
            Holds::Payload {
                place:
                    Place {
                        holder: Holder::Struct,
                        ..
                    },
                ..
            } => quote_spanned!(*site => #prefix { .. }),
            _ => quote_spanned!(*site => #prefix::#ident { .. }),
        }
    }
}

/// How a target is matched and built.
pub(crate) struct Place {
    /// What holds the payload.
    pub(crate) holder: Holder,
    /// Where the payload sits in it.
    pub(crate) field: PayloadField,
    /// Whether the holder may have fields the subject does not list: a
    /// struct restated on behalf of another crate, which says what its
    /// impls forward to and is no declaration. Its pattern ends in `..`,
    /// as a hand's does over a struct it does not own.
    pub(crate) open: bool,
}

/// What holds a payload.
pub(crate) enum Holder {
    /// A variant of the enum, `Enum::Variant`, with the variant's say on
    /// the conversions.
    Variant(Conversions),
    /// The struct itself.
    Struct,
}

/// Where the payload sits in its variant or struct.
pub(crate) enum PayloadField {
    /// The one field, unnamed: `Name(payload)`, which the name builds as a
    /// path.
    Only,
    /// The one field, named: `Name { field: payload }`, which the braces
    /// build and no path does.
    OnlyNamed(Ident),
    /// One field beside others, `Name(_, payload, ..)` or `Name { field:
    /// payload, .. }`, which no value can be built around. `followed` says
    /// whether a rest pattern has fields to skip after it: an unnamed
    /// field that is the last has none, and a named field is found by its
    /// name wherever it sits, with the others always left to the rest.
    Beside { member: Member, followed: bool },
}

impl PayloadField {
    /// Returns the field `member` beside the others of `count` fields.
    fn beside(member: Member, count: usize) -> Self {
        let followed = match &member {
            Member::Named(_) => true,
            Member::Unnamed(index) => (index.index as usize) + 1 < count,
        };
        PayloadField::Beside { member, followed }
    }
}

/// A variant's part in the `From` and `TryFrom` impls.
#[derive(Clone, Copy)]
pub(crate) struct Conversions {
    /// Whether the variant takes part at all; `#[dispatch(from = false)]`
    /// leaves it out of both impls.
    pub(crate) from: bool,
    /// The variant's own say on its `TryFrom` impls, over the enum's option.
    pub(crate) try_from: Option<TryFromForms>,
}

/// A variant or field a method forwards to, and the route this trait or
/// method takes from its payload: the method's own, the trait's for the
/// variant, or the one the variant or field gives.
#[derive(Clone, Copy)]
pub(crate) struct Target<'a> {
    pub(crate) entry: &'a Entry,
    pub(crate) place: &'a Place,
    pub(crate) payload: &'a Type,
    pub(crate) route: &'a Route,
    /// The route a mutable borrow takes, where one is named for it: the
    /// variant's or the trait's `via_mut`, or the method's own route, which
    /// is that method's whatever it borrows.
    pub(crate) mutable: Option<&'a Route>,
    /// Whether the variant or field says `clone`.
    pub(crate) clones: bool,
    /// Whether that `clone` is written where it cannot apply, which is
    /// told once where the subject is: a method it would have served says
    /// nothing more about it.
    pub(crate) clone_told: bool,
}

impl<'a> Target<'a> {
    /// Returns the target reached through `route` instead, a method's own:
    /// written on the one method, it is the route of whatever that method
    /// borrows.
    pub(crate) fn through(self, route: &'a Route) -> Self {
        Target {
            route,
            mutable: Some(route),
            ..self
        }
    }

    /// Returns the route a value taken as `access` says is reached by: the
    /// one named for a mutable borrow where there is one, and the route
    /// otherwise.
    pub(crate) fn route_for(&self, access: Access) -> &'a Route {
        match (access, self.mutable) {
            (Access::Exclusive, Some(mutable)) => mutable,
            _ => self.route,
        }
    }

    /// Returns whether a mutable borrow would go through a method call that
    /// nothing says lends mutably: the route ends in one, and no route is
    /// named for a mutable borrow. What a method returns is a value, which
    /// is handed over as it is, and the attribute cannot see whether it is
    /// a `&mut`; a field is a place, borrowed either way.
    pub(crate) fn borrows_mutably_through_a_call(&self) -> bool {
        self.mutable.is_none() && self.route.ends_in_a_method()
    }

    /// Returns the variant's name, or the field's.
    pub(crate) fn ident(&self) -> &'a Ident {
        &self.entry.ident
    }

    /// Returns the attributes an arm or an impl naming the target carries:
    /// its `#[cfg]`, and `#[allow(deprecated)]` when it is deprecated.
    pub(crate) fn arm_attributes(&self, site: Site) -> Vec<Attribute> {
        self.entry.arm_attributes(site)
    }

    /// Returns the variant's part in the conversions; a field has none,
    /// and neither has a variant with other fields beside the payload.
    pub(crate) fn conversions(&self) -> Option<Conversions> {
        match (&self.place.holder, &self.place.field) {
            (Holder::Variant(conversions), PayloadField::Only) => Some(*conversions),
            _ => None,
        }
    }

    /// Returns what the payload's holder is written as on `prefix`, which
    /// is the subject's name or `Self`: `prefix::Variant`, or `prefix`.
    fn holder(&self, prefix: &Path, site: Site) -> TokenStream2 {
        let ident = &self.entry.ident;
        match self.place.holder {
            Holder::Variant(_) => quote_spanned!(*site => #prefix::#ident),
            Holder::Struct => quote_spanned!(*site => #prefix),
        }
    }

    /// Returns the pattern binding the payload to `binding`, on `prefix`,
    /// which is the subject's name or `Self`; the pattern's own tokens
    /// carry `site`.
    pub(crate) fn pattern(
        &self,
        prefix: &Path,
        binding: &impl ToTokens,
        site: Site,
    ) -> TokenStream2 {
        let holder = self.holder(prefix, site);
        // A rest pattern skips the fields after the payload's. The one
        // field of a variant or a struct, and an unnamed field that is the
        // last, have none to skip, and a hand writes no `..` there; over a
        // restated struct, which may have fields the restatement leaves
        // out, it writes one.
        let open = self.place.open.then(|| quote_spanned!(*site => , ..));
        match &self.place.field {
            PayloadField::Only => quote_spanned!(*site => #holder(#binding #open)),
            PayloadField::OnlyNamed(name) => {
                quote_spanned!(*site => #holder { #name: #binding #open })
            }
            PayloadField::Beside {
                member: Member::Unnamed(index),
                followed,
            } => {
                let skipped = (0..index.index).map(|_| quote_spanned!(*site => _));
                let rest = (*followed || self.place.open).then(|| quote_spanned!(*site => , ..));
                quote_spanned!(*site => #holder(#(#skipped,)* #binding #rest))
            }
            PayloadField::Beside { member, .. } => {
                quote_spanned!(*site => #holder { #member: #binding, .. })
            }
        }
    }

    /// Returns the pattern that matches the variant, or the struct,
    /// whatever it holds, binding nothing: the pattern of an arm that does
    /// not reach the payload.
    pub(crate) fn whole(&self, prefix: &Path, site: Site) -> TokenStream2 {
        self.entry.whole(prefix, site)
    }

    /// Returns the expression building the subject around `value`, or
    /// `None` when other fields would be missing.
    pub(crate) fn rebuild(
        &self,
        prefix: &Path,
        value: TokenStream2,
        site: Site,
    ) -> Option<TokenStream2> {
        let holder = self.holder(prefix, site);
        match &self.place.field {
            PayloadField::Only => Some(quote_spanned!(*site => #holder(#value))),
            PayloadField::OnlyNamed(name) => {
                Some(quote_spanned!(*site => #holder { #name: #value }))
            }
            PayloadField::Beside { .. } => None,
        }
    }

    /// Returns whether the subject can be built around a payload: no
    /// other field would be missing.
    pub(crate) fn is_rebuilt(&self) -> bool {
        !matches!(self.place.field, PayloadField::Beside { .. })
    }

    /// Returns whether a path builds the subject from a payload, as
    /// `.map(..)` needs: the variant's name or the tuple struct's.
    pub(crate) fn is_built_by_a_path(&self) -> bool {
        matches!(self.place.field, PayloadField::Only)
    }

    /// Returns a function building the subject from a payload, for `map`.
    /// A named field is built by its braces, which a closure would have to
    /// hold; the caller says so.
    pub(crate) fn constructor(&self, prefix: &Path, site: Site) -> Option<TokenStream2> {
        match &self.place.field {
            PayloadField::Only => Some(self.holder(prefix, site)),
            PayloadField::OnlyNamed(_) | PayloadField::Beside { .. } => None,
        }
    }

    /// Returns the name a sentence gives the target: the variant's, or on a
    /// struct the struct's, since a field is no item of its own and the
    /// error's span already points at it.
    pub(crate) fn spoken(&self, subject: &'a Ident) -> &'a Ident {
        match self.place.holder {
            Holder::Variant(_) => &self.entry.ident,
            Holder::Struct => subject,
        }
    }

    /// Returns how a sentence points at the item a mark goes on: the
    /// variant by its name, and a struct's field as the field, which is
    /// what the sentence's span is on.
    pub(crate) fn the_holder(&self) -> String {
        match self.place.holder {
            Holder::Variant(_) => format!("`{}`", self.entry.ident),
            Holder::Struct => String::from("the field"),
        }
    }

    /// Returns what a sentence calls the item that holds the payload.
    pub(crate) fn noun(&self) -> &'static str {
        match self.place.holder {
            Holder::Variant(_) => "variant",
            Holder::Struct => "field",
        }
    }

    /// Returns whether the subject can be built around a payload and yet no
    /// path builds it: a struct, or a variant, whose one field is named.
    pub(crate) fn is_built_by_no_path(&self) -> bool {
        matches!(self.place.field, PayloadField::OnlyNamed(_))
    }

    /// Returns the type the trait is called on, when the route lets it be
    /// named from the payload's: the payload, or what it dereferences to. A
    /// field's or a method's type cannot be, and the call is qualified by
    /// the trait alone. The tokens carry the payload's span, so that an
    /// error about the type lands on the variant.
    pub(crate) fn target_type(&self) -> Option<TokenStream2> {
        self.type_through(self.route)
    }

    /// Returns the type `route` reaches, when it can be named from the
    /// payload's; see `target_type`.
    pub(crate) fn type_through(&self, route: &Route) -> Option<TokenStream2> {
        Self::routed_type(self.payload, route, Site::at(self.payload.span()))
    }

    /// Returns the same type for a position outside the subject's own
    /// impls, where a `Self` the payload names would not be the subject.
    pub(crate) fn target_type_outside(&self, self_type: &Type) -> Option<TokenStream2> {
        let mut payload = self.payload.clone();
        SelfReplacer(self_type.clone()).visit_type_mut(&mut payload);
        Self::routed_type(&payload, self.route, Site::at(self.payload.span()))
    }

    fn routed_type(payload: &Type, route: &Route, site: Site) -> Option<TokenStream2> {
        if !route.names_the_target() {
            return None;
        }
        if route.is_deref() {
            Some(quote_spanned!(*site => <#payload as ::core::ops::Deref>::Target))
        } else {
            Some(quote_spanned!(*site => #payload))
        }
    }

    /// Returns the type parameter of `generics` that the trait is called
    /// on: the payload when it is a bare parameter, or what a `deref`
    /// payload points at, `T` for `Box<T>`, `Rc<T>` or `&T`. The impl then
    /// needs the bound `T: Trait`, which a hand writes and nothing else
    /// supplies.
    pub(crate) fn bounded_parameter(&self, generics: &syn::Generics) -> Option<&'a Ident> {
        let candidate = if self.route.is_direct() {
            bare_ident(self.payload)
        } else if self.route.is_deref() {
            pointee(self.payload).and_then(bare_ident)
        } else {
            None
        }?;
        generics
            .params
            .iter()
            .any(|param| matches!(param, GenericParam::Type(param) if param.ident == *candidate))
            .then_some(candidate)
    }

    /// Returns whether the payload is a `Box`, dereferenced to the
    /// implementor, which is what a `self: Box<Self>` receiver needs.
    pub(crate) fn holds_box(&self) -> bool {
        self.route.is_deref() && Pointer::of(self.payload) == Pointer::Box
    }

    /// Returns whether the payload is the shared pointer `pointer`,
    /// dereferenced to the implementor, and its variant or field says it
    /// may be cloned: what a `self: Rc<Self>` or `self: Arc<Self>`
    /// receiver needs, and is handed a clone of.
    pub(crate) fn hands_over_a_clone_of(&self, pointer: SharedPointer) -> bool {
        self.clones && self.route.is_deref() && SharedPointer::of(self.payload) == Some(pointer)
    }

    /// Returns whether the trait is called on a trait object: a `deref`
    /// payload that is a reference to one, `&dyn Trait`, or a pointer with
    /// one as its one type argument, `Box<dyn Trait>` or `Rc<dyn Trait>`.
    /// Such a target cannot take a method that requires `Self: Sized`.
    pub(crate) fn is_trait_object(&self) -> bool {
        self.route.is_deref() && matches!(pointee(self.payload), Some(Type::TraitObject(_)))
    }
}

/// Replaces `Self` with the subject's type, for a payload type written
/// outside the subject's own impls.
pub(crate) struct SelfReplacer(pub(crate) Type);

impl VisitMut for SelfReplacer {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if is_self(ty) {
            *ty = self.0.clone();
            return;
        }
        visit_mut::visit_type_mut(self, ty);
    }
}

/// Returns whether `attributes` deprecate their item.
pub(crate) fn is_deprecated(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.path().is_ident("deprecated"))
}

/// Returns `#[allow(deprecated)]`, written at `site`.
pub(crate) fn allow_deprecated(site: Site) -> Attribute {
    parse_quote_spanned!(*site => #[allow(deprecated)])
}

/// Reads a variant: `Name(Payload)` forwards to its one field, a variant
/// with several fields to the one marked `#[dispatch]`, and any other shape
/// is an entry no trait method can forward to. The route is the marked
/// field's or the variant's own.
fn variant_entry(variant: &Variant) -> Result<Entry> {
    let TargetOptions {
        route,
        mutable,
        clone,
        from,
        try_from,
        traits: _,
    } = TargetOptions::read(&variant.attrs, Position::Variant)?;
    let ident = &variant.ident;
    let cfgs = cfg_attributes(&variant.attrs);
    let deprecated = is_deprecated(&variant.attrs);
    let marked: Vec<(Member, &Field)> = variant
        .fields
        .iter()
        .enumerate()
        .filter(|(_, field)| field.attrs.iter().any(is_dispatch_attribute))
        .map(|(index, field)| (member_of(field, index), field))
        .collect();
    let (payload_field, field) = match (&variant.fields, marked.as_slice()) {
        (Fields::Unnamed(fields), []) if fields.unnamed.len() == 1 => {
            (PayloadField::Only, &fields.unnamed[0])
        }
        (Fields::Unnamed(fields), [(_, field)]) if fields.unnamed.len() == 1 => {
            (PayloadField::Only, *field)
        }
        // The one field, named: the braces build the variant around it,
        // as they build a struct around its one named field.
        (Fields::Named(fields), [(Member::Named(name), field)]) if fields.named.len() == 1 => {
            (PayloadField::OnlyNamed(name.clone()), *field)
        }
        (_, [(member, field)]) => (
            PayloadField::beside(member.clone(), variant.fields.len()),
            *field,
        ),
        (_, [_, (_, second), ..]) => {
            return Err(Error::new_spanned(
                second,
                format!("only one field of `{ident}` can be forwarded to; `#[dispatch]` marks it"),
            ))
        }
        (fields, []) => {
            let reason = match fields {
                Fields::Unnamed(fields) if fields.unnamed.is_empty() => {
                    "holds no payload".to_owned()
                }
                Fields::Unnamed(fields) => {
                    format!("holds {} fields, not one payload", fields.unnamed.len())
                }
                Fields::Named(_) => "has named fields, not one payload".to_owned(),
                Fields::Unit => "holds no payload".to_owned(),
            };
            let marking = match fields {
                Fields::Unit => "",
                Fields::Unnamed(fields) if fields.unnamed.is_empty() => "",
                _ => ", mark the field to forward to with `#[dispatch]`",
            };
            let rest = match fields {
                Fields::Unit => "",
                Fields::Unnamed(_) => "(..)",
                Fields::Named(_) => " { .. }",
            };
            return Ok(Entry {
                ident: ident.clone(),
                cfgs,
                deprecated,
                holds: Holds::Other(Unforwardable {
                    error: Error::new_spanned(
                        variant,
                        format!("`{ident}` {reason}, so no trait method can be forwarded to it; write it as `{ident}(Payload)`{marking}, or forward inherent methods instead, whose body handles it"),
                    ),
                    reason,
                    rest,
                }),
            });
        }
    };
    let field_options = TargetOptions::read(&field.attrs, Position::VariantField)?;
    let route = match (route, field_options.route) {
        (Some(_), Some(_)) => {
            return Err(Error::new_spanned(
                field,
                format!("`{ident}` and its field both give a route; give one"),
            ))
        }
        (route, field_route) => route.or(field_route),
    };
    let (clone, route) = CloneMark::beside(clone.or(field_options.clone), route);
    let mutable = match (mutable, field_options.mutable) {
        (Some(_), Some(_)) => {
            return Err(Error::new_spanned(
                field,
                format!("`{ident}` and its field both give a route for a mutable borrow; give one"),
            ))
        }
        (mutable, field_mutable) => mutable.or(field_mutable),
    };
    Ok(Entry {
        ident: ident.clone(),
        cfgs,
        deprecated,
        holds: Holds::Payload {
            place: Place {
                holder: Holder::Variant(Conversions { from, try_from }),
                field: payload_field,
                open: false,
            },
            ty: field.ty.clone(),
            route,
            mutable,
            clone,
        },
    })
}

fn member_of(field: &Field, index: usize) -> Member {
    match &field.ident {
        Some(ident) => Member::Named(ident.clone()),
        None => Member::Unnamed(Index::from(index)),
    }
}

/// Returns whether `ty` is spelled as a pointer to something a trait could
/// be forwarded to: a `Box`, an `Rc`, an `Arc` or a `&T` over a type named
/// by path or over a trait object. A `&str` and a `&[T]` are pointers too,
/// and a field that holds one is a label or a buffer, not a target.
fn points_at_a_target(ty: &Type) -> bool {
    if matches!(Pointer::of(ty), Pointer::Other) {
        return false;
    }
    let mut pointee = pointee(ty);
    while let Some(Type::Paren(inner)) = pointee {
        pointee = Some(&*inner.elem);
    }
    match pointee {
        Some(Type::Path(named)) => !named.path.is_ident("str"),
        Some(Type::TraitObject(_)) => true,
        _ => false,
    }
}

/// Returns the entry a struct's field is: named by the field, or `_<index>`
/// for an unnamed one, with the field's own route. The one field of a
/// struct of `count` fields is what the struct is built around.
fn field_entry(member: Member, field: &Field, options: &TargetOptions, count: usize) -> Entry {
    let ident = match &member {
        Member::Named(ident) => ident.clone(),
        Member::Unnamed(index) => format_ident!("_{}", index.index, span = index.span),
    };
    let field_in_struct = match member {
        Member::Unnamed(_) if count == 1 => PayloadField::Only,
        Member::Named(name) if count == 1 => PayloadField::OnlyNamed(name),
        member => PayloadField::beside(member, count),
    };
    let (clone, route) = CloneMark::beside(options.clone.clone(), options.route.clone());
    Entry {
        ident,
        cfgs: vec![],
        deprecated: is_deprecated(&field.attrs),
        holds: Holds::Payload {
            place: Place {
                holder: Holder::Struct,
                field: field_in_struct,
                open: false,
            },
            ty: field.ty.clone(),
            route,
            mutable: options.mutable.clone(),
            clone,
        },
    }
}

/// Returns whether `one` and `other`, two traits as written, may be one
/// trait spelled two ways: one path is the other with more or fewer
/// segments in front, `Catalog` and `traits::Catalog`, and their generic
/// arguments are the same or one has none, `Encoder` and `Encoder<F>`.
/// Two instantiations, `Encoder<Json>` and `Encoder<Xml>`, and two paths
/// that part ways, `a::Named` and `b::Named`, are two traits.
fn same_name(one: &Path, other: &Path) -> bool {
    let names = |path: &Path| -> Vec<String> {
        path.segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect()
    };
    let arguments = |path: &Path| -> Option<String> {
        let last = path.segments.last()?;
        (!last.arguments.is_none()).then(|| spelling::spelled(&last.arguments))
    };
    let (one_names, other_names) = (names(one), names(other));
    let (shorter, longer) = if one_names.len() <= other_names.len() {
        (&one_names, &other_names)
    } else {
        (&other_names, &one_names)
    };
    if !longer.ends_with(shorter) {
        return false;
    }
    match (arguments(one), arguments(other)) {
        (Some(one), Some(other)) => one == other,
        _ => true,
    }
}

/// Returns how a sentence says to write `path` so that it is not taken for
/// a typo: with `self::` in front, or for a path that starts at the root,
/// `crate`, `self` or `super`, with another path in front.
pub(crate) fn elsewhere(path: &Path) -> String {
    let first = &path.segments[0].ident;
    let rooted =
        path.leading_colon.is_some() || first == "crate" || first == "self" || first == "super";
    match rooted {
        true => String::from("with another path in front"),
        false => format!("with a path, `self::{}`,", spelling::spelled(path)),
    }
}

/// Returns whether `one` names the trait `other` names with a typo in its
/// name: the same segments in front, the same generic arguments or none on
/// one side, as `same_name` reads them, and a last name `closest` takes
/// for the other's, one edit away, or two between names of five letters or
/// more. A path in front that the two do not share is how a trait of a
/// partial block whose name is that close to another is told apart.
fn misspelt(one: &Path, other: &Path) -> bool {
    let (Some(one_last), Some(other_last)) = (one.segments.last(), other.segments.last()) else {
        return false;
    };
    if one_last.ident == other_last.ident {
        return false;
    }
    let front = |path: &Path| -> (bool, Vec<String>) {
        let count = path.segments.len() - 1;
        let segments = path.segments.iter().take(count);
        (
            path.leading_colon.is_some(),
            segments.map(spelling::spelled).collect(),
        )
    };
    if front(one) != front(other) {
        return false;
    }
    let arguments = |last: &syn::PathSegment| {
        (!last.arguments.is_none()).then(|| spelling::spelled(&last.arguments))
    };
    if let (Some(one), Some(other)) = (arguments(one_last), arguments(other_last)) {
        if one != other {
            return false;
        }
    }
    let wanted = other_last.ident.to_string();
    closest(&one_last.ident.to_string(), [wanted.as_str()]).is_some()
}

pub(crate) fn cfg_attributes(attributes: &[Attribute]) -> Vec<Attribute> {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("cfg"))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use proc_macro2::Span;
    use quote::quote;
    use syn::parse_quote;

    use super::*;
    use crate::options::TraitOptions;

    fn site() -> Site {
        Site::at(Span::call_site())
    }

    fn shapes() -> Subject {
        parse_quote! {
            enum Any {
                Plain(Circle),
                #[cfg(unix)]
                #[deprecated]
                #[dispatch(deref)]
                Boxed(Box<Circle>),
                Tagged(u32, #[dispatch] Circle),
                Named {
                    #[dispatch]
                    inner: Circle,
                },
                Labelled {
                    label: u32,
                    #[dispatch]
                    inner: Circle,
                },
                #[dispatch(from = false)]
                Kept(Circle),
                Empty,
                Pair(Circle, Circle),
                Fields { a: u32 },
            }
        }
    }

    fn target<'a>(entries: &'a Entries, name: &str) -> Target<'a> {
        entries
            .targets()
            .into_iter()
            .find(|target| target.ident() == name)
            .expect("a target of that name")
    }

    fn names(targets: &[Target]) -> Vec<String> {
        targets
            .iter()
            .map(|target| target.ident().to_string())
            .collect()
    }

    /// Where a target's payload sits, in words.
    fn field(target: &Target) -> String {
        match &target.place.field {
            PayloadField::Only => "only".to_owned(),
            PayloadField::OnlyNamed(name) => format!("only named {name}"),
            PayloadField::Beside { member, .. } => {
                format!("beside {}", member.to_token_stream())
            }
        }
    }

    fn message<T>(result: Result<T>) -> String {
        match result {
            Ok(_) => panic!("expected an error"),
            Err(error) => error.to_string(),
        }
    }

    fn spelled(tokens: Option<TokenStream2>) -> Option<String> {
        tokens.map(|tokens| tokens.to_string())
    }

    #[test]
    fn an_enum_reads_every_variant_and_says_why_one_holds_no_target() {
        let subject = shapes();
        let entries = subject.read().unwrap();
        assert_eq!(entries.iter().count(), 9);
        assert_eq!(
            names(&entries.targets()),
            ["Plain", "Boxed", "Tagged", "Named", "Labelled", "Kept"]
        );
        let reasons: Vec<&str> = entries
            .iter()
            .filter_map(|entry| entry.unforwardable())
            .map(|unforwardable| unforwardable.reason.as_str())
            .collect();
        assert_eq!(
            reasons,
            [
                "holds no payload",
                "holds 2 fields, not one payload",
                "has named fields, not one payload"
            ]
        );
        let boxed = target(&entries, "Boxed");
        assert!(boxed.entry.is_conditional() && boxed.entry.deprecated);
        assert!(boxed.route.is_deref());
        assert_eq!(
            boxed.arm_attributes(site()).len(),
            2,
            "its `cfg` and an allowance"
        );
        let plain = target(&entries, "Plain");
        assert!(!plain.entry.is_conditional() && !plain.entry.deprecated);
        assert!(plain.arm_attributes(site()).is_empty());
        assert_eq!(field(&plain), "only");
        assert_eq!(field(&target(&entries, "Tagged")), "beside 1");
        assert_eq!(
            field(&target(&entries, "Named")),
            "only named inner",
            "a variant's one field, named and marked, is rebuilt by its braces"
        );
        assert_eq!(field(&target(&entries, "Labelled")), "beside inner");
    }

    #[test]
    fn a_struct_reads_its_fields_and_the_traits_they_name() {
        let subject: Subject = parse_quote! {
            struct Mapper {
                #[dispatch(Rom)]
                rom: Cartridge,
                #[dispatch(deref)]
                bus: Box<Bus>,
            }
        };
        let entries = subject.read().unwrap();
        let targets = entries.targets();
        assert_eq!(names(&targets), ["rom", "bus"]);
        assert!(targets
            .iter()
            .all(|target| matches!(target.place.holder, Holder::Struct)));
        assert_eq!(field(&targets[0]), "beside rom");
        assert!(targets[1].route.is_deref());
        let traits: Vec<String> = entries
            .field_traits()
            .into_iter()
            .map(|(field, path)| format!("{field}: {}", path.to_token_stream()))
            .collect();
        assert_eq!(traits, ["rom: Rom"]);
        let tuple: Subject = parse_quote!(
            struct Wrapped(Circle);
        );
        let entries = tuple.read().unwrap();
        assert_eq!(names(&entries.targets()), ["_0"]);
        assert_eq!(field(&entries.targets()[0]), "only");
        assert!(shapes().read().unwrap().field_traits().is_empty());
    }

    #[test]
    fn a_trait_goes_to_the_field_naming_it_else_the_bare_one_else_the_only_one() {
        let subject: Subject = parse_quote! {
            struct Mapper {
                #[dispatch(Rom)]
                rom: Cartridge,
                #[dispatch]
                bus: Bus,
                clock: u32,
            }
        };
        let for_trait =
            |path: Path| names(&subject.read().unwrap().for_trait(&path).unwrap().targets());
        assert_eq!(for_trait(parse_quote!(Rom)), ["rom"]);
        assert_eq!(
            for_trait(parse_quote!(crate::Rom)),
            ["bus"],
            "a macro cannot resolve names, so another spelling is another trait"
        );
        assert_eq!(for_trait(parse_quote!(Interrupt)), ["bus"]);
        let only: Subject = parse_quote!(
            struct Wrapped {
                inner: Circle,
            }
        );
        let entries = only
            .read()
            .unwrap()
            .for_trait(&parse_quote!(Shape))
            .unwrap();
        assert_eq!(names(&entries.targets()), ["inner"]);
        assert_eq!(field(&entries.targets()[0]), "only named inner");
        assert_eq!(
            names(
                &shapes()
                    .read()
                    .unwrap()
                    .for_trait(&parse_quote!(Shape))
                    .unwrap()
                    .targets()
            )
            .len(),
            6,
            "an enum forwards every trait to every variant"
        );
    }

    #[test]
    fn one_name_spelled_two_ways_is_told_from_two_traits() {
        let same = |one: Path, other: Path| same_name(&one, &other) && same_name(&other, &one);
        assert!(same(parse_quote!(Catalog), parse_quote!(Catalog)));
        assert!(same(parse_quote!(Catalog), parse_quote!(traits::Catalog)));
        assert!(same(
            parse_quote!(crate::traits::Catalog),
            parse_quote!(traits::Catalog)
        ));
        assert!(same(parse_quote!(Encoder), parse_quote!(Encoder<F>)));
        assert!(same(
            parse_quote!(Encoder<Json>),
            parse_quote!(codec::Encoder<Json>)
        ));
        assert!(
            !same(parse_quote!(Encoder<Json>), parse_quote!(Encoder<Xml>)),
            "two instantiations are two traits"
        );
        assert!(
            !same(parse_quote!(a::Named), parse_quote!(b::Named)),
            "two paths that part ways are two traits"
        );
        assert!(!same(parse_quote!(Catalog), parse_quote!(Named)));
        assert!(
            !same(parse_quote!(Catalog), parse_quote!(Catalog::Inner)),
            "the shorter path ends the longer one"
        );
    }

    #[test]
    fn a_home_finds_the_field_that_spells_its_trait_another_way() {
        let subject: Subject = parse_quote! {
            struct Env {
                #[dispatch(Catalog)]
                catalog: Books,
                #[dispatch(Encoder)]
                encoder: Json,
                #[dispatch(Encoder<Xml>)]
                xml: Xml,
                #[dispatch(Named)]
                label: Label,
                #[dispatch]
                named: Label,
            }
        };
        let entries = subject.read().unwrap();
        let found = |home: Path, dispatched: &[&Path]| {
            entries
                .spelt_otherwise(&home, dispatched)
                .filter(|(_, _, how)| *how == Respelt::Path)
                .map(|(field, path, _)| format!("{field}: {}", path.to_token_stream()))
        };
        assert_eq!(
            found(parse_quote!(traits::Catalog), &[]),
            Some("catalog: Catalog".to_owned())
        );
        assert_eq!(
            found(parse_quote!(Catalog), &[]),
            None,
            "a field that spells the home's trait as the home does is its field"
        );
        assert_eq!(
            found(parse_quote!(Encoder<F>), &[]),
            Some("encoder: Encoder".to_owned())
        );
        assert_eq!(
            found(parse_quote!(Encoder<Json>), &[]),
            Some("encoder: Encoder".to_owned()),
            "`Encoder<Xml>` on `xml` is another instantiation"
        );
        let catalog: Path = parse_quote!(Catalog);
        assert_eq!(
            found(parse_quote!(traits::Catalog), &[&catalog]),
            None,
            "a field's trait an attribute names is that attribute's"
        );
        assert_eq!(found(parse_quote!(Unrelated), &[]), None);
        assert_eq!(
            found(parse_quote!(wire::Named), &[]),
            Some("label: Named".to_owned())
        );
        assert!(shapes()
            .read()
            .unwrap()
            .spelt_otherwise(&parse_quote!(Shape), &[])
            .is_none());
    }

    #[test]
    fn a_home_finds_the_field_that_names_its_trait_with_a_typo() {
        let subject: Subject = parse_quote! {
            struct Env {
                #[dispatch(YoutubeUrAlg)]
                youtube: Youtube,
                #[dispatch(algs::Catalg)]
                catalog: Books,
                #[dispatch(self::Decoder)]
                codec: Codec,
                #[dispatch(Encodr<Json>)]
                json: Json,
                #[dispatch]
                manager: State,
            }
        };
        let entries = subject.read().unwrap();
        let found = |home: Path, dispatched: &[&Path]| {
            entries
                .spelt_otherwise(&home, dispatched)
                .map(|(field, path, how)| format!("{field}: {} {how:?}", path.to_token_stream()))
        };
        assert_eq!(
            found(parse_quote!(YoutubeUrlAlg), &[]),
            Some("youtube: YoutubeUrAlg Typo".to_owned())
        );
        assert_eq!(
            found(parse_quote!(algs::Catalog), &[]),
            Some("catalog: algs :: Catalg Typo".to_owned()),
            "the same path in front"
        );
        assert_eq!(
            found(parse_quote!(Catalog), &[]),
            None,
            "another path in front is another trait"
        );
        assert_eq!(
            found(parse_quote!(Encoder), &[]),
            Some("json: Encodr < Json > Typo".to_owned()),
            "arguments on one side only, as `same_name` takes them"
        );
        assert_eq!(found(parse_quote!(Encoder<Xml>), &[]), None);
        assert_eq!(
            found(parse_quote!(Decoder), &[]),
            Some("codec: self :: Decoder Path".to_owned()),
            "one name with a path in front is spelled two ways, not misspelt"
        );
        // A block's trait one edit from the bare field's, written with a
        // path in front on the field and in the block's header, is told
        // apart from a typo.
        let written_elsewhere: Subject = parse_quote! {
            struct Env {
                #[dispatch(self::Decoder)]
                codec: Codec,
                #[dispatch]
                inner: Codec,
            }
        };
        let entries = written_elsewhere.read().unwrap();
        assert!(entries
            .spelt_otherwise(&parse_quote!(Encoder), &[])
            .is_none());
        let unwritten: Subject = parse_quote! {
            struct Env {
                #[dispatch(Decoder)]
                codec: Codec,
                #[dispatch]
                inner: Codec,
            }
        };
        let entries = unwritten.read().unwrap();
        assert!(
            entries
                .spelt_otherwise(&parse_quote!(Encoder), &[])
                .is_some(),
            "without the path it is taken for a typo, the limit"
        );
        let typo: Path = parse_quote!(YoutubeUrAlg);
        assert_eq!(
            found(parse_quote!(YoutubeUrlAlg), &[&typo]),
            None,
            "a field's trait an attribute names is that attribute's"
        );
        assert_eq!(found(parse_quote!(Unrelated), &[]), None);
        let one_field: Subject = parse_quote! {
            struct Wrapper(#[dispatch(Decoder)] Codec);
        };
        assert!(
            one_field
                .read()
                .unwrap()
                .spelt_otherwise(&parse_quote!(Encoder), &[])
                .is_none(),
            "the one field takes every trait, so a typo on it sends nothing elsewhere"
        );
    }

    #[test]
    fn a_typo_is_written_elsewhere_with_another_path_in_front() {
        assert_eq!(
            elsewhere(&parse_quote!(Decoder)),
            "with a path, `self::Decoder`,"
        );
        assert_eq!(
            elsewhere(&parse_quote!(codec::Decoder<Json>)),
            "with a path, `self::codec::Decoder<Json>`,"
        );
        assert_eq!(
            elsewhere(&parse_quote!(crate::Decoder)),
            "with another path in front"
        );
        assert_eq!(
            elsewhere(&parse_quote!(::codec::Decoder)),
            "with another path in front"
        );
    }

    #[test]
    fn a_subject_named_as_meant_forwards_the_homes_trait_to_that_field() {
        let subject: Subject = parse_quote! {
            struct Env {
                #[dispatch(Catalog)]
                catalog: Books,
                #[dispatch]
                named: Label,
            }
        };
        let home: Path = parse_quote!(traits::Catalog);
        let target =
            |subject: &Subject| names(&subject.read().unwrap().for_trait(&home).unwrap().targets());
        assert_eq!(target(&subject), ["named"], "as written, the bare field");
        let meant = subject.naming(&parse_quote!(catalog), &home);
        assert_eq!(target(&meant), ["catalog"]);
        let traits: Vec<String> = meant
            .read()
            .unwrap()
            .field_traits()
            .into_iter()
            .map(|(field, path)| format!("{field}: {}", path.to_token_stream()))
            .collect();
        assert_eq!(
            traits,
            ["catalog: Catalog", "catalog: traits :: Catalog"],
            "the field keeps its own spelling beside the home's"
        );
        let tuple: Subject = parse_quote!(
            struct Pair(#[dispatch] Label, #[dispatch(Encoder)] Json);
        );
        let encoder: Path = parse_quote!(Encoder<F>);
        let meant = tuple.naming(&parse_quote!(_1), &encoder);
        assert_eq!(
            names(&meant.read().unwrap().for_trait(&encoder).unwrap().targets()),
            ["_1"]
        );
        let enum_subject = shapes();
        let unchanged = enum_subject.naming(&parse_quote!(Circle), &home);
        assert_eq!(
            unchanged.to_token_stream().to_string(),
            enum_subject.to_token_stream().to_string(),
            "an enum has no field to name"
        );
    }

    #[test]
    fn a_name_left_out_of_a_trait_is_another_field_or_none() {
        let subject: Subject = parse_quote! {
            struct Env {
                #[dispatch(Catalog)]
                catalog: Books,
                #[dispatch]
                named: Label,
                plain: u32,
            }
        };
        let entries = subject.read().unwrap();
        assert!(
            entries.forwarded_elsewhere(&parse_quote!(named)).is_none(),
            "before `for_trait` keeps one field, no field is the trait's"
        );
        let catalog = subject
            .read()
            .unwrap()
            .for_trait(&parse_quote!(Catalog))
            .unwrap();
        let elsewhere = |name: Ident| catalog.forwarded_elsewhere(&name).map(Ident::to_string);
        assert_eq!(elsewhere(parse_quote!(named)), Some("catalog".to_owned()));
        assert_eq!(elsewhere(parse_quote!(plain)), Some("catalog".to_owned()));
        assert_eq!(elsewhere(parse_quote!(catalog)), None, "the kept field");
        assert_eq!(elsewhere(parse_quote!(missing)), None, "no such field");
        let tuple: Subject = parse_quote!(
            struct Pair(#[dispatch] A, B);
        );
        let pair = tuple
            .read()
            .unwrap()
            .for_trait(&parse_quote!(Shape))
            .unwrap();
        assert_eq!(
            pair.forwarded_elsewhere(&parse_quote!(_1))
                .map(Ident::to_string),
            Some("_0".to_owned())
        );
        let enum_subject = shapes();
        let enum_entries = enum_subject
            .read()
            .unwrap()
            .for_trait(&parse_quote!(Shape))
            .unwrap();
        assert!(enum_entries
            .forwarded_elsewhere(&parse_quote!(Circle))
            .is_none());
    }

    #[test]
    fn a_struct_that_names_no_field_for_a_trait_says_how_to_name_one() {
        let error =
            |subject: Subject| message(subject.read().unwrap().for_trait(&parse_quote!(Rom)));
        assert_eq!(
            error(parse_quote!(struct Mapper { #[dispatch] a: A, #[dispatch] b: B })),
            "only one field can be the target of every trait not named elsewhere; name the traits on the others"
        );
        assert_eq!(
            error(parse_quote!(
                struct Mapper {
                    #[dispatch(Rom)]
                    a: A,
                    #[dispatch(Rom)]
                    b: B,
                }
            )),
            "`Rom` is named on two fields; one is its target"
        );
        assert_eq!(
            error(parse_quote!(
                struct Mapper {}
            )),
            "a dispatch struct needs a field to forward to"
        );
        assert_eq!(
            error(parse_quote!(struct Mapper { a: A, b: B })),
            "`Mapper` has several fields; mark the one to forward `Rom` to with `#[dispatch]`, or name the trait on it, `#[dispatch(Trait)]`"
        );
    }

    #[test]
    fn a_struct_with_a_pointer_field_and_no_mark_says_how_to_forward_through_it() {
        let for_rom =
            |subject: Subject| message(subject.read().unwrap().for_trait(&parse_quote!(Rom)));
        let for_star = |subject: Subject| message(subject.read().unwrap().star());
        let with_trait = |member: &str| {
            format!("`Mapper` has several fields; mark the one to forward `Rom` to with `#[dispatch]`, or with `#[dispatch(deref)]` to forward to what a pointer such as `{member}` points at, or name the trait on it, `#[dispatch(Trait)]`")
        };
        let without_trait = |member: &str| {
            format!("`Mapper` has several fields; mark the one to forward with `#[dispatch]`, or with `#[dispatch(deref)]` to forward to what a pointer such as `{member}` points at, or name the trait on it, `#[dispatch(Trait)]`")
        };
        let named: [Subject; 4] = [
            parse_quote!(
                struct Mapper {
                    label: u8,
                    inner: Box<dyn Rom>,
                }
            ),
            parse_quote!(
                struct Mapper {
                    label: u8,
                    inner: Rc<Cartridge>,
                }
            ),
            parse_quote!(
                struct Mapper {
                    label: u8,
                    inner: std::sync::Arc<Cartridge>,
                }
            ),
            parse_quote!(
                struct Mapper<'a> {
                    label: u8,
                    inner: &'a Cartridge,
                }
            ),
        ];
        for subject in named {
            assert_eq!(for_rom(subject.clone()), with_trait("inner"));
            assert_eq!(for_star(subject), without_trait("inner"));
        }
        // An unnamed field is named by its index, as a pattern names it.
        let unnamed: [Subject; 4] = [
            parse_quote!(
                struct Mapper(u8, Box<dyn Rom>);
            ),
            parse_quote!(
                struct Mapper(u8, Rc<Cartridge>);
            ),
            parse_quote!(
                struct Mapper(u8, Arc<Cartridge>);
            ),
            parse_quote!(
                struct Mapper<'a>(u8, &'a Cartridge);
            ),
        ];
        for subject in unnamed {
            assert_eq!(for_rom(subject.clone()), with_trait("1"));
            assert_eq!(for_star(subject), without_trait("1"));
        }
        // The first pointer is named when there are several.
        assert_eq!(
            for_rom(parse_quote!(
                struct Mapper {
                    a: Box<A>,
                    b: Rc<B>,
                }
            )),
            with_trait("a")
        );
        // A trait object is a target, in parentheses too.
        let trait_objects: [Subject; 3] = [
            parse_quote!(
                struct Mapper {
                    label: u8,
                    inner: Box<dyn Shape>,
                }
            ),
            parse_quote!(
                struct Mapper<'a> {
                    label: u8,
                    inner: &'a dyn Shape,
                }
            ),
            parse_quote!(
                struct Mapper<'a> {
                    label: u8,
                    inner: &'a (dyn Shape + Send),
                }
            ),
        ];
        for subject in trait_objects {
            assert_eq!(for_rom(subject), with_trait("inner"));
        }
        // A pointer to a string or a slice is passed over for the target.
        assert_eq!(
            for_rom(parse_quote!(
                struct Mapper {
                    label: &'static str,
                    inner: Box<Circle>,
                }
            )),
            with_trait("inner")
        );
        // A `&mut T` is rustc's to judge, as is a field that is no pointer.
        let plain = "`Mapper` has several fields; mark the one to forward `Rom` to with `#[dispatch]`, or name the trait on it, `#[dispatch(Trait)]`";
        assert_eq!(
            for_rom(parse_quote!(
                struct Mapper<'a> {
                    label: u8,
                    inner: &'a mut Cartridge,
                }
            )),
            plain
        );
        assert_eq!(
            for_rom(parse_quote!(
                struct Mapper {
                    label: u8,
                    inner: Cartridge,
                }
            )),
            plain
        );
        // A string or a slice behind a pointer is a label or a buffer, not
        // a target.
        let no_target: [Subject; 4] = [
            parse_quote!(
                struct Mapper {
                    label: &'static str,
                    inner: Cartridge,
                }
            ),
            parse_quote!(
                struct Mapper<'a> {
                    label: u8,
                    inner: &'a [u8],
                }
            ),
            parse_quote!(
                struct Mapper {
                    label: Box<str>,
                    inner: Cartridge,
                }
            ),
            parse_quote!(
                struct Mapper {
                    label: u8,
                    inner: Arc<[u8]>,
                }
            ),
        ];
        for subject in no_target {
            assert_eq!(for_rom(subject), plain);
        }
        assert_eq!(
            for_star(parse_quote!(struct Mapper(u8, Cartridge);)),
            "`Mapper` has several fields; mark the one to forward with `#[dispatch]`, or name the trait on it, `#[dispatch(Trait)]`"
        );
    }

    #[test]
    fn star_names_every_variant_or_the_field_that_stands_for_the_struct() {
        let enum_entries = shapes();
        let entries = enum_entries.read().unwrap();
        assert_eq!(names(&entries.star().unwrap()), names(&entries.targets()));
        let bare: Subject = parse_quote!(
            struct Mapper {
                #[dispatch(Rom)]
                a: A,
                #[dispatch]
                b: B,
            }
        );
        assert_eq!(names(&bare.read().unwrap().star().unwrap()), ["b"]);
        let only: Subject = parse_quote!(
            struct Wrapped(Circle);
        );
        assert_eq!(names(&only.read().unwrap().star().unwrap()), ["_0"]);
        let named: Subject = parse_quote!(
            struct Mapper {
                #[dispatch(Rom)]
                a: A,
                #[dispatch(Bus)]
                b: B,
            }
        );
        assert!(message(named.read().unwrap().star()).starts_with(
            "`Mapper` names traits on its fields and marks none bare, so `*` names no field"
        ));
        let unmarked: Subject = parse_quote!(
            struct Mapper {
                a: A,
                b: B,
            }
        );
        assert_eq!(
            message(unmarked.read().unwrap().star()),
            "`Mapper` has several fields; mark the one to forward with `#[dispatch]`, or name the trait on it, `#[dispatch(Trait)]`"
        );
    }

    #[test]
    fn a_trait_routes_through_the_variants_it_names_and_reports_the_rest() {
        let subject = shapes();
        let mut entries = subject.read().unwrap();
        let options: TraitOptions = syn::parse_str("via(Plain = .0, Wide = .1)").unwrap();
        let errors: Vec<String> = entries
            .route(&options.routes, &options.mutable_routes)
            .into_iter()
            .map(|error| error.to_string())
            .collect();
        assert_eq!(errors, ["`Any` has no variant `Wide` to route through"]);
        assert_eq!(target(&entries, "Plain").route.spelled(), ".0");
        assert!(target(&entries, "Kept").route.is_direct());
    }

    #[test]
    fn a_mutable_borrow_takes_the_route_named_for_it() {
        let subject: Subject = parse_quote! {
            enum Any {
                #[dispatch(via = .get(), via_mut = .get_mut())]
                Own(Holder),
                #[dispatch(via = .get(), via_mut = .get_mut())]
                Replaced(Holder),
                #[dispatch(via = .get())]
                Shared(Holder),
                Tagged(#[dispatch(via_mut = .get_mut())] Holder, u32),
                Plain(Circle),
            }
        };
        let mut entries = subject.read().unwrap();
        let routes = |entries: &Entries, name: &str| {
            let target = target(entries, name);
            [Access::Shared, Access::Exclusive, Access::Owned]
                .map(|access| target.route_for(access).spelled())
        };
        assert_eq!(routes(&entries, "Own"), [".get()", ".get_mut()", ".get()"]);
        assert!(!target(&entries, "Own").borrows_mutably_through_a_call());
        assert!(
            target(&entries, "Shared").borrows_mutably_through_a_call(),
            "a getter that may lend shared, and nothing named for a mutable borrow"
        );
        assert_eq!(routes(&entries, "Tagged"), ["", ".get_mut()", ""]);
        assert!(!target(&entries, "Plain").borrows_mutably_through_a_call());
        let options: TraitOptions =
            syn::parse_str("via(Replaced = .0), via_mut(Shared = .get_mut())").unwrap();
        assert!(entries
            .route(&options.routes, &options.mutable_routes)
            .is_empty());
        assert_eq!(
            routes(&entries, "Replaced"),
            [".0", ".0", ".0"],
            "a trait's route replaces both of the variant's own"
        );
        assert_eq!(
            routes(&entries, "Shared"),
            [".get()", ".get_mut()", ".get()"]
        );
        let own: Route = syn::parse_str(".data_mut()").unwrap();
        let marked = target(&entries, "Shared").through(&own);
        assert_eq!(
            [Access::Shared, Access::Exclusive].map(|access| marked.route_for(access).spelled()),
            [".data_mut()", ".data_mut()"],
            "a method's own route is followed whatever it borrows"
        );
        let unknown: TraitOptions = syn::parse_str("via_mut(Wide = .1)").unwrap();
        let errors: Vec<String> = entries
            .route(&unknown.routes, &unknown.mutable_routes)
            .into_iter()
            .map(|error| error.to_string())
            .collect();
        assert_eq!(errors, ["`Any` has no variant `Wide` to route through"]);
    }

    #[test]
    fn a_variant_and_its_field_give_one_route_for_a_mutable_borrow() {
        let subject: Subject = parse_quote! {
            enum Any {
                #[dispatch(via_mut = .a())]
                Tagged(#[dispatch(via_mut = .b())] Holder, u32),
            }
        };
        assert_eq!(
            message(subject.read()),
            "`Tagged` and its field both give a route for a mutable borrow; give one"
        );
    }

    #[test]
    fn the_payloads_are_spelled_with_the_names_a_block_gives_the_parameters() {
        struct Renaming;
        impl VisitMut for Renaming {
            fn visit_ident_mut(&mut self, ident: &mut Ident) {
                if ident == "T" {
                    *ident = parse_quote!(U);
                }
            }
        }
        let subject: Subject = parse_quote!(
            enum Kind<T> {
                One(T),
                Many(Vec<T>),
                Empty,
            }
        );
        let mut entries = subject.read().unwrap();
        entries.rename(&mut Renaming);
        let payloads: Vec<String> = entries
            .targets()
            .iter()
            .map(|target| target.payload.to_token_stream().to_string())
            .collect();
        assert_eq!(payloads, ["U", quote!(Vec<U>).to_string().as_str()]);
    }

    #[test]
    fn an_entry_no_method_can_forward_to_is_reported_under_its_cfg_and_the_builds() {
        let subject: Subject = parse_quote! {
            enum Any {
                Plain(Circle),
                Empty,
                #[cfg(unix)]
                Unit,
            }
        };
        let entries = subject.read().unwrap();
        let errors = entries.shape_errors(None).to_string();
        assert_eq!(errors.matches("compile_error").count(), 2);
        assert!(errors.contains(&quote!(#[cfg(unix)] ::core::compile_error!).to_string()));
        let builds = quote!(#[cfg(test)]);
        let under = entries.shape_errors(Some(&builds)).to_string();
        assert!(
            under.contains(&quote!(#[cfg(test)] #[cfg(unix)] ::core::compile_error!).to_string())
        );
        assert!(under.contains(&quote!(#[cfg(test)] ::core::compile_error!).to_string()));
    }

    /// Whether a rest pattern follows the payload of `target`: nothing for
    /// a payload that is the only field.
    fn followed(target: &Target) -> Option<bool> {
        match &target.place.field {
            PayloadField::Beside { followed, .. } => Some(*followed),
            PayloadField::Only | PayloadField::OnlyNamed(_) => None,
        }
    }

    #[test]
    fn a_rest_pattern_follows_a_payload_only_where_fields_follow_it() {
        let subject: Subject = parse_quote! {
            enum Any {
                First(#[dispatch] Circle, u32),
                Middle(u8, #[dispatch] Circle, u32),
                Last(u8, #[dispatch] Circle),
                Labelled {
                    #[dispatch]
                    inner: Circle,
                    label: u32,
                },
                Ending {
                    label: u32,
                    #[dispatch]
                    inner: Circle,
                },
                Plain(Circle),
            }
        };
        let entries = subject.read().unwrap();
        let prefix: Path = parse_quote!(Any);
        let binding = quote!(__inner);
        let read = |name: &str| {
            let target = target(&entries, name);
            (
                followed(&target),
                target.pattern(&prefix, &binding, site()).to_string(),
            )
        };
        assert_eq!(
            read("First"),
            (Some(true), quote!(Any::First(__inner, ..)).to_string())
        );
        assert_eq!(
            read("Middle"),
            (Some(true), quote!(Any::Middle(_, __inner, ..)).to_string())
        );
        assert_eq!(
            read("Last"),
            (Some(false), quote!(Any::Last(_, __inner)).to_string())
        );
        assert_eq!(
            read("Labelled"),
            (
                Some(true),
                quote!(Any::Labelled { inner: __inner, .. }).to_string()
            )
        );
        assert_eq!(
            read("Ending"),
            (
                Some(true),
                quote!(Any::Ending { inner: __inner, .. }).to_string()
            ),
            "a named field is found by its name, and the others are left to the rest wherever it sits"
        );
        assert_eq!(
            read("Plain"),
            (None, quote!(Any::Plain(__inner)).to_string())
        );
        let pair: Subject = parse_quote!(
            struct Pair(First, Second);
        );
        let fields = pair.read().unwrap();
        let prefix: Path = parse_quote!(Pair);
        let read = |index: usize| {
            let target = &fields.targets()[index];
            (
                followed(target),
                target.pattern(&prefix, &binding, site()).to_string(),
            )
        };
        assert_eq!(read(0), (Some(true), quote!(Pair(__inner, ..)).to_string()));
        assert_eq!(read(1), (Some(false), quote!(Pair(_, __inner)).to_string()));
        let labelled: Subject = parse_quote!(
            struct Labelled {
                label: u32,
                inner: Circle,
            }
        );
        let fields = labelled.read().unwrap();
        let prefix: Path = parse_quote!(Labelled);
        assert_eq!(
            fields
                .targets()
                .iter()
                .map(|target| (
                    followed(target),
                    target.pattern(&prefix, &binding, site()).to_string()
                ))
                .collect::<Vec<_>>(),
            [
                (
                    Some(true),
                    quote!(Labelled { label: __inner, .. }).to_string()
                ),
                (
                    Some(true),
                    quote!(Labelled { inner: __inner, .. }).to_string()
                ),
            ]
        );
    }

    #[test]
    fn a_target_is_matched_and_built_as_its_holder_and_field_say() {
        let subject = shapes();
        let entries = subject.read().unwrap();
        let prefix: Path = parse_quote!(Any);
        let value = || quote!(__value);
        let binding = quote!(__inner);
        let pattern = |name: &str| {
            target(&entries, name)
                .pattern(&prefix, &binding, site())
                .to_string()
        };
        let rebuild =
            |name: &str| spelled(target(&entries, name).rebuild(&prefix, value(), site()));
        let constructor = |name: &str| spelled(target(&entries, name).constructor(&prefix, site()));
        assert_eq!(pattern("Plain"), quote!(Any::Plain(__inner)).to_string());
        assert_eq!(
            pattern("Tagged"),
            quote!(Any::Tagged(_, __inner)).to_string(),
            "the last field leaves nothing for a rest pattern to skip"
        );
        assert_eq!(
            pattern("Named"),
            quote!(Any::Named { inner: __inner }).to_string()
        );
        assert_eq!(
            pattern("Labelled"),
            quote!(Any::Labelled { inner: __inner, .. }).to_string()
        );
        assert_eq!(rebuild("Plain"), spelled(Some(quote!(Any::Plain(__value)))));
        assert_eq!(
            rebuild("Named"),
            spelled(Some(quote!(Any::Named { inner: __value })))
        );
        assert_eq!(rebuild("Tagged"), None);
        assert_eq!(rebuild("Labelled"), None);
        assert_eq!(constructor("Plain"), spelled(Some(quote!(Any::Plain))));
        assert_eq!(constructor("Named"), None, "braces are no path");
        assert_eq!(constructor("Tagged"), None);
        assert_eq!(
            target(&entries, "Tagged")
                .whole(&prefix, site())
                .to_string(),
            quote!(Any::Tagged { .. }).to_string()
        );
        let wrapped: Subject = parse_quote!(
            struct Wrapped(Circle);
        );
        let tuple = wrapped.read().unwrap();
        let named: Subject = parse_quote!(
            struct Wrapped {
                inner: Circle,
            }
        );
        let braces = named.read().unwrap();
        let prefix: Path = parse_quote!(Wrapped);
        let only = &tuple.targets()[0];
        let one_named = &braces.targets()[0];
        assert_eq!(
            only.pattern(&prefix, &binding, site()).to_string(),
            quote!(Wrapped(__inner)).to_string()
        );
        assert_eq!(
            spelled(only.rebuild(&prefix, value(), site())),
            spelled(Some(quote!(Wrapped(__value))))
        );
        assert_eq!(
            spelled(only.constructor(&prefix, site())),
            spelled(Some(quote!(Wrapped)))
        );
        assert_eq!(
            one_named.pattern(&prefix, &binding, site()).to_string(),
            quote!(Wrapped { inner: __inner }).to_string()
        );
        assert_eq!(
            spelled(one_named.rebuild(&prefix, value(), site())),
            spelled(Some(quote!(Wrapped { inner: __value })))
        );
        assert_eq!(
            only.whole(&prefix, site()).to_string(),
            quote!(Wrapped { .. }).to_string()
        );
    }

    #[test]
    fn a_target_says_how_it_is_rebuilt_converted_and_spoken_of() {
        let subject = shapes();
        let entries = subject.read().unwrap();
        let wrapped: Subject = parse_quote!(
            struct Wrapped(Circle);
        );
        let tuple = wrapped.read().unwrap();
        let named: Subject = parse_quote!(
            struct Wrapped {
                inner: Circle,
            }
        );
        let braces = named.read().unwrap();
        let several: Subject = parse_quote!(
            struct Wrapped {
                #[dispatch]
                inner: Circle,
                n: u32,
            }
        );
        let beside = several.read().unwrap();
        let subject_ident: Ident = parse_quote!(Wrapped);
        // Rebuilt at all, by a path, by no path, converted, spoken of as,
        // and called.
        let said = |target: Target<'_>| {
            (
                target.is_rebuilt(),
                target.is_built_by_a_path(),
                target.is_built_by_no_path(),
                target.conversions().map(|conversions| conversions.from),
                target.spoken(&subject_ident).to_string(),
                target.noun(),
            )
        };
        let variant = |name: &str| said(target(&entries, name));
        let owned = |name: &str| name.to_owned();
        assert_eq!(
            variant("Plain"),
            (true, true, false, Some(true), owned("Plain"), "variant")
        );
        assert_eq!(
            variant("Kept"),
            (true, true, false, Some(false), owned("Kept"), "variant"),
            "`from = false` leaves the variant out of the conversions"
        );
        assert_eq!(
            variant("Named"),
            (true, false, true, None, owned("Named"), "variant")
        );
        assert_eq!(
            variant("Tagged"),
            (false, false, false, None, owned("Tagged"), "variant")
        );
        assert_eq!(
            variant("Labelled"),
            (false, false, false, None, owned("Labelled"), "variant")
        );
        assert_eq!(
            said(tuple.targets()[0]),
            (true, true, false, None, owned("Wrapped"), "field")
        );
        assert_eq!(
            said(braces.targets()[0]),
            (true, false, true, None, owned("Wrapped"), "field")
        );
        assert_eq!(
            said(target(&beside, "inner")),
            (false, false, false, None, owned("Wrapped"), "field")
        );
    }

    /// The sentences of the misplaced `clone`s of `subject`, which reads.
    fn misplaced(subject: &Subject) -> Vec<String> {
        subject
            .read()
            .expect("a misplaced `clone` rejects nothing")
            .misplaced_clones()
            .iter()
            .map(Error::to_string)
            .collect()
    }

    const BESIDE_NO_DEREF: &str = "`clone` goes with `deref`: a method that takes `self: Rc<Self>` or `self: Arc<Self>` is handed a clone of the pointer `deref` reaches the target through; write `#[dispatch(deref, clone)]`";

    /// The sentence of a `clone` on a payload spelled `spelled`.
    fn on_no_shared_pointer(spelled: &str) -> String {
        format!("`clone` hands a method that takes `self: Rc<Self>` or `self: Arc<Self>` a clone of the pointer it is written on, which is read by the name its type ends in, and `{spelled}` ends in neither; drop `clone`, or spell the pointer `Rc<..>` or `Arc<..>`")
    }

    #[test]
    fn a_target_hands_over_a_clone_of_the_pointer_it_dereferences_and_marks() {
        let subject: Subject = parse_quote! {
            enum Any {
                #[dispatch(deref, clone)]
                Cloned(Arc<Circle>),
                #[dispatch(deref, clone)]
                Counted(std::rc::Rc<Circle>),
                #[dispatch(deref)]
                Unmarked(Arc<Circle>),
                #[dispatch(deref)]
                Boxed(Box<Circle>),
                #[dispatch(via = *, clone)]
                Starred(Arc<Circle>),
                Held(Arc<Circle>),
                Plain(Circle),
                Named {
                    #[dispatch(deref, clone)]
                    inner: Arc<Circle>,
                    label: u32,
                },
                #[dispatch(clone)]
                Split {
                    #[dispatch(deref)]
                    inner: Arc<Circle>,
                },
            }
        };
        assert!(misplaced(&subject).is_empty());
        let entries = subject.read().unwrap();
        let clones = |name: &str| {
            let target = target(&entries, name);
            (
                target.hands_over_a_clone_of(SharedPointer::Rc),
                target.hands_over_a_clone_of(SharedPointer::Arc),
            )
        };
        assert_eq!(clones("Cloned"), (false, true));
        assert_eq!(
            clones("Counted"),
            (true, false),
            "the kind is read from the name the path ends in"
        );
        assert_eq!(clones("Unmarked"), (false, false), "a clone is asked for");
        assert_eq!(
            clones("Boxed"),
            (false, false),
            "a `Box` is no shared pointer"
        );
        assert_eq!(clones("Starred"), (false, true), "`via = *` is `deref`");
        assert_eq!(
            clones("Held"),
            (false, false),
            "without `deref` nothing is cloned"
        );
        assert_eq!(clones("Plain"), (false, false));
        assert_eq!(
            clones("Named"),
            (false, true),
            "the mark on a variant's field counts"
        );
        assert_eq!(
            clones("Split"),
            (false, true),
            "a variant's `clone` goes with its field's `deref`"
        );
        assert_eq!(target(&entries, "Cloned").the_holder(), "`Cloned`");
        assert_eq!(target(&entries, "Named").the_holder(), "`Named`");
    }

    #[test]
    fn a_structs_field_hands_over_a_clone_where_it_says_so() {
        let subject: Subject = parse_quote! {
            struct Wrapper {
                #[dispatch(deref, clone)]
                inner: Arc<Circle>,
                label: u32,
            }
        };
        assert!(misplaced(&subject).is_empty());
        let entries = subject.read().unwrap();
        let inner = target(&entries, "inner");
        assert!(inner.hands_over_a_clone_of(SharedPointer::Arc));
        assert!(!inner.hands_over_a_clone_of(SharedPointer::Rc));
        assert_eq!(inner.the_holder(), "the field");
        let unmarked: Subject = parse_quote!(
            struct Wrapper(#[dispatch(deref)] Rc<Circle>);
        );
        let entries = unmarked.read().unwrap();
        assert!(!entries.targets()[0].hands_over_a_clone_of(SharedPointer::Rc));
        let marked: Subject = parse_quote!(
            struct Wrapper(#[dispatch(deref, clone)] Rc<Circle>);
        );
        let entries = marked.read().unwrap();
        assert!(entries.targets()[0].hands_over_a_clone_of(SharedPointer::Rc));
        let routed: Subject = parse_quote!(
            struct Wrapper(#[dispatch(via = .0, clone)] Rc<Circle>);
        );
        assert_eq!(misplaced(&routed), [BESIDE_NO_DEREF]);
        let entries = routed.read().unwrap();
        let target = entries.targets()[0];
        assert_eq!(
            target.route.spelled(),
            ".0",
            "beside another route `clone` is read as if it were not there"
        );
        assert!(
            !target.hands_over_a_clone_of(SharedPointer::Rc),
            "a route that is not `deref` goes through no pointer to clone"
        );
    }

    #[test]
    fn clone_beside_no_route_follows_deref_and_hands_a_clone_over() {
        let alone: Subject = parse_quote! {
            struct Wrapper {
                #[dispatch(clone)]
                inner: Arc<Circle>,
            }
        };
        assert_eq!(misplaced(&alone), [BESIDE_NO_DEREF]);
        let entries = alone.read().unwrap();
        let inner = target(&entries, "inner");
        assert!(
            inner.route.is_deref(),
            "the route is the `deref` the sentence says to write"
        );
        assert!(inner.hands_over_a_clone_of(SharedPointer::Arc));
        let variant: Subject = parse_quote! {
            enum Any {
                #[dispatch(clone)]
                Shared(Rc<Circle>),
                Named {
                    #[dispatch(clone)]
                    inner: Rc<Circle>,
                    label: u32,
                },
            }
        };
        assert_eq!(misplaced(&variant), [BESIDE_NO_DEREF, BESIDE_NO_DEREF]);
        let entries = variant.read().unwrap();
        for name in ["Shared", "Named"] {
            let target = target(&entries, name);
            assert!(target.route.is_deref(), "`{name}` follows `deref`");
            assert!(target.hands_over_a_clone_of(SharedPointer::Rc));
        }
    }

    #[test]
    fn a_clone_mark_settles_the_route_it_is_written_beside() {
        let key = || -> Option<Ident> { Some(parse_quote!(clone)) };
        let spelled = |(mark, route): (Option<CloneMark>, Route)| {
            (mark.map(|mark| mark.beside_deref), route.spelled())
        };
        let deref = || Some(Route::deref());
        let field = || -> Option<Route> { Some(syn::parse_str(".inner").unwrap()) };
        assert_eq!(
            spelled(CloneMark::beside(key(), deref())),
            (Some(true), Route::deref().spelled())
        );
        assert_eq!(
            spelled(CloneMark::beside(key(), None)),
            (Some(false), Route::deref().spelled()),
            "beside no route `clone` is read as if `deref` were there"
        );
        assert_eq!(
            spelled(CloneMark::beside(key(), field())),
            (Some(false), String::from(".inner")),
            "beside another route the route is kept"
        );
        assert_eq!(
            spelled(CloneMark::beside(None, None)),
            (None, Route::default().spelled()),
            "without `clone` no route is the payload itself"
        );
        assert_eq!(
            spelled(CloneMark::beside(None, field())),
            (None, String::from(".inner"))
        );
    }

    #[test]
    fn clone_is_written_on_a_pointer_spelled_rc_or_arc() {
        let on_a_variant: Subject = parse_quote! {
            enum Any {
                #[dispatch(deref, clone)]
                Boxed(Box<Circle>),
                #[dispatch(deref, clone)]
                Cloned(Arc<Circle>),
            }
        };
        assert_eq!(
            misplaced(&on_a_variant),
            [on_no_shared_pointer("Box<Circle>")]
        );
        let entries = on_a_variant.read().unwrap();
        assert!(!target(&entries, "Boxed").hands_over_a_clone_of(SharedPointer::Arc));
        assert!(target(&entries, "Cloned").hands_over_a_clone_of(SharedPointer::Arc));
        let on_a_variants_field: Subject = parse_quote! {
            enum Any {
                Named {
                    #[dispatch(deref, clone)]
                    inner: &'static Circle,
                    label: u32,
                },
            }
        };
        assert_eq!(
            misplaced(&on_a_variants_field),
            [on_no_shared_pointer("&'static Circle")]
        );
        let on_a_field: Subject = parse_quote! {
            struct Wrapper {
                #[dispatch(deref, clone)]
                inner: Shared<Circle>,
            }
        };
        assert_eq!(
            misplaced(&on_a_field),
            [on_no_shared_pointer("Shared<Circle>")],
            "an alias is read by its own name"
        );
        let spelled_in_full: Subject = parse_quote! {
            struct Wrapper(#[dispatch(deref, clone)] ::std::sync::Arc<dyn Shape + Send>);
        };
        assert!(misplaced(&spelled_in_full).is_empty());
        let weak: Subject = parse_quote! {
            enum Any {
                #[dispatch(deref, clone)]
                Weak(std::rc::Weak<Circle>),
            }
        };
        assert_eq!(
            misplaced(&weak),
            [on_no_shared_pointer("std::rc::Weak<Circle>")]
        );
        let both: Subject = parse_quote! {
            enum Any {
                #[dispatch(clone)]
                Boxed(Box<Circle>),
            }
        };
        assert_eq!(
            misplaced(&both),
            [BESIDE_NO_DEREF],
            "one sentence for one word, the first that holds"
        );
    }
}
