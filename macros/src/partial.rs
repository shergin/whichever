//! A partial impl block as read: the header the impl is written under, the
//! items the block writes itself, and the methods it marks for forwarding.
use std::collections::hash_map::Entry as MapEntry;
use std::collections::HashMap;

use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::{
    Attribute, Block, Error, Generics, Ident, ImplItem, ImplItemMacro, ItemImpl, Result, Signature,
    Token, TraitItem, Type,
};

use crate::builds::{Builds, Predicate};
use crate::marked::{BlockItem, Marked};
use crate::options::{closest, listed, ForwardList, ForwardingOptions, TraitMark};
use crate::signatures::Signatures;
use crate::subject::cfg_attributes;
use crate::words::Words;

/// A partial impl block: the user's own impl of a trait for the subject,
/// holding the items the subject implements itself; the rest is forwarded
/// around them.
pub(crate) struct PartialBlock {
    pub(crate) generics: Generics,
    pub(crate) self_ty: Type,
    pub(crate) attrs: Vec<Attribute>,
    pub(crate) unsafety: Option<Token![unsafe]>,
    /// The items the block writes, by name, and in which builds.
    written: HashMap<String, Written>,
    /// The methods the block marks with `#[dispatch(..)]`, by name, in the
    /// block's order; one name may be marked once per `#[cfg]`.
    marked: Vec<(String, Vec<BlockMethod>)>,
    /// The associated types the block declares, each an override like the
    /// `Name = Type` option.
    pub(crate) declared_types: Vec<(Ident, Type)>,
    /// The items the block writes, emitted as they are.
    pub(crate) user_items: Vec<ImplItem>,
}

impl PartialBlock {
    /// Reads the block. A method marked `#[dispatch(..)]`, or declared
    /// without a body, is the engine's to write; every other item is the
    /// user's.
    pub(crate) fn read(block: ItemImpl, words: Words) -> Result<Self> {
        let mut written: HashMap<String, Written> = HashMap::new();
        let mut marked: Vec<(String, Vec<BlockMethod>)> = vec![];
        let mut declared_types = vec![];
        let mut user_items = vec![];
        for item in block.items {
            let item = match read_item(item, words).1? {
                BlockEntry::Marked(name, method) => {
                    match marked.iter_mut().find(|(marked, _)| *marked == name) {
                        Some((_, methods)) => methods.push(method),
                        None => marked.push((name, vec![method])),
                    }
                    continue;
                }
                BlockEntry::Written(item) => item,
            };
            let named = match &item {
                ImplItem::Fn(function) => Some((&function.sig.ident, &function.attrs)),
                ImplItem::Type(assoc) => {
                    declared_types.push((assoc.ident.clone(), assoc.ty.clone()));
                    Some((&assoc.ident, &assoc.attrs))
                }
                ImplItem::Const(constant) => Some((&constant.ident, &constant.attrs)),
                _ => None,
            };
            if let Some((name, attrs)) = named {
                match written.entry(name.to_string()) {
                    MapEntry::Occupied(entry) => entry.into_mut().add(attrs),
                    MapEntry::Vacant(entry) => {
                        entry.insert(Written::of(&item, attrs));
                    }
                }
            }
            user_items.push(item);
        }
        Ok(Self {
            generics: block.generics,
            self_ty: *block.self_ty,
            attrs: block.attrs,
            unsafety: block.unsafety,
            written,
            marked,
            declared_types,
            user_items,
        })
    }

    /// Returns in which builds the block writes the item `name` itself,
    /// when it writes it at all.
    pub(crate) fn written(&self, name: &str) -> Option<&Written> {
        self.written.get(name)
    }

    /// Returns the marks the block puts on the method `name`.
    pub(crate) fn marked(&self, name: &str) -> &[BlockMethod] {
        self.marked
            .iter()
            .find(|(marked, _)| marked == name)
            .map(|(_, methods)| methods.as_slice())
            .unwrap_or_default()
    }

    /// Returns the marks on the method `name` that the plan follows: every
    /// mark but one a written method of the name leaves no build. A
    /// `#[dispatch(default)]` under the very `#[cfg]` the method is written
    /// under is in no build without that method and writes nothing in one
    /// with it, so leaving it out changes no build; followed, it would ask
    /// a required method for a default beside the method that stands. It is
    /// `overwritten_marks`' to report.
    pub(crate) fn followed(&self, name: &str) -> Vec<&BlockMethod> {
        let written = self.written.get(name);
        self.marked(name)
            .iter()
            .filter(|mark| written.is_none_or(|written| written.overwrites(mark).is_none()))
            .collect()
    }

    /// Returns the sentence of every mark on a method the trait does not
    /// have, in the block's order, each beside the `#[cfg]` attributes its
    /// mark is written under. A marked method is the engine's to write, and
    /// is written when the trait's method of its name is, so a mark that
    /// names no method would be dropped, body and all, where rustc refuses
    /// the same method written in full. The trait is the one this build
    /// has. A method it declares under a `#[cfg]` that does not hold is not
    /// in it, and the carrier names such a method: a mark for one is right,
    /// has nothing to apply to in this build, and is passed over, so that a
    /// block marks a method under a feature of the trait's crate without
    /// knowing whether the feature is on. A carrier written before it named
    /// them cannot tell such a method from a name the trait never had, and
    /// its sentence names the way around. A sentence stands where the
    /// mark's own `#[cfg]` holds, as the mark does. A restatement lists the
    /// methods it forwards and cannot see the rest of the real trait, so
    /// its sentence speaks of the list.
    pub(crate) fn unclaimed_marks(
        &self,
        signatures: &Signatures,
        trait_ident: &Ident,
    ) -> Vec<(Vec<Attribute>, Error)> {
        let methods = method_names(signatures);
        // A name may be a typo of a method the trait has in another build.
        let left_out = signatures.left_out();
        let restated = signatures.remote.is_some();
        let head = |name: &str| {
            if restated {
                format!("the restatement of `{trait_ident}` lists no method `{name}`")
            } else {
                format!("`{trait_ident}` has no method `{name}`")
            }
        };
        let mut sentences = vec![];
        for (name, marks) in &self.marked {
            if methods.contains(name) {
                continue;
            }
            if signatures.compiles_out(name) {
                continue;
            }
            // A macro the trait invokes may declare the method, and the
            // trait has its own sentence for the macro.
            if signatures.invokes_a_macro() {
                continue;
            }
            let near = closest(name, methods.iter().chain(&left_out).map(String::as_str));
            for mark in marks {
                let hint = match (near, restated, mark) {
                    (Some(near), ..) => format!("did you mean `{near}`?"),
                    (None, false, _) if signatures.names_what_it_leaves_out() => {
                        "name a method of the trait, or drop the mark".to_owned()
                    }
                    (None, false, _) => "a method under a `#[cfg]` that does not hold in this build takes its mark under the same `#[cfg]`, until the trait's crate is built with this `whichever`".to_owned(),
                    (None, true, BlockMethod::Default { .. }) => "a method it does not list is left to the trait's default without a mark".to_owned(),
                    (None, true, BlockMethod::Forwarded(_)) => {
                        format!("list `{name}` there to forward it")
                    }
                };
                let head = head(name);
                sentences.push((
                    mark.cfgs(),
                    Error::new(
                        mark.ident().span(),
                        format!("{head}, so this mark applies to nothing; {hint}"),
                    ),
                ));
            }
        }
        sentences
    }

