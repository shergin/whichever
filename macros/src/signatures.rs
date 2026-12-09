//! The trait as its carrier holds it.
//!
//! A carrier holds the trait's signatures and names the methods the trait
//! gives a default body; a carrier of the first prefix held the bodies
//! themselves. `implement!` reads either into [`Signatures`], which answers
//! for a method what the generators ask of it, so that the difference
//! between the two prefixes stops here.
use syn::{Attribute, Expr, Ident, ItemTrait, Path, Result, TraitItem, TraitItemFn};

use crate::options::method_mismatch;
use crate::subject::is_deprecated;

/// The trait as carried: its declaration, the path it is implemented at
/// when the declaration restates another crate's trait, and the methods it
/// gives a default body.
pub(crate) struct Signatures {
    /// The trait's declaration: its name, its generics and its items, each
    /// with the attributes the carrier kept.
    pub(crate) item: ItemTrait,
    /// The real path of a trait restated with `remote = ..`, which the impl
    /// is written for.
    pub(crate) remote: Option<Path>,
    /// The methods the trait gives a default body, as a carrier that leaves
    /// the bodies behind names them.
    pub(crate) provided: Vec<Ident>,
    /// The methods the trait has in other builds and not in this one, each
    /// under a `#[cfg]` that does not hold where the carrier was compiled,
    /// as a carrier that names them says; `None` from a carrier written
    /// before it did, which says nothing of them.
    pub(crate) absent: Option<Vec<Ident>>,
}

impl Signatures {
    /// Returns whether the trait has a method `name` in another build and
    /// not in this one. A name a block gives for such a method is right,
    /// and has nothing to apply to here.
    pub(crate) fn compiles_out(&self, name: &str) -> bool {
        self.absent
            .as_ref()
            .is_some_and(|absent| absent.iter().any(|method| method == name))
    }

    /// Returns whether the trait invokes a macro among its items. What the
    /// macro declares is not read, which is a sentence of its own, so a
    /// name that is no method here may be one the macro declares, and
    /// nothing more is said of it.
    pub(crate) fn invokes_a_macro(&self) -> bool {
        self.item
            .items
            .iter()
            .any(|item| matches!(item, TraitItem::Macro(_)))
    }

    /// Returns the names of the methods the carrier says it leaves out,
    /// which a misspelt name may have meant as well as a method of this
    /// build.
    pub(crate) fn left_out(&self) -> Vec<String> {
        self.absent
            .iter()
            .flatten()
            .map(ToString::to_string)
            .collect()
    }

    /// Returns whether the carrier names the methods it leaves out, so that
    /// a name that is neither a method nor one of those is a name the trait
    /// has in no build.
    pub(crate) fn names_what_it_leaves_out(&self) -> bool {
        self.absent.is_some()
    }

    /// Returns the path the impl is written for: a restated trait's real
    /// path, with the generic arguments the subject named on the
    /// declaration's path, or the path named.
    pub(crate) fn implemented_path(&self, named: &Path) -> Path {
        match &self.remote {
            Some(remote) => {
                let mut remote = remote.clone();
                if let (Some(last), Some(named)) =
                    (remote.segments.last_mut(), named.segments.last())
                {
                    last.arguments = named.arguments.clone();
                }
                remote
            }
            None => named.clone(),
        }
    }

    /// Returns `function`, a method of the trait, with what the trait says
    /// of its default body.
    pub(crate) fn method<'a>(&'a self, function: &'a TraitItemFn) -> Method<'a> {
        let given = function.default.is_some() || self.provided.contains(&function.sig.ident);
        let default = match (given, &self.remote) {
            (true, _) => DefaultBody::Given,
            (false, None) => DefaultBody::Required,
            // A restatement names the methods it forwards and nothing
            // else, so a method it lists without a body may still have one
            // in the real trait, which the restatement cannot see.
            (false, Some(_)) => DefaultBody::Unseen,
        };
        Method { function, default }
    }
}

/// What a trait says of a method's default body.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DefaultBody {
    /// The trait gives the method a body.
    Given,
    /// The trait gives it none, so the impl has to write it.
    Required,
    /// The declaration restates another crate's trait and gives the method
    /// no body, which says nothing of the real trait.
    Unseen,
}

/// A method of the trait as carried.
#[derive(Clone, Copy)]
pub(crate) struct Method<'a> {
    /// The signature, with the attributes the carrier kept.
    pub(crate) function: &'a TraitItemFn,
    pub(crate) default: DefaultBody,
}

impl<'a> Method<'a> {
    pub(crate) fn ident(&self) -> &'a Ident {
        &self.function.sig.ident
    }

    /// Returns whether the trait is seen to give the method a body, which
    /// a method that cannot be forwarded can be left to.
    pub(crate) fn has_default(&self) -> bool {
        self.default == DefaultBody::Given
    }

    /// Returns whether `#[dispatch(default)]` may leave the method to the
    /// trait: it may unless the trait is seen to give no body. Where the
    /// declaration cannot see, rustc reports a method the real trait does
    /// not provide.
    pub(crate) fn may_be_left_to_default(&self) -> bool {
        self.default != DefaultBody::Required
    }

    /// Returns the `mismatch` expression given on the trait method itself.
    pub(crate) fn mismatch(&self) -> Result<Option<Expr>> {
        method_mismatch(self.function)
    }

    /// Returns the attributes of the method that the generated one carries.
    pub(crate) fn carried_attributes(&self) -> Vec<Attribute> {
        carried_attributes(&self.function.attrs)
    }

    /// Returns whether the trait deprecates the method, which is then
    /// forwarded under `#[allow(deprecated)]`, as a hand writes it; the
    /// deprecation reaches the callers through the trait's item.
    pub(crate) fn is_deprecated(&self) -> bool {
        is_deprecated(&self.function.attrs)
    }
}