    /// Returns the sentence of every mark that stands beside a method of
    /// its name the block writes in full, where the written method leaves
    /// the mark no build, in the block's order, each beside the `#[cfg]`
    /// attributes its mark is written under. A method written without a
    /// `#[cfg]` is the block's in every build, so a mark of its name, under
    /// a `#[cfg]` or not, applies to nothing, where a hand's second method
    /// of the name is rustc's E0201. A method written under a `#[cfg]`
    /// leaves the other builds to a mark, which is the form the mark is for,
    /// so only a `#[dispatch(default)]` under that very `#[cfg]`, spelled
    /// the same, is reported: it writes nothing rustc could call a
    /// duplicate, where a mark that forwards is written beside the method
    /// and is rustc's to report. Two predicates that overlap without being
    /// spelled alike cannot be told from here. A name the trait does not
    /// have is `unclaimed_marks`' to report, and a written item that is not
    /// a method is not what a mark stands beside.
    pub(crate) fn overwritten_marks(
        &self,
        signatures: &Signatures,
    ) -> Vec<(Vec<Attribute>, Error)> {
        let known = method_names(signatures);
        let mut sentences = vec![];
        for (name, marks) in &self.marked {
            let Some(written) = self.written.get(name) else {
                continue;
            };
            if !known.contains(name) {
                continue;
            }
            for mark in marks {
                let message = match written.overwrites(mark) {
                    Some(Overwritten::InEveryBuild) => format!("`{name}` is written in full in this block, so this mark applies to nothing; drop the mark or the method, or put the method under a `#[cfg]` the mark is not under"),
                    Some(Overwritten::UnderTheSameCfg) => format!("`{name}` is written in full in this block under the same `#[cfg]`, so this mark applies to nothing; drop the mark or the method"),
                    None => continue,
                };
                sentences.push((mark.cfgs(), Error::new(mark.ident().span(), message)));
            }
        }
        sentences
    }

    /// Returns the sentences of a block that lists the methods it forwards
    /// as they are, `forward(..)`. Such a block accounts for every method
    /// of the trait: each is written in the block, marked in it or named in
    /// the list, so that a method the trait gains is one sentence on the
    /// list, naming every such method, and not a forward nobody looked at.
    /// An entry is reported on its own name when it is given twice, when
    /// the block writes or marks the method as well, which says otherwise,
    /// and when it names no method of the trait. A method is accounted for
    /// by its name alone: an item under a `#[cfg]` accounts for it in the
    /// builds that leave the item out too, so that a feature another crate
    /// turns on makes no method missing. What those builds do is the
    /// list's to say, see `ItemWriter::plans`: an entry beside an item
    /// under a `#[cfg]` forwards the method there, and only an entry
    /// beside an item of every build, which leaves it no build, is
    /// reported. An entry for a method the carrier leaves out is right and
    /// is passed over, as a mark for one is. The trait is the one this
    /// build has, and a restatement's is its list.
    pub(crate) fn unaccounted(
        &self,
        list: &ForwardList,
        signatures: &Signatures,
        trait_ident: &Ident,
    ) -> Vec<Error> {
        let methods = method_names(signatures);
        let restated = signatures.remote.is_some();
        let accounted = |name: &str| {
            self.written.get(name).is_some_and(|written| written.method)
                || !self.marked(name).is_empty()
        };
        // How the block holds the method in every build, when it does.
        let held = |name: &str| {
            let written = self
                .written
                .get(name)
                .is_some_and(|written| written.method && written.builds.is_every());
            if written {
                Some("written")
            } else if self.marked(name).iter().any(|mark| mark.cfgs().is_empty()) {
                Some("marked")
            } else {
                None
            }
        };
        let mut errors = vec![];
        let mut entries: Vec<String> = vec![];
        for entry in &list.names {
            let name = entry.to_string();
            if entries.contains(&name) {
                errors.push(Error::new(
                    entry.span(),
                    format!("`{name}` is listed twice in `forward(..)`; list it once"),
                ));
                continue;
            }
            entries.push(name.clone());
            if !methods.contains(&name) {
                if signatures.compiles_out(&name) {
                    continue;
                }
                // A macro the trait invokes may declare the method, as
                // for a mark.
                if signatures.invokes_a_macro() {
                    continue;
                }
                let head = if restated {
                    format!("the restatement of `{trait_ident}` lists no method `{name}`")
                } else {
                    format!("`{trait_ident}` has no method `{name}`")
                };
                let left_out = signatures.left_out();
                let hint = match closest(&name, methods.iter().chain(&left_out).map(String::as_str)) {
                    Some(near) => format!("did you mean `{near}`?"),
                    None if restated => format!("list `{name}` there to forward it"),
                    None if signatures.names_what_it_leaves_out() => {
                        "name a method of the trait, or drop the entry".to_owned()
                    }
                    None => "a method under a `#[cfg]` that does not hold in this build is marked in the block under that `#[cfg]`, until the trait's crate is built with this `whichever`".to_owned(),
                };
                errors.push(Error::new(
                    entry.span(),
                    format!("{head}, so `forward(..)` has nothing to forward by that name; {hint}"),
                ));
                continue;
            }
            if let Some(held) = held(&name) {
                errors.push(Error::new(
                    entry.span(),
                    format!("`{name}` is {held} in this block without a `#[cfg]`, so it is the block's in every build and `forward(..)` has none to forward it in; drop it from the list"),
                ));
            }
        }
        let missing: Vec<String> = methods
            .into_iter()
            .filter(|name| !entries.contains(name) && !accounted(name))
            .collect();
        match missing.as_slice() {
            [] => {}
            [name] => errors.push(Error::new(
                list.key.span(),
                format!("`{name}` is a method of `{trait_ident}` that this block does not write, mark or list, and `forward(..)` has the block account for every method; list it to forward it as it is, write it in the block, or leave a provided method to the trait's default with `#[dispatch(default)]`"),
            )),
            names => errors.push(Error::new(
                list.key.span(),
                format!("{} are methods of `{trait_ident}` that this block does not write, mark or list, and `forward(..)` has the block account for every method; list each to forward it as it is, write it in the block, or leave a provided method to the trait's default with `#[dispatch(default)]`", listed(names)),
            )),
        }
        errors
    }
}

/// Returns the names of the methods the carried trait has.
fn method_names(signatures: &Signatures) -> Vec<String> {
    signatures
        .item
        .items
        .iter()
        .filter_map(|item| match item {
            TraitItem::Fn(function) => Some(function.sig.ident.to_string()),
            _ => None,
        })
        .collect()
}

/// One item of a partial block as read: a method the block marks, which
/// the engine writes, by its name, or an item the block writes itself.
// Short-lived and few; the size difference does not matter here.
#[allow(clippy::large_enum_variant)]
pub(crate) enum BlockEntry {
    Marked(String, BlockMethod),
    Written(ImplItem),
}

/// Reads one item of a partial block, and returns it, or why it cannot be
/// read, beside the `#[cfg]` attributes it is written under. An item that
/// cannot be read is a method without a body and without a mark, which
/// nothing gives a body; a mark that does not parse, names an inherent
/// method's option or stands beside a second; `#[dispatch(default)]` on a
/// method with a body; and a macro invocation, whose items are not seen,
/// so that one it writes would be forwarded as well and defined twice. The
/// `cfg` is the caller's to use: an item is in the block only where it
/// holds, and so is what there is to say about it.
pub(crate) fn read_item(item: ImplItem, words: Words) -> (Vec<Attribute>, Result<BlockEntry>) {
    let item = match BlockItem::read(item) {
        BlockItem::Marked(method) => {
            let cfgs = cfg_attributes(&method.attrs);
            let name = method.sig.ident.to_string();
            let read = BlockMethod::read(method, words);
            return (cfgs, read.map(|method| BlockEntry::Marked(name, method)));
        }
        BlockItem::Bodyless { attrs, sig } => {
            let error = Error::new_spanned(
                &sig,
                match words {
                    Words::Enum => format!("`{}` has no body; forward it with `#[dispatch(*)]` or `#[dispatch(Variant, ..)]`, or leave it to the trait's default with `#[dispatch(default)]`", sig.ident),
                    Words::Struct => format!("`{}` has no body; forward it to the struct's field with `#[dispatch(*)]`, or leave it to the trait's default with `#[dispatch(default)]`", sig.ident),
                },
            );
            return (cfg_attributes(&attrs), Err(error));
        }
        BlockItem::Unread(tokens) => {
            return (vec![], Ok(BlockEntry::Written(ImplItem::Verbatim(tokens))));
        }
        BlockItem::Plain(item) => item,
    };
    let attrs: &[Attribute] = match &item {
        ImplItem::Fn(function) => &function.attrs,
        ImplItem::Type(assoc) => &assoc.attrs,
        ImplItem::Const(constant) => &constant.attrs,
        ImplItem::Macro(invocation) => &invocation.attrs,
        _ => &[],
    };
    let cfgs = cfg_attributes(attrs);
    let read = match &item {
        ImplItem::Macro(invocation) => Err(unread_invocation(invocation)),
        _ => Ok(BlockEntry::Written(item)),
    };
    (cfgs, read)
}

/// Returns the sentence about a macro invocation in a partial impl block,
/// on the invocation.
fn unread_invocation(invocation: &ImplItemMacro) -> Error {
    Error::new_spanned(
        invocation,
        "a macro invocation in a partial impl block is not read, so the items it writes cannot be told from the ones to forward; write the items out in the block",
    )
}

/// The builds in which a partial block writes the items of one name: where
/// any of them exists. `span` is the first such item's, for a message about
/// them.
pub(crate) struct Written {
    pub(crate) builds: Builds,
    pub(crate) span: Span,
    /// Where the first item of the name is named, for a message about
    /// that item alone.
    pub(crate) name: Span,
    /// Whether the first item of the name is a method, which a mark of
    /// that name stands beside; an associated type or const is in another
    /// namespace or cannot share the name.
    method: bool,
    /// The `#[cfg]` predicate of each item of the name written under one,
    /// as the text that tells two predicates apart.
    predicates: Vec<String>,
}

impl Written {
    /// Returns the record of `item`, the first of its name, written under
    /// `attributes`.
    fn of(item: &ImplItem, attributes: &[Attribute]) -> Self {
        let name = match item {
            ImplItem::Fn(function) => function.sig.ident.span(),
            ImplItem::Type(assoc) => assoc.ident.span(),
            ImplItem::Const(constant) => constant.ident.span(),
            _ => item.span(),
        };
        Self {
            builds: Builds::of(attributes),
            span: item.span(),
            name,
            method: matches!(item, ImplItem::Fn(_)),
            predicates: Predicate::of(attributes)
                .iter()
                .map(Predicate::key)
                .collect(),
        }
    }

    /// Records one more item of the name, written under `attributes`.
    fn add(&mut self, attributes: &[Attribute]) {
        let written = std::mem::replace(&mut self.builds, Builds::Never);
        self.builds = written.or(Builds::of(attributes));
        self.predicates
            .extend(Predicate::of(attributes).iter().map(Predicate::key));
    }

    /// Returns how the written method leaves `mark`, a mark on its name, no
    /// build to apply in, when it does. A method written under a `#[cfg]`
    /// leaves the other builds to a mark, and a mark that forwards under
    /// that `#[cfg]` is written beside the method, where rustc reports the
    /// two; a `#[dispatch(default)]` there writes nothing.
    fn overwrites(&self, mark: &BlockMethod) -> Option<Overwritten> {
        if !self.method {
            return None;
        }
        if self.builds.is_every() {
            return Some(Overwritten::InEveryBuild);
        }
        let under_the_same_cfg = matches!(mark, BlockMethod::Default { .. })
            && Predicate::of(&mark.cfgs())
                .is_some_and(|predicate| self.predicates.contains(&predicate.key()));
        under_the_same_cfg.then_some(Overwritten::UnderTheSameCfg)
    }
}

/// How a method written in full leaves a mark of its name no build.
enum Overwritten {
    /// The method is written without a `#[cfg]`, so it is the block's in
    /// every build.
    InEveryBuild,
    /// The mark is `#[dispatch(default)]` under the very `#[cfg]` the
    /// method is written under, spelled the same.
    UnderTheSameCfg,
}

/// A method of a partial block marked `#[dispatch(..)]`.
// Short-lived and few; the size difference does not matter here.
#[allow(clippy::large_enum_variant)]
pub(crate) enum BlockMethod {
    /// `#[dispatch(default)]`: not forwarded and not written, so the
    /// trait's default body stands, in the builds the method's own `#[cfg]`
    /// attributes name. `span` is the mark's, and `ident` the method's name
    /// as the block writes it.
    Default {
        span: Span,
        ident: Ident,
        cfgs: Vec<Attribute>,
    },
    /// `#[dispatch(Variant, ..)]` or `#[dispatch(*)]`: forwarded to the
    /// named variants, with the body for the rest.
    Forwarded(Forwarded),
}

impl BlockMethod {
    /// Reads a marked method by its mark: left to the trait's default, or
    /// forwarded to the variants it names.
    fn read(mut method: Marked, words: Words) -> Result<Self> {
        match method.mark(|mark| TraitMark::read(mark, words))? {
            TraitMark::Default => {
                if let Some(body) = &method.body {
                    return Err(Error::new_spanned(
                        body,
                        format!("`{}` is left to the trait's default, so it takes no body; end the signature with `;`", method.sig.ident),
                    ));
                }
                Ok(BlockMethod::Default {
                    span: method.attribute.span(),
                    cfgs: cfg_attributes(&method.attrs),
                    ident: method.sig.ident,
                })
            }
            TraitMark::Forward(forwarding) => Ok(BlockMethod::Forwarded(Forwarded {
                attrs: method.attrs,
                sig: method.sig,
                body: method.body,
                forwarding,
            })),
        }
    }

    /// Returns the `#[cfg]` attributes the method is written under. Like an
    /// item the block writes, it is the block's where they hold, and the
    /// trait's method is forwarded to every variant where they do not.
    pub(crate) fn cfgs(&self) -> Vec<Attribute> {
        match self {
            BlockMethod::Default { cfgs, .. } => cfgs.clone(),
            BlockMethod::Forwarded(forwarded) => cfg_attributes(&forwarded.attrs),
        }
    }