/// Returns the attributes of a trait item that the generated item carries:
/// `#[cfg]`, since the item exists under the same condition, and the
/// `#[allow]` the trait's author wrote, since the signature the lint is
/// allowed on is the one the generated item repeats. A level that only
/// silences travels; one that raises the level, `warn`, `deny` or `expect`,
/// is the trait crate's policy and stays there. An `#[allow]` another macro
/// added, as `#[async_trait]` adds to every method, stays too: rustc exempts
/// it from the lints about lint names where it was written, and would not
/// on the way through the carrier.
pub(crate) fn carried_attributes(attributes: &[Attribute]) -> Vec<Attribute> {
    attributes
        .iter()
        .filter(|attribute| {
            let path = attribute.path();
            path.is_ident("cfg") || (path.is_ident("allow") && written_by_hand(attribute))
        })
        .cloned()
        .collect()
}

/// Returns whether `attribute` was written in the source rather than added
/// by a macro: a token's span is then exactly the token's own text.
fn written_by_hand(attribute: &Attribute) -> bool {
    attribute
        .path()
        .get_ident()
        .and_then(|ident| ident.span().source_text())
        .is_some_and(|text| text == "allow")
}

#[cfg(test)]
mod tests {
    use quote::ToTokens;
    use syn::{parse_quote, TraitItem};

    use super::*;

    fn signatures(remote: Option<Path>) -> Signatures {
        Signatures {
            item: parse_quote! {
                trait Shape {
                    fn area(&self) -> u32;
                    fn sides(&self) -> u32 { 4 }
                    fn name(&self) -> &str;
                }
            },
            remote,
            provided: vec![parse_quote!(name)],
            absent: None,
        }
    }

    fn function<'a>(signatures: &'a Signatures, name: &str) -> &'a TraitItemFn {
        signatures
            .item
            .items
            .iter()
            .find_map(|item| match item {
                TraitItem::Fn(function) if function.sig.ident == name => Some(function),
                _ => None,
            })
            .expect("a method of the trait")
    }

    fn default(signatures: &Signatures, name: &str) -> DefaultBody {
        signatures.method(function(signatures, name)).default
    }

    #[test]
    fn a_default_body_is_given_by_the_trait_or_named_by_the_carrier() {
        let own = signatures(None);
        assert!(default(&own, "sides") == DefaultBody::Given, "a body");
        assert!(
            default(&own, "name") == DefaultBody::Given,
            "a name the carrier lists in `provided`"
        );
        assert!(default(&own, "area") == DefaultBody::Required);
        let restated = signatures(Some(parse_quote!(other::Shape)));
        assert!(default(&restated, "sides") == DefaultBody::Given);
        assert!(
            default(&restated, "area") == DefaultBody::Unseen,
            "a restatement cannot see the real trait's bodies"
        );
    }

    #[test]
    fn only_a_seen_body_is_a_default_and_only_a_seen_absence_refuses_one() {
        let own = signatures(None);
        let restated = signatures(Some(parse_quote!(other::Shape)));
        let given = own.method(function(&own, "sides"));
        let required = own.method(function(&own, "area"));
        let unseen = restated.method(function(&restated, "area"));
        assert!(given.has_default() && given.may_be_left_to_default());
        assert!(!required.has_default() && !required.may_be_left_to_default());
        assert!(!unseen.has_default() && unseen.may_be_left_to_default());
        assert_eq!(given.ident(), "sides");
    }

    #[test]
    fn a_carrier_that_names_what_it_leaves_out_tells_a_method_compiled_out() {
        let mut current = signatures(None);
        current.absent = Some(vec![parse_quote!(compact), parse_quote!(vacuum)]);
        assert!(current.names_what_it_leaves_out());
        assert!(current.compiles_out("compact"));
        assert!(current.compiles_out("vacuum"));
        assert_eq!(current.left_out(), vec!["compact", "vacuum"]);
        assert!(
            !current.compiles_out("area"),
            "a method of this build is not left out"
        );
        assert!(
            !current.compiles_out("purge"),
            "a name the trait has in no build is not left out"
        );
    }

    #[test]
    fn an_empty_segment_still_names_what_it_leaves_out() {
        let mut current = signatures(None);
        current.absent = Some(vec![]);
        assert!(current.names_what_it_leaves_out());
        assert!(!current.compiles_out("compact"));
    }

    #[test]
    fn an_older_carrier_says_nothing_of_what_it_leaves_out() {
        let older = signatures(None);
        assert!(!older.names_what_it_leaves_out());
        assert!(!older.compiles_out("compact"));
        assert!(!older.compiles_out("area"));
        assert!(older.left_out().is_empty());
    }

    #[test]
    fn a_restated_trait_is_implemented_at_its_real_path_with_the_named_arguments() {
        let named: Path = parse_quote!(Shape<u8>);
        let spelled = |path: Path| path.to_token_stream().to_string();
        assert_eq!(
            spelled(signatures(None).implemented_path(&named)),
            spelled(parse_quote!(Shape<u8>))
        );
        assert_eq!(
            spelled(signatures(Some(parse_quote!(other::Shape))).implemented_path(&named)),
            spelled(parse_quote!(other::Shape<u8>))
        );
    }
}