    /// Returns the method's name as the block writes it, which a message
    /// about the name is written on.
    pub(crate) fn ident(&self) -> &Ident {
        match self {
            BlockMethod::Default { ident, .. } => ident,
            BlockMethod::Forwarded(forwarded) => &forwarded.sig.ident,
        }
    }

    /// Returns the span a message about the method's builds carries.
    pub(crate) fn span(&self) -> Span {
        match self {
            BlockMethod::Default { span, .. } => *span,
            BlockMethod::Forwarded(forwarded) => forwarded.sig.ident.span(),
        }
    }
}

/// What a forwarded block method is written from: the user's own
/// signature and attributes, the body for the variants not named, and the
/// names.
pub(crate) struct Forwarded {
    pub(crate) attrs: Vec<Attribute>,
    pub(crate) sig: Signature,
    pub(crate) body: Option<Block>,
    pub(crate) forwarding: ForwardingOptions,
}

#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream as TokenStream2;
    use quote::quote;
    use syn::parse_quote;

    use super::*;

    fn read(block: ItemImpl) -> PartialBlock {
        match PartialBlock::read(block, Words::Enum) {
            Ok(block) => block,
            Err(error) => panic!("a partial block: {error}"),
        }
    }

    fn refused(block: ItemImpl) -> String {
        match PartialBlock::read(block, Words::Enum) {
            Ok(_) => panic!("expected an error"),
            Err(error) => error.to_string(),
        }
    }

    /// The `#[cfg]` the block writes the item `name` under, `None` for an
    /// item of every build.
    fn written_under(block: &PartialBlock, name: &str) -> Option<String> {
        block
            .written(name)
            .expect("an item the block writes")
            .builds
            .attribute(Span::call_site())
            .map(|attribute| attribute.to_string())
    }

    fn spelled(tokens: TokenStream2) -> Option<String> {
        Some(tokens.to_string())
    }

    #[test]
    fn the_block_records_the_builds_it_writes_each_item_in() {
        let block = read(parse_quote! {
            impl Shape for Any {
                type Output = u32;
                const SIDES: u32 = 4;
                fn area(&self) -> u32 { 1 }
                #[cfg(unix)]
                fn name(&self) -> &str { "unix" }
                #[cfg(not(unix))]
                fn name(&self) -> &str { "other" }
                #[cfg(test)]
                fn label(&self) {}
                #[dispatch(*)]
                fn perimeter(&self) -> u32;
            }
        });
        assert_eq!(written_under(&block, "Output"), None);
        assert_eq!(written_under(&block, "SIDES"), None);
        assert_eq!(written_under(&block, "area"), None);
        assert_eq!(
            written_under(&block, "name"),
            spelled(quote!(#[cfg(any(unix, not(unix)))]))
        );
        assert_eq!(
            written_under(&block, "label"),
            spelled(quote!(#[cfg(test)]))
        );
        assert!(
            block.written("perimeter").is_none(),
            "a marked method is the engine's to write"
        );
        assert!(block.written("missing").is_none());
        assert_eq!(block.user_items.len(), 6);
        assert_eq!(block.declared_types.len(), 1);
        assert_eq!(block.declared_types[0].0, "Output");
    }

    #[test]
    fn the_block_marks_a_method_for_forwarding_or_for_the_default_once_per_cfg() {
        let block = read(parse_quote! {
            impl Shape for Any {
                #[dispatch(default)]
                fn sides(&self) -> u32;
                #[dispatch(*)]
                fn perimeter(&self) -> u32;
                #[cfg(unix)]
                #[dispatch(Square)]
                fn kind(&self) -> u32 { 0 }
                #[cfg(not(unix))]
                #[dispatch(default)]
                fn kind(&self) -> u32;
            }
        });
        assert!(matches!(
            block.marked("sides"),
            [BlockMethod::Default { cfgs, .. }] if cfgs.is_empty()
        ));
        assert!(matches!(
            block.marked("perimeter"),
            [BlockMethod::Forwarded(forwarded)] if forwarded.forwarding.all && forwarded.body.is_none()
        ));
        let kind = block.marked("kind");
        assert_eq!(kind.len(), 2);
        assert!(matches!(
            &kind[0],
            BlockMethod::Forwarded(forwarded) if forwarded.body.is_some() && forwarded.forwarding.variants.len() == 1
        ));
        assert!(matches!(&kind[1], BlockMethod::Default { .. }));
        assert!(kind.iter().all(|method| method.cfgs().len() == 1));
        assert!(block.marked("area").is_empty());
        assert!(block.user_items.is_empty() && block.declared_types.is_empty());
    }

    #[test]
    fn a_method_left_to_the_default_takes_no_body() {
        let error = refused(parse_quote! {
            impl Shape for Any {
                #[dispatch(default)]
                fn sides(&self) -> u32 { 4 }
            }
        });
        assert_eq!(
            error,
            "`sides` is left to the trait's default, so it takes no body; end the signature with `;`"
        );
    }

    #[test]
    fn a_bodyless_method_without_a_mark_and_a_macro_invocation_are_refused() {
        let bodyless = refused(parse_quote! {
            impl Shape for Any {
                fn area(&self) -> u32;
            }
        });
        assert!(
            bodyless.starts_with("`area` has no body; forward it with `#[dispatch(*)]`"),
            "{bodyless}"
        );
        let invocation = refused(parse_quote! {
            impl Shape for Any {
                sides!();
            }
        });
        assert!(
            invocation.starts_with("a macro invocation in a partial impl block is not read"),
            "{invocation}"
        );
        let twice = refused(parse_quote! {
            impl Shape for Any {
                #[dispatch(default)]
                #[dispatch(*)]
                fn sides(&self) -> u32;
            }
        });
        assert!(
            twice.starts_with("one `#[dispatch(..)]` per method"),
            "{twice}"
        );
    }

    #[test]
    fn a_bodyless_method_over_a_struct_is_forwarded_to_its_field() {
        let block: ItemImpl = parse_quote! {
            impl Shape for Wrapper {
                fn area(&self) -> u32;
            }
        };
        let Err(error) = PartialBlock::read(block, Words::Struct) else {
            panic!("expected an error");
        };
        assert_eq!(
            error.to_string(),
            "`area` has no body; forward it to the struct's field with `#[dispatch(*)]`, or leave it to the trait's default with `#[dispatch(default)]`"
        );
    }

    /// The carried `Store` of a carrier that names what it leaves out,
    /// here nothing.
    fn store(remote: Option<syn::Path>) -> Signatures {
        Signatures {
            absent: Some(vec![]),
            item: parse_quote! {
                trait Store {
                    fn get(&self) -> u32;
                    fn purge_all(&self) -> u32 { 0 }
                }
            },
            remote,
            provided: vec![],
        }
    }

    /// The sentences of the block's unclaimed marks, each beside the
    /// `#[cfg]` attributes it is written under, spelled.
    fn unclaimed(block: ItemImpl, signatures: &Signatures) -> Vec<(Vec<String>, String)> {
        read(block)
            .unclaimed_marks(signatures, &parse_quote!(Store))
            .into_iter()
            .map(|(cfgs, error)| {
                let cfgs = cfgs.iter().map(|attr| quote!(#attr).to_string()).collect();
                (cfgs, error.to_string())
            })
            .collect()
    }

    /// The carried `Store` of a carrier that leaves the methods `absent`
    /// names out of this build.
    fn store_without(absent: &[&str]) -> Signatures {
        let absent = absent
            .iter()
            .map(|name| Ident::new(name, Span::call_site()))
            .collect();
        Signatures {
            absent: Some(absent),
            ..store(None)
        }
    }

    /// The carried `Store` of a carrier written before carriers named what
    /// they leave out.
    fn older_store() -> Signatures {
        Signatures {
            absent: None,
            ..store(None)
        }
    }

    fn far(name: &str) -> String {
        format!("`Store` has no method `{name}`, so this mark applies to nothing; name a method of the trait, or drop the mark")
    }

    fn far_behind_an_older_carrier(name: &str) -> String {
        format!("`Store` has no method `{name}`, so this mark applies to nothing; a method under a `#[cfg]` that does not hold in this build takes its mark under the same `#[cfg]`, until the trait's crate is built with this `whichever`")
    }

    /// The carried `Store` of a trait that invokes a macro among its
    /// items, which may declare any method.
    fn store_with_a_macro() -> Signatures {
        Signatures {
            item: parse_quote! {
                trait Store {
                    fn get(&self) -> u32;
                    fn purge_all(&self) -> u32 { 0 }
                    methods!();
                }
            },
            ..store(None)
        }
    }

    #[test]
    fn a_mark_a_traits_macro_may_declare_is_passed_over() {
        assert!(!store(None).invokes_a_macro());
        assert!(store_with_a_macro().invokes_a_macro());
        let block = || -> ItemImpl {
            parse_quote! {
                impl Store for Any {
                    #[dispatch(*)]
                    fn get(&self) -> u32;
                    #[dispatch(default)]
                    fn wipe(&self) -> u32;
                    #[dispatch(*)]
                    fn gte(&self) -> u32;
                }
            }
        };
        let sentences = unclaimed(block(), &store_with_a_macro());
        assert!(
            sentences.is_empty(),
            "the trait's macro is a sentence of its own: {sentences:?}"
        );
        assert_eq!(
            unclaimed(block(), &store(None)),
            vec![
                (vec![], far("wipe")),
                (
                    vec![],
                    "`Store` has no method `gte`, so this mark applies to nothing; did you mean `get`?"
                        .to_owned()
                ),
            ],
            "without the macro the same marks apply to nothing"
        );
    }

    #[test]
    fn a_mark_on_a_method_of_the_trait_is_claimed() {
        let sentences = unclaimed(
            parse_quote! {
                impl Store for Any {
                    #[dispatch(*)]
                    fn get(&self) -> u32;
                    #[cfg(unix)]
                    #[dispatch(default)]
                    fn purge_all(&self) -> u32;
                    fn other(&self) -> u32 { 1 }
                }
            },
            &store(None),
        );
        assert!(sentences.is_empty(), "{sentences:?}");
    }

    #[test]
    fn unclaimed_marks_come_back_in_the_blocks_order_with_their_cfgs() {
        let sentences = unclaimed(
            parse_quote! {
                impl Store for Any {
                    #[dispatch(default)]
                    fn wipe(&self) -> u32;
                    #[dispatch(*)]
                    fn get(&self) -> u32;
                    #[cfg(unix)]
                    #[cfg(test)]
                    #[dispatch(Disk)]
                    fn rename(&self) -> u32 { 2 }
                    #[dispatch(*)]
                    fn compact(&self) -> u32 {
                        match self {
                            Self::Empty => 3,
                        }
                    }
                }
            },
            &store(None),
        );
        let unix = quote!(#[cfg(unix)]).to_string();
        let test = quote!(#[cfg(test)]).to_string();
        assert_eq!(
            sentences,
            vec![
                (vec![], far("wipe")),
                (vec![unix, test], far("rename")),
                (vec![], far("compact")),
            ]
        );
    }

    #[test]
    fn one_name_marked_under_two_cfgs_gives_two_sentences() {
        let sentences = unclaimed(
            parse_quote! {
                impl Store for Any {
                    #[cfg(unix)]
                    #[dispatch(default)]
                    fn wipe(&self) -> u32;
                    #[cfg(not(unix))]
                    #[dispatch(*)]
                    fn wipe(&self) -> u32;
                }
            },
            &store(None),
        );
        assert_eq!(
            sentences,
            vec![
                (vec![quote!(#[cfg(unix)]).to_string()], far("wipe")),
                (vec![quote!(#[cfg(not(unix))]).to_string()], far("wipe")),
            ]
        );
    }

    #[test]
    fn a_mark_for_a_method_the_carrier_leaves_out_is_passed_over() {
        let sentences = unclaimed(
            parse_quote! {
                impl Store for Any {
                    #[dispatch(default)]
                    fn compact(&self) -> u32;
                    #[dispatch(*)]
                    fn vacuum(&self) -> u32;
                    #[cfg(unix)]
                    #[dispatch(Disk)]
                    fn vacuum(&self) -> u32 { 1 }
                    #[dispatch(*)]
                    fn wipe(&self) -> u32;
                }
            },
            &store_without(&["compact", "vacuum"]),
        );
        assert_eq!(sentences, vec![(vec![], far("wipe"))]);
    }

    #[test]
    fn a_name_near_a_method_the_carrier_leaves_out_names_the_method() {
        // The trait has `compact` in another build, so a mark of a name near
        // it is a misspelling of it, though this build lacks the method.
        let sentences = unclaimed(
            parse_quote! {
                impl Store for Any {
                    #[dispatch(default)]
                    fn compactt(&self) -> u32;
                }
            },
            &store_without(&["compact"]),
        );
        assert_eq!(
            sentences,
            vec![(
                vec![],
                "`Store` has no method `compactt`, so this mark applies to nothing; did you mean `compact`?".to_owned()
            )]
        );
    }

    #[test]
    fn behind_an_older_carrier_a_mark_for_no_method_names_the_cfg_way_around() {
        let sentences = unclaimed(
            parse_quote! {
                impl Store for Any {
                    #[dispatch(default)]
                    fn compact(&self) -> u32;
                    #[cfg(unix)]
                    #[dispatch(*)]
                    fn wipe(&self) -> u32;
                    #[dispatch(*)]
                    fn gte(&self) -> u32;
                }
            },
            &older_store(),
        );
        assert_eq!(
            sentences,
            vec![
                (vec![], far_behind_an_older_carrier("compact")),
                (
                    vec![quote!(#[cfg(unix)]).to_string()],
                    far_behind_an_older_carrier("wipe")
                ),
                (
                    vec![],
                    "`Store` has no method `gte`, so this mark applies to nothing; did you mean `get`?".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_mark_a_typo_from_a_method_names_the_method() {
        let sentences = unclaimed(
            parse_quote! {
                impl Store for Any {
                    #[dispatch(default)]
                    fn purge_al(&self) -> u32;
                    #[dispatch(*)]
                    fn purg_al(&self) -> u32;
                    #[dispatch(*)]
                    fn gte(&self) -> u32;
                }
            },
            &store(None),
        );
        let near = |name: &str, method: &str| {
            format!("`Store` has no method `{name}`, so this mark applies to nothing; did you mean `{method}`?")
        };
        assert_eq!(
            sentences,
            vec![
                (vec![], near("purge_al", "purge_all")),
                (vec![], near("purg_al", "purge_all")),
                (vec![], near("gte", "get")),
            ]
        );
    }

    #[test]
    fn over_a_restatement_a_mark_speaks_of_the_list() {
        let sentences = unclaimed(
            parse_quote! {
                impl Store for Any {
                    #[dispatch(default)]
                    fn second(&self) -> u32;
                    #[dispatch(*)]
                    fn third(&self) -> u32;
                    #[dispatch(*)]
                    fn purge_al(&self) -> u32;
                }
            },
            &store(Some(parse_quote!(real::Store))),
        );
        assert_eq!(
            sentences,
            vec![
                (
                    vec![],
                    "the restatement of `Store` lists no method `second`, so this mark applies to nothing; a method it does not list is left to the trait's default without a mark".to_owned()
                ),
                (
                    vec![],
                    "the restatement of `Store` lists no method `third`, so this mark applies to nothing; list `third` there to forward it".to_owned()
                ),
                (
                    vec![],
                    "the restatement of `Store` lists no method `purge_al`, so this mark applies to nothing; did you mean `purge_all`?".to_owned()
                ),
            ]
        );
    }

    /// The sentences of the block's marks beside a method it writes in
    /// full, each beside the `#[cfg]` attributes its mark is written under,
    /// spelled.
    fn overwritten(block: ItemImpl) -> Vec<(Vec<String>, String)> {
        read(block)
            .overwritten_marks(&store(None))
            .into_iter()
            .map(|(cfgs, error)| {
                let cfgs = cfgs.iter().map(|attr| quote!(#attr).to_string()).collect();
                (cfgs, error.to_string())
            })
            .collect()
    }

    fn in_every_build(name: &str) -> String {
        format!("`{name}` is written in full in this block, so this mark applies to nothing; drop the mark or the method, or put the method under a `#[cfg]` the mark is not under")
    }

    fn under_the_same_cfg(name: &str) -> String {
        format!("`{name}` is written in full in this block under the same `#[cfg]`, so this mark applies to nothing; drop the mark or the method")
    }

    #[test]
    fn every_mark_beside_a_method_written_in_every_build_is_a_sentence() {
        let sentences = overwritten(parse_quote! {
            impl Store for Any {
                fn get(&self) -> u32 { 1 }
                #[dispatch(default)]
                fn get(&self) -> u32;
                #[cfg(unix)]
                #[dispatch(*)]
                fn get(&self) -> u32;
                #[dispatch(Disk)]
                fn purge_all(&self) -> u32 { 2 }
                fn purge_all(&self) -> u32 { 3 }
            }
        });
        assert_eq!(
            sentences,
            vec![
                (vec![], in_every_build("get")),
                (
                    vec![quote!(#[cfg(unix)]).to_string()],
                    in_every_build("get")
                ),
                (vec![], in_every_build("purge_all")),
            ]
        );
    }

    #[test]
    fn a_default_mark_under_the_written_methods_cfg_is_a_sentence() {
        let sentences = overwritten(parse_quote! {
            impl Store for Any {
                #[cfg(unix)]
                #[cfg(test)]
                fn get(&self) -> u32 { 1 }
                #[cfg(unix)]
                #[cfg(test)]
                #[dispatch(default)]
                fn get(&self) -> u32;
                #[cfg(unix)]
                fn purge_all(&self) -> u32 { 2 }
                #[cfg(not(unix))]
                fn purge_all(&self) -> u32 { 3 }
                #[cfg(not(unix))]
                #[dispatch(default)]
                fn purge_all(&self) -> u32;
            }
        });
        let unix = quote!(#[cfg(unix)]).to_string();
        let test = quote!(#[cfg(test)]).to_string();
        let not_unix = quote!(#[cfg(not(unix))]).to_string();
        assert_eq!(
            sentences,
            vec![
                (vec![unix, test], under_the_same_cfg("get")),
                (vec![not_unix], under_the_same_cfg("purge_all")),
            ]
        );
    }

    #[test]
    fn a_mark_the_written_method_leaves_builds_to_is_not_a_sentence() {
        let sentences = overwritten(parse_quote! {
            impl Store for Any {
                // Written under a `cfg`, marked without one: the mark takes
                // the other builds.
                #[cfg(unix)]
                fn get(&self) -> u32 { 1 }
                #[dispatch(default)]
                fn get(&self) -> u32;
                // Written under one `cfg`, left to the default under
                // another.
                #[cfg(unix)]
                fn purge_all(&self) -> u32 { 2 }
                #[cfg(not(unix))]
                #[dispatch(default)]
                fn purge_all(&self) -> u32;
            }
        });
        assert!(sentences.is_empty(), "{sentences:?}");
    }

    #[test]
    fn a_forwarding_mark_under_the_written_methods_cfg_is_left_to_rustc() {
        let sentences = overwritten(parse_quote! {
            impl Store for Any {
                #[cfg(unix)]
                fn get(&self) -> u32 { 1 }
                #[cfg(unix)]
                #[dispatch(*)]
                fn get(&self) -> u32;
                #[cfg(unix)]
                fn purge_all(&self) -> u32 { 2 }
                #[cfg(unix)]
                #[dispatch(Disk)]
                fn purge_all(&self) -> u32 { 3 }
            }
        });
        assert!(sentences.is_empty(), "{sentences:?}");
    }

    #[test]
    fn a_predicate_spelled_otherwise_is_not_the_same_cfg() {
        let sentences = overwritten(parse_quote! {
            impl Store for Any {
                #[cfg(not(windows))]
                fn get(&self) -> u32 { 1 }
                #[cfg(unix)]
                #[dispatch(default)]
                fn get(&self) -> u32;
            }
        });
        assert!(sentences.is_empty(), "{sentences:?}");
    }

    #[test]
    fn a_name_the_trait_does_not_have_is_left_to_unclaimed_marks() {
        let block: ItemImpl = parse_quote! {
            impl Store for Any {
                fn wipe(&self) -> u32 { 1 }
                #[dispatch(default)]
                fn wipe(&self) -> u32;
            }
        };
        assert!(overwritten(block.clone()).is_empty());
        assert_eq!(unclaimed(block, &store(None)), vec![(vec![], far("wipe"))]);
    }

    #[test]
    fn a_written_item_that_is_not_a_method_is_not_beside_a_mark() {
        let sentences = overwritten(parse_quote! {
            impl Store for Any {
                type get = u32;
                #[dispatch(default)]
                fn get(&self) -> u32;
                const purge_all: u32 = 0;
                #[dispatch(*)]
                fn purge_all(&self) -> u32;
            }
        });
        assert!(sentences.is_empty(), "{sentences:?}");
    }

    /// The marks the plan follows on the method `name`, each spelled as
    /// the kind of mark and the `#[cfg]` attributes it is written under.
    fn followed(block: &PartialBlock, name: &str) -> Vec<(&'static str, Vec<String>)> {
        block
            .followed(name)
            .into_iter()
            .map(|mark| {
                let kind = match mark {
                    BlockMethod::Default { .. } => "default",
                    BlockMethod::Forwarded(_) => "forwarded",
                };
                let cfgs = mark
                    .cfgs()
                    .iter()
                    .map(|attr| quote!(#attr).to_string())
                    .collect();
                (kind, cfgs)
            })
            .collect()
    }

    #[test]
    fn the_plan_leaves_out_a_default_mark_under_the_written_methods_cfg() {
        let block = read(parse_quote! {
            impl Store for Any {
                #[cfg(unix)]
                fn get(&self) -> u32 { 1 }
                #[cfg(unix)]
                #[dispatch(default)]
                fn get(&self) -> u32;
            }
        });
        assert!(followed(&block, "get").is_empty());
    }

    #[test]
    fn the_plan_leaves_out_every_mark_beside_a_method_written_in_every_build() {
        let block = read(parse_quote! {
            impl Store for Any {
                fn get(&self) -> u32 { 1 }
                #[dispatch(default)]
                fn get(&self) -> u32;
                #[cfg(unix)]
                #[dispatch(*)]
                fn get(&self) -> u32;
                #[cfg(not(unix))]
                #[dispatch(Disk)]
                fn get(&self) -> u32 { 2 }
            }
        });
        assert_eq!(block.marked("get").len(), 3);
        assert!(followed(&block, "get").is_empty());
    }

    #[test]
    fn the_plan_follows_a_mark_the_written_method_leaves_builds_to() {
        let block = read(parse_quote! {
            impl Store for Any {
                // A mark without a `cfg` beside a method written under one.
                #[cfg(unix)]
                fn get(&self) -> u32 { 1 }
                #[dispatch(*)]
                fn get(&self) -> u32;
                // A default under another `cfg`, and a forwarding mark
                // under the same one, which rustc reports beside the method.
                #[cfg(unix)]
                fn purge_all(&self) -> u32 { 2 }
                #[cfg(not(unix))]
                #[dispatch(default)]
                fn purge_all(&self) -> u32;
                #[cfg(unix)]
                #[dispatch(*)]
                fn purge_all(&self) -> u32;
                // A name the block does not write.
                #[dispatch(default)]
                fn wipe(&self) -> u32;
                #[cfg(unix)]
                #[dispatch(Disk)]
                fn flush(&self) -> u32 { 3 }
            }
        });
        let unix = quote!(#[cfg(unix)]).to_string();
        let not_unix = quote!(#[cfg(not(unix))]).to_string();
        assert_eq!(followed(&block, "get"), vec![("forwarded", vec![])]);
        assert_eq!(
            followed(&block, "purge_all"),
            vec![
                ("default", vec![not_unix]),
                ("forwarded", vec![unix.clone()])
            ]
        );
        assert_eq!(followed(&block, "wipe"), vec![("default", vec![])]);
        assert_eq!(followed(&block, "flush"), vec![("forwarded", vec![unix])]);
        assert!(followed(&block, "missing").is_empty());
    }

    /// The carried `Store` of a decorator's trait, with an associated type
    /// and const, which `forward(..)` does not speak of, and a method
    /// without a receiver, which it does.
    fn ledger(absent: Option<&[&str]>) -> Signatures {
        Signatures {
            absent: absent.map(|absent| {
                absent
                    .iter()
                    .map(|name| Ident::new(name, Span::call_site()))
                    .collect()
            }),
            item: parse_quote! {
                trait Store {
                    type Error;
                    const LIMIT: u32;
                    fn get(&self) -> u32;
                    fn audit(&self) -> u32 { 0 }
                    fn rotate(&self) -> u32 { 0 }
                    fn kinds() -> u32 { 1 }
                }
            },
            remote: None,
            provided: vec![],
        }
    }

    /// The sentences of `block` with the attribute `forward(list)` over
    /// `signatures`, in the order they come.
    fn accounted(block: ItemImpl, list: &str, signatures: &Signatures) -> Vec<String> {
        let options: crate::options::TraitOptions =
            syn::parse_str(&format!("forward({list})")).expect("a forward list");
        let list = options.forward.expect("a forward list");
        read(block)
            .unaccounted(&list, signatures, &parse_quote!(Store))
            .into_iter()
            .map(|error| error.to_string())
            .collect()
    }

    fn not_accounted(names: &str, one: bool) -> String {
        if one {
            format!("{names} is a method of `Store` that this block does not write, mark or list, and `forward(..)` has the block account for every method; list it to forward it as it is, write it in the block, or leave a provided method to the trait's default with `#[dispatch(default)]`")
        } else {
            format!("{names} are methods of `Store` that this block does not write, mark or list, and `forward(..)` has the block account for every method; list each to forward it as it is, write it in the block, or leave a provided method to the trait's default with `#[dispatch(default)]`")
        }
    }

    fn nothing_to_forward(name: &str, hint: &str) -> String {
        format!("`Store` has no method `{name}`, so `forward(..)` has nothing to forward by that name; {hint}")
    }

    fn held_as_well(name: &str, held: &str) -> String {
        format!("`{name}` is {held} in this block without a `#[cfg]`, so it is the block's in every build and `forward(..)` has none to forward it in; drop it from the list")
    }

    #[test]
    fn a_block_that_writes_marks_or_lists_every_method_is_accounted_for() {
        let written_and_marked: ItemImpl = parse_quote! {
            impl Store for Any {
                type Error = u8;
                fn get(&self) -> u32 { 1 }
                #[dispatch(default)]
                fn audit(&self) -> u32;
                #[dispatch(*)]
                fn rotate(&self) -> u32;
                #[dispatch(default)]
                fn kinds() -> u32;
            }
        };
        let sentences = accounted(written_and_marked, "", &ledger(Some(&[])));
        assert!(sentences.is_empty(), "{sentences:?}");
        let listed: ItemImpl = parse_quote!(impl Store for Any {});
        let sentences = accounted(listed, "get, audit, rotate, kinds", &ledger(Some(&[])));
        assert!(sentences.is_empty(), "{sentences:?}");
    }

    #[test]
    fn the_methods_not_accounted_for_are_one_sentence_naming_them_all() {
        let one: ItemImpl = parse_quote! {
            impl Store for Any {
                fn get(&self) -> u32 { 1 }
                #[dispatch(default)]
                fn rotate(&self) -> u32;
            }
        };
        assert_eq!(
            accounted(one, "kinds", &ledger(Some(&[]))),
            vec![not_accounted("`audit`", true)]
        );
        let two: ItemImpl = parse_quote! {
            impl Store for Any {
                fn get(&self) -> u32 { 1 }
            }
        };
        assert_eq!(
            accounted(two, "kinds", &ledger(Some(&[]))),
            vec![not_accounted("`audit` and `rotate`", false)]
        );
        // A method without a receiver counts like any other, and the
        // methods come in the trait's order.
        let none: ItemImpl = parse_quote!(impl Store for Any {});
        assert_eq!(
            accounted(none, "", &ledger(Some(&[]))),
            vec![not_accounted("`get`, `audit`, `rotate` and `kinds`", false)]
        );
    }

    #[test]
    fn a_bad_entry_is_a_sentence_of_its_own_before_the_methods_left_out() {
        let block: ItemImpl = parse_quote! {
            impl Store for Any {
                fn get(&self) -> u32 { 1 }
                #[dispatch(default)]
                fn rotate(&self) -> u32;
            }
        };
        assert_eq!(
            accounted(
                block,
                "kinds, wipe, get, adit, kinds, rotate",
                &ledger(Some(&[]))
            ),
            vec![
                nothing_to_forward("wipe", "name a method of the trait, or drop the entry"),
                held_as_well("get", "written"),
                nothing_to_forward("adit", "did you mean `audit`?"),
                "`kinds` is listed twice in `forward(..)`; list it once".to_owned(),
                held_as_well("rotate", "marked"),
                not_accounted("`audit`", true),
            ]
        );
    }

    #[test]
    fn an_entry_given_twice_is_told_once_per_repetition() {
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        let twice = "`get` is listed twice in `forward(..)`; list it once".to_owned();
        assert_eq!(
            accounted(
                block,
                "get, audit, get, rotate, kinds, get",
                &ledger(Some(&[]))
            ),
            vec![twice.clone(), twice]
        );
    }

    #[test]
    fn a_mark_with_a_body_and_a_forwarding_mark_are_marks() {
        let block: ItemImpl = parse_quote! {
            impl Store for Any {
                #[dispatch(Disk)]
                fn get(&self) -> u32 { 1 }
                #[dispatch(*)]
                fn audit(&self) -> u32;
            }
        };
        assert_eq!(
            accounted(block, "get, audit, rotate, kinds", &ledger(Some(&[]))),
            vec![
                held_as_well("get", "marked"),
                held_as_well("audit", "marked")
            ]
        );
    }

    #[test]
    fn an_entry_a_traits_macro_may_declare_is_passed_over() {
        let signatures = Signatures {
            item: parse_quote! {
                trait Store {
                    fn get(&self) -> u32;
                    fn audit(&self) -> u32 { 0 }
                    methods!();
                }
            },
            ..ledger(Some(&[]))
        };
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        assert!(
            accounted(block.clone(), "get, audit, compact, gte", &signatures).is_empty(),
            "an entry for a name the macro may declare draws no sentence"
        );
        assert_eq!(
            accounted(block, "get, compact", &signatures),
            vec![not_accounted("`audit`", true)],
            "a method the trait writes out is still accounted for"
        );
    }

    #[test]
    fn an_entry_for_a_method_the_carrier_leaves_out_is_passed_over() {
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        let sentences = accounted(
            block,
            "get, audit, rotate, kinds, compact, vacuum",
            &ledger(Some(&["compact", "vacuum"])),
        );
        assert!(sentences.is_empty(), "{sentences:?}");
    }

    #[test]
    fn a_method_the_carrier_leaves_out_needs_no_entry() {
        // The trait has no `compact` in this build, so nothing forwards it,
        // and the block needs say nothing of it.
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        let sentences = accounted(
            block,
            "get, audit, rotate, kinds",
            &ledger(Some(&["compact"])),
        );
        assert!(sentences.is_empty(), "{sentences:?}");
    }

    #[test]
    fn an_entry_near_a_method_the_carrier_leaves_out_names_the_method() {
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        assert_eq!(
            accounted(
                block,
                "get, audit, rotate, kinds, compactt",
                &ledger(Some(&["compact"]))
            ),
            vec![nothing_to_forward("compactt", "did you mean `compact`?")]
        );
    }

    #[test]
    fn behind_an_older_carrier_an_entry_for_no_method_names_the_cfg_way_around() {
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        assert_eq!(
            accounted(block, "get, audit, rotate, kinds, compact, gte", &ledger(None)),
            vec![
                nothing_to_forward(
                    "compact",
                    "a method under a `#[cfg]` that does not hold in this build is marked in the block under that `#[cfg]`, until the trait's crate is built with this `whichever`"
                ),
                nothing_to_forward("gte", "did you mean `get`?"),
            ]
        );
    }

    #[test]
    fn over_a_restatement_an_entry_speaks_of_the_list() {
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        assert_eq!(
            accounted(block, "get, purge_all, wipe, purge_al", &store(Some(parse_quote!(real::Store)))),
            vec![
                "the restatement of `Store` lists no method `wipe`, so `forward(..)` has nothing to forward by that name; list `wipe` there to forward it".to_owned(),
                "the restatement of `Store` lists no method `purge_al`, so `forward(..)` has nothing to forward by that name; did you mean `purge_all`?".to_owned(),
            ]
        );
        let unlisted: ItemImpl = parse_quote!(impl Store for Any {});
        assert_eq!(
            accounted(unlisted, "get", &store(Some(parse_quote!(real::Store)))),
            vec![not_accounted("`purge_all`", true)],
            "the methods to account for are the restatement's"
        );
    }

    #[test]
    fn an_item_under_a_cfg_accounts_for_its_method_in_every_build() {
        let block: ItemImpl = parse_quote! {
            impl Store for Any {
                #[cfg(unix)]
                fn get(&self) -> u32 { 1 }
                #[cfg(not(unix))]
                #[dispatch(default)]
                fn audit(&self) -> u32;
                #[cfg(test)]
                #[dispatch(*)]
                fn rotate(&self) -> u32;
            }
        };
        assert_eq!(
            accounted(block.clone(), "kinds", &ledger(Some(&[]))),
            Vec::<String>::new()
        );
        let sentences = accounted(block, "kinds, get, audit, rotate", &ledger(Some(&[])));
        assert!(
            sentences.is_empty(),
            "an entry beside an item under a `#[cfg]` forwards the builds the item leaves: {sentences:?}"
        );
    }

    #[test]
    fn an_entry_beside_an_item_of_every_build_is_a_sentence() {
        // `get` is written under a `#[cfg]` and also without one, and
        // `audit` is marked under a `#[cfg]` and also without one: the item
        // without a `#[cfg]` holds the method in every build, so the entry
        // forwards it in none.
        let block: ItemImpl = parse_quote! {
            impl Store for Any {
                #[cfg(unix)]
                #[dispatch(*)]
                fn get(&self) -> u32;
                fn get(&self) -> u32 { 1 }
                #[cfg(unix)]
                #[dispatch(*)]
                fn audit(&self) -> u32;
                #[dispatch(default)]
                fn audit(&self) -> u32;
                #[cfg(unix)]
                fn rotate(&self) -> u32 { 2 }
            }
        };
        assert_eq!(
            accounted(block, "kinds, get, audit, rotate", &ledger(Some(&[]))),
            vec![
                held_as_well("get", "written"),
                held_as_well("audit", "marked")
            ]
        );
    }

    #[test]
    fn an_associated_item_spelled_as_a_method_does_not_account_for_it() {
        let block: ItemImpl = parse_quote! {
            impl Store for Any {
                type Error = u8;
                const LIMIT: u32 = 4;
                type get = u32;
                const audit: u32 = 0;
            }
        };
        assert_eq!(
            accounted(block.clone(), "rotate, kinds", &ledger(Some(&[]))),
            vec![not_accounted("`get` and `audit`", false)]
        );
        let sentences = accounted(block, "get, audit, rotate, kinds", &ledger(Some(&[])));
        assert!(
            sentences.is_empty(),
            "an entry beside a type or a const of its spelling is no method written: {sentences:?}"
        );
    }

    #[test]
    fn an_associated_type_or_const_needs_no_entry() {
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        let sentences = accounted(block, "get, audit, rotate, kinds", &ledger(Some(&[])));
        assert!(sentences.is_empty(), "{sentences:?}");
        let block: ItemImpl = parse_quote!(impl Store for Any {});
        assert_eq!(
            accounted(
                block,
                "get, audit, rotate, kinds, Error, LIMIT",
                &ledger(Some(&[]))
            ),
            vec![
                nothing_to_forward("Error", "name a method of the trait, or drop the entry"),
                nothing_to_forward("LIMIT", "name a method of the trait, or drop the entry"),
            ],
            "an entry names a method"
        );
    }
}
