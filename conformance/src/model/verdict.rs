//! The limits table: `docs/limits.md` made executable.
//!
//! A cell's verdict is decided in passes, each a list of rules:
//!
//! 1. **Malformed**: the trait or a payload's impl is not Rust whatever the
//!    subject. Only the axes that make it so may depart from the neutral
//!    cell; any other departure is non-canonical.
//! 2. **Unpredicted**: the model cannot say what the macro answers, or
//!    cannot write the payloads. The cell is unmodelled.
//! 3. **Limits**: each rule names the sentence the docs promise for a shape
//!    and where it is reported.
//! 4. **Rejections**: each rule names a forwarding no hand can write, with
//!    the rustc error the hand gets, where no sentence is documented.
//!
//! A cell with a limit is a limit when a limit of `m` replaces the body a
//! rejection of `m` would have; a cell with a rejection and no limit is
//! rejected; what is left passes.

use super::agreement::ItemKind;
use super::argument::{ArgumentKind, MismatchSite};
use super::declaration::Foreign;
use super::limits::{Anchor, Expected, Limit};
use super::path::{Form as PathForm, Site as PathSite};
use super::qualifier::Generic;
use super::receiver::Lends;
use super::returns::{Associated, FutureKind, Node};
use super::target::{Form, NoClone, Pointer, Storage};
use super::{
    Agreement, Argument, Arms, Callee, Cfg, Conversion, Declaration, Deprecation, Generics, Home,
    Item, Lift, Owner, Path, Qualifier, Receiver, Return, Second, Stack, Target, Third, Verdict,
};
use crate::cell::Cell;

/// Returns the cell's verdict.
pub fn verdict(cell: &Cell) -> Verdict {
    // The callee and the lift are an inherent method's alone.
    let inherent = cell.path_descriptor().site == PathSite::Inherent;
    if !inherent && (cell.callee != Callee::Method || cell.lift != Lift::Bare) {
        return Verdict::NonCanonical;
    }
    // The attributes are on the trait's method, which an inherent method
    // is not; its own `#[cfg]` is the inherent method's too: "An error
    // about a method of an inherent `#[dispatch]` block follows that
    // method's own `#[cfg]`" (limits.md), so a build that compiles it out
    // reports nothing, as a hand's method under that `cfg` is absent. The
    // other attributes are the trait method's.
    if inherent && !matches!(cell.item, Item::Bare | Item::CfgOn | Item::CfgOff) {
        return Verdict::NonCanonical;
    }
    // A payload's method that borrows its receiver differs from `method`
    // only where the inherent method takes `self` by value: under a
    // reference receiver `method` borrows the target already.
    if cell.callee == Callee::Borrowing && cell.recv != Receiver::Owned {
        return Verdict::NonCanonical;
    }
    // Nor has an inherent method a mismatch or a default body: its `Self`
    // argument is the enum, handed over as it is (inherent-methods.md), so
    // `&Self` is spelled once, with no mismatch, and a provided method is a
    // trait's.
    let mismatched = matches!(cell.arg, Argument::SharedOnTrait | Argument::SharedOnEnum);
    if inherent && (mismatched || cell.qual == Qualifier::Provided) {
        return Verdict::NonCanonical;
    }
    // The generics are the trait's and its impl's, which an inherent
    // method's arms do not name.
    if inherent && cell.generic != Generics::Bare {
        return Verdict::NonCanonical;
    }
    // The conversions are options of the enum's own attribute; the model
    // checks them where it names the trait, on a subject of no generics or
    // of a type-parameter payload, whose `From` and `TryFrom` the docs
    // bound (`from_overlap_type_parameter`, `try_from_type_parameter`).
    let converted = cell.conv != Conversion::Unchecked;
    let parameter_conversion = matches!(
        cell.conv,
        Conversion::From | Conversion::FromOff | Conversion::Try | Conversion::VariantFromOff
    );
    let generic = match cell.generic {
        Generics::Bare => false,
        Generics::Payload => !parameter_conversion,
        Generics::Concrete
        | Generics::Own
        | Generics::Defaulted
        | Generics::Paired
        | Generics::Lifetime
        | Generics::Every
        | Generics::Instance => true,
    };
    if converted && (cell.path != super::Path::Attribute || generic) {
        return Verdict::NonCanonical;
    }
    // An option on the second trait's attribute needs that attribute.
    let other_option = cell.conv.descriptor().other_option.is_some();
    if other_option && cell.stack != Stack::Second {
        return Verdict::NonCanonical;
    }
    // A struct subject has its one field and no second variant.
    let is_struct = cell.s0.descriptor().is_struct();
    let later = cell.s1 != Second::Absent || cell.s2 != Third::Absent;
    if is_struct && (later || cell.cfg != Cfg::Absent) {
        return Verdict::NonCanonical;
    }
    // A third variant stands beside a second; without one it is a second
    // variant by another name.
    if cell.s1 == Second::Absent && cell.s2 != Third::Absent {
        return Verdict::NonCanonical;
    }
    // A deprecation is a variant's, and the second exists only beside a
    // second variant.
    let deprecated_absent = cell.deprecated == Deprecation::Second && cell.s1 == Second::Absent;
    if deprecated_absent || (is_struct && cell.deprecated != Deprecation::Absent) {
        return Verdict::NonCanonical;
    }
    // The method returning the trait's own type is the dispatchable trait's;
    // a restatement, or a restated enum's real trait, would list it too.
    let returned = cell.agree.descriptor().returned;
    if returned && (cell.decl != Declaration::Dispatchable || cell.owner != Owner::Local) {
        return Verdict::NonCanonical;
    }
    if !object_canonical(cell) {
        return Verdict::NonCanonical;
    }
    // A method without a receiver is the dispatchable trait's own: a
    // restatement would list it without the body it has, and another
    // crate's enum would need the field's type the restatement names. The
    // second trait would declare one of the same name, which the shapes
    // pair by name alone.
    let function = cell.agree == Agreement::Function;
    let alone = cell.decl == Declaration::Dispatchable
        && cell.owner == Owner::Local
        && cell.stack == Stack::Absent;
    if function && !alone {
        return Verdict::NonCanonical;
    }
    if let Some(verdict) = own_arms(cell) {
        return verdict;
    }
    // A block's own header is how the impl gets generics the enum does not
    // have, or one instantiation of a generic enum (partial-impl-blocks.md,
    // "The impl header"), which the enum's attribute writes neither of.
    let header = matches!(cell.generic, Generics::Every | Generics::Instance);
    if header && cell.path_descriptor().site != PathSite::Block {
        return Verdict::NonCanonical;
    }
    // A generic associated type left undeclared is a partial block's way of
    // leaving it out; nothing else declares it either way.
    if cell.ret == Return::GatUndeclared && cell.path_descriptor().site != PathSite::Block {
        return Verdict::NonCanonical;
    }
    // A method parameter named as the impl names something around the
    // method is renamed in the impl the attribute writes; "A method that a
    // partial impl block writes or marks keeps the names you wrote on it",
    // and an inherent method is no trait's (what-is-generated.md). The
    // names it meets are the subject's parameter and a payload's type,
    // beside a trait-side `mismatch` that names it.
    if cell.qual == Qualifier::GenericNamed {
        let met = matches!(cell.path, Path::Attribute | Path::Block)
            && matches!(cell.generic, Generics::Bare | Generics::Payload)
            && matches!(cell.decl, Declaration::Dispatchable | Declaration::Unsafe)
            && cell.owner == Owner::Local
            && matches!(cell.arg, Argument::Absent | Argument::SharedOnTrait)
            && (cell.arg == Argument::Absent || cell.ret == Return::Tag);
        if !met {
            return Verdict::NonCanonical;
        }
    }
    if let Some(verdict) = listed(cell) {
        return verdict;
    }
    if let Some(verdict) = unclaimed(cell) {
        return verdict;
    }
    if let Some(verdict) = beside_written(cell) {
        return verdict;
    }
    if let Some(verdict) = two_fields(cell) {
        return verdict;
    }
    if let Some(verdict) = no_field_marked(cell) {
        return verdict;
    }
    if let Some(verdict) = field_trait(cell) {
        return verdict;
    }
    if let Some(verdict) = under_cfg_attr(cell) {
        return verdict;
    }
    if let Some(verdict) = clone_misplaced(cell) {
        return verdict;
    }
    if let Some(verdict) = unread(cell) {
        return verdict;
    }
    if let Some(verdict) = declared(cell) {
        return verdict;
    }
    if let Some(verdict) = owned(cell) {
        return verdict;
    }
    if let Some(reason) = malformed(cell) {
        if !canonical_when_malformed(cell) {
            return Verdict::NonCanonical;
        }
        return Verdict::Malformed(reason);
    }
    if let Some(reason) = unpredicted(cell) {
        return Verdict::Unmodelled(reason);
    }
    let mut expected = limits(cell);
    let mut rejections = rejections(cell);
    // `whichever::foreign::Display` has no control method.
    if cell.decl.descriptor().foreign.is_some() {
        rejections.retain(|rejection| rejection.method == Forwarded::Method);
    }
    // A method the trait declares under a `#[cfg]` that does not hold has
    // no generated item in this build ("the generated item exists exactly
    // when the trait's does", what-is-generated.md), so nothing about it
    // is reported or rejected; what concerns the variants through the
    // control method stands.
    if !cell.method_present() {
        expected.retain(|expected| !expected.limit.is_of_method());
        rejections.retain(|rejection| rejection.method == Forwarded::Base);
    }
    // A sentence that replaces the method is its whole body, so no arm of
    // it is written to carry a sentence about a variant.
    if expected
        .iter()
        .any(|expected| expected.limit.replaces_method())
    {
        expected
            .retain(|expected| expected.limit.replaces_method() || !expected.limit.is_of_method());
    }
    // "A parameter the call does not name is the method's own [..]. One
    // that nothing reads is rustc's `unused_variables`, as in the hand's
    // method" (docs/decisions/a-call-hands-on-the-parameters-it-names.md):
    // the user's own unused argument, which no passing cell predicts.
    // Beside a sentence about the method, "the arm that only keeps a
    // `match` exhaustive beside a variant's own error reads every
    // parameter, named by the call or not", or the method is its sentence,
    // so the parameter is read there.
    let of_method = expected
        .iter()
        .any(|expected| expected.limit.is_of_method());
    if inherent && cell.callee.leaves_out() && !reads_left_out(cell) && !of_method {
        return Verdict::Unmodelled(
            "a parameter the call leaves out that nothing reads, the user's own unused argument",
        );
    }
    if !expected.is_empty() {
        // A method that cannot be forwarded is written with its sentence as
        // its body (macros/ARCHITECTURE.md 3.8), so a sentence on `m`
        // stands for any rejection of `m`. A sentence about a variant is
        // that variant's arm, and the other arms are type-checked beside
        // it, so a rejection there shows as it does for a hand; that pair,
        // and a rejection of the control method, are not modelled yet.
        let on_method = expected
            .iter()
            .any(|expected| expected.limit.replaces_method());
        let covered = rejections
            .iter()
            .all(|rejection| on_method && rejection.method == Forwarded::Method);
        if !covered {
            return Verdict::Unmodelled("a limit beside a rejection the limit does not replace");
        }
        return Verdict::Limit(expected);
    }
    if let Some(rejection) = rejections.first() {
        return Verdict::Rejected {
            code: rejection.code,
            reason: rejection.reason,
        };
    }
    Verdict::Pass
}

/// Returns whether the method's own code reads, in this build, a parameter
/// its call leaves out: a body for the variants its mark does not name, or
/// under `*` a body that is no `match`, a statement before its `match`, a
/// wildcard arm or an arm of its own that is compiled; a method in no
/// build reads nothing and needs nothing read.
fn reads_left_out(cell: &Cell) -> bool {
    if !cell.method_present() {
        return true;
    }
    match cell.path_descriptor().form {
        PathForm::First => true,
        PathForm::Arms => {
            let whole = matches!(cell.arms, Arms::Unmatched | Arms::Preceded | Arms::Wildcard);
            let compiled = cell
                .own_arms()
                .iter()
                .any(|arm| arm.cfg != Some("any()") && arm.slot.cfg != Some("any()"));
            whole || cell.s0.descriptor().is_struct() || compiled
        }
        PathForm::Forwarded | PathForm::Default | PathForm::Written => false,
    }
}

/// Which forwarded method a rejection concerns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Forwarded {
    /// The method under test.
    Method,
    /// The control method.
    Base,
}

/// A forwarding no hand can write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rejection {
    code: &'static str,
    reason: &'static str,
    method: Forwarded,
}

/// The shapes the arms of a method under `*` take, or `None` where the
/// cell is judged as any other. The `arms` axis is the body's, which only
/// the paths that give one under `*` have; on a struct, which has no
/// variant for an arm to name, any body is its sentence, so its neutral
/// value stands for every one.
fn own_arms(cell: &Cell) -> Option<Verdict> {
    let arms_path = cell.path_descriptor().form == PathForm::Arms;
    if !arms_path {
        return (cell.arms != Arms::Answered).then_some(Verdict::NonCanonical);
    }
    // `whichever::foreign::Display`'s `fmt` is written by the model as
    // the trait's attribute or a block names it, with no arms of its own,
    // on a struct as on an enum.
    if cell.decl.descriptor().foreign.is_some() {
        return Some(Verdict::NonCanonical);
    }
    if cell.s0.descriptor().is_struct() {
        return (cell.arms != Arms::Answered).then_some(Verdict::NonCanonical);
    }
    // The arms name the second variant: an enum of one has none to name.
    if cell.s1 == Second::Absent {
        return Some(Verdict::Unmodelled(
            "arms of the method's own over an enum of one variant",
        ));
    }
    // Naming the second variant alone differs from naming every variant
    // without a payload only beside a third that holds none.
    if cell.arms == Arms::Second && cell.s2 != Third::Unit {
        return Some(Verdict::NonCanonical);
    }
    // An arm's own `#[cfg]` is crossed with a variant under none, so that
    // the arm alone decides whether the variant is forwarded.
    let conditional = matches!(cell.arms, Arms::CfgOn | Arms::CfgOff);
    if conditional && cell.cfg.of(1).is_some() {
        return Some(Verdict::NonCanonical);
    }
    // In a build that leaves no variant, no arm reads the arguments the
    // arms use, and the method is the user's, whose own code then leaves
    // them unused, beside the sentence or not.
    if cell.cfg == Cfg::EveryOff {
        return Some(Verdict::Unmodelled(
            "arms of the method's own over an enum empty in this build",
        ));
    }
    None
}

/// Returns whether a cell whose subject holds a trait object is canonical.
/// A `deref` variant holding a trait object is "how an enum holds an open
/// set next to its sized payloads" (routes.md), so the second variant holds
/// it, which way round the two stand being no matter; and the trait is
/// dyn-compatible beside it, so what would make it not, a `Self` in a
/// signature, an `impl Trait` return, a generic or `async` method, an
/// associated item, a generic trait or a second trait, is the plain
/// trait's, as are the conversions, which name the box, an inherent method,
/// which calls a payload's own method that a trait object does not have,
/// and another crate's enum or trait.
fn object_canonical(cell: &Cell) -> bool {
    if cell.s0 == Target::DerefObject {
        return false;
    }
    if !cell.holds_object() {
        return true;
    }
    let node = cell.ret.node();
    let opaque = matches!(node.future(), Some((FutureKind::Opaque, _))) || node == Node::Iterator;
    let signature = !node.holds_this()
        && node.associated().is_empty()
        && !opaque
        && cell.arg == Argument::Absent
        && matches!(
            cell.qual,
            Qualifier::Plain | Qualifier::Unsafe | Qualifier::Provided
        );
    let trait_alone = cell.generic == Generics::Bare
        && cell.agree == Agreement::Absent
        && cell.stack == Stack::Absent
        && cell.conv == Conversion::Unchecked;
    let place = cell.path_descriptor().site != PathSite::Inherent
        && cell.decl.descriptor().foreign.is_none()
        && cell.owner == Owner::Local;
    signature && trait_alone && place
}

/// The signature itself, or every payload's impl of it, is ill-typed.
fn malformed(cell: &Cell) -> Option<&'static str> {
    let node = cell.ret.node();
    let lends = cell.recv.descriptor().lends;
    let borrowed_argument = matches!(
        cell.arg.descriptor().kind,
        Some(ArgumentKind::Shared | ArgumentKind::Exclusive)
    );
    if node.borrows_mutably() && lends == Lends::Shared {
        return Some("a `&mut` return under a shared receiver, which no payload can lend");
    }
    if node.borrows_from_the_call() && lends == Lends::Nothing && !borrowed_argument {
        return Some("a reference return under a receiver that holds no lifetime");
    }
    // A boxed future is spelled as `#[async_trait]` writes it, its lifetime
    // named and bound by what the method takes, so it is Rust under every
    // receiver. A payload's body makes its answer before the future, so the
    // future holds no `self: Rc<Self>` it is handed and stays `Send`.
    None
}

/// A malformed cell is canonical when only the receiver and the return
/// type, which make it malformed, depart from the neutral cell.
fn canonical_when_malformed(cell: &Cell) -> bool {
    cell.s0 == Target::Plain
        && cell.s1 == Second::Plain
        && cell.arg == Argument::Absent
        && cell.qual == Qualifier::Plain
        && cell.path == super::Path::Attribute
        && cell.callee == Callee::Method
        && cell.lift == Lift::Bare
        && cell.item == Item::Bare
        && cell.home == Home::Local
        && cell.generic == Generics::Bare
        && cell.conv == Conversion::Unchecked
        && cell.agree == Agreement::Absent
        && cell.stack == Stack::Absent
        && cell.deprecated == Deprecation::Absent
        && cell.s2 == Third::Absent
        && cell.decl == Declaration::Dispatchable
        && cell.owner == Owner::Local
}

/// The subjects and blocks the macro cannot read, or `None` where the
/// cell is judged as any other. "The marked field of a variant takes
/// `deref` and `via = route` only", "A variant's marked field cannot list a
/// trait", and "A macro invocation in a partial impl block is not read
/// [..], so you get an error" (limits.md). Either is one sentence whatever
/// the method, so only the axes that make it so and the variants beside it
/// depart from the neutral cell; a cell with both is non-canonical.
///
/// Open question: the documents do not say whether a sentence about the
/// other variants' shapes, a unit variant say, is reported beside one that
/// stops the subject or the block from being read; the macro's `tests/ui`
/// cases hold the sentence alone, and so does the model.
///
/// An invocation under `#[cfg]` "gives an error only where the `cfg` is on.
/// Where it is off, the invocation is not in the block. The block is read
/// without it and forwards as usual" (limits.md), so the method the macro
/// would have written is forwarded: the cell is then judged as the block
/// without it, `block`, whose hand is the hand's block in that build. So is
/// a method of the block without a body and without a mark, the simplest of
/// the items a block cannot read: "An item of a partial impl block that
/// cannot be read also follows its own `#[cfg]`" (limits.md, #22).
fn unread(cell: &Cell) -> Option<Verdict> {
    let refused = cell.s0.descriptor().refused;
    let path = cell.path.descriptor();
    let invocation = path.reads_unread();
    let left_out = path.holds_unread() && !invocation;
    if left_out {
        let neutral = Cell {
            s0: cell.s0,
            s1: cell.s1,
            s2: cell.s2,
            path: cell.path,
            ..Cell::neutral()
        };
        let canonical = *cell == neutral && !refused;
        return (!canonical).then_some(Verdict::NonCanonical);
    }
    if !refused && !invocation {
        return None;
    }
    let neutral = Cell {
        s0: cell.s0,
        s1: cell.s1,
        s2: cell.s2,
        path: cell.path,
        ..Cell::neutral()
    };
    let path_departs = cell.path != super::Path::Attribute && !invocation;
    if *cell != neutral || (refused && invocation) || path_departs {
        return Some(Verdict::NonCanonical);
    }
    let (limit, anchor) = match (refused, path.bodiless) {
        (true, _) => (Limit::VariantFieldOption, Anchor::Variant(0)),
        (false, false) => (Limit::MacroInBlock, Anchor::BlockInvocation),
        (false, true) => (Limit::BodilessInBlock, Anchor::BlockMethod),
    };
    Some(Verdict::Limit(vec![Expected { limit, anchor }]))
}

/// A partial block's mark for a method the trait does not have, or `None`
/// where every mark the block holds names one. "A mark or a listed name
/// for such a method", one the carrier names as left out of this build,
/// "is right, has nothing to apply to in that build, and is passed over
/// without a word. A name that is neither a method of this build nor one
/// the carrier leaves out is in no build of the trait, and is the
/// sentence" (the-carrier-names-the-methods-a-build-leaves-out.md), on the
/// method's name, with the closest name where one is a typo away, "and the
/// impl is written without the mark, so the sentence stands alone"
/// (a-mark-for-no-method-is-a-sentence.md). The cell is therefore judged
/// as a block silent about `m`, the sentence added where there is one.
///
/// A mark for `m` without the `#[cfg]` the trait method is under is for a
/// method the carrier leaves out where that `cfg` does not hold, and is
/// passed over there; a mark under it is in no such build. Either way
/// `cfg-off` forwards as `block` does. "What a mark under its own `#[cfg]`
/// does is as it was: it is in the block where the `#[cfg]` holds, and so
/// is what there is to say about it", so a name the trait never had,
/// marked under a `cfg` that does not hold, says nothing. "Over a
/// restatement the trait is the list the restatement gives", so a mark on
/// `m` beside a restatement that lists the control method alone is the
/// sentence in the list's words, as `#[dispatch(default)]` or as a mark
/// that forwards.
///
/// A name the trait never had and a typo of `m` are crossed with the
/// subject, its variants and the trait's home alone, over the
/// dispatchable trait, whose methods are `m` and `base`; a mark on a
/// struct names no variant, so `A` is an enum's.
fn unclaimed(cell: &Cell) -> Option<Verdict> {
    let path = cell.path.descriptor();
    let declaration = cell.decl.descriptor();
    let unlisted = declaration.restated
        && !declaration.lists_method
        && path.in_block
        && path.mark.is_some()
        && path.mark != Some(super::path::TWO_FIELDS);
    if path.unclaimed.is_none() && path.follows_cfg && !unlisted {
        return None;
    }
    // A restatement's method has no attributes the model writes, so a mark
    // without its `#[cfg]` is the mark with it.
    if unlisted && !path.follows_cfg {
        return Some(Verdict::NonCanonical);
    }
    let limit = match unlisted {
        true => Limit::MarkForUnlistedMethod,
        false => Limit::MarkForNoMethod,
    };
    // A restatement's mark is crossed with the subject, its variants, the
    // trait's home and whether `m` is provided alone: the body a mark
    // drops is written for the neutral signature.
    if unlisted {
        let neutral = Cell {
            s0: cell.s0,
            s1: cell.s1,
            s2: cell.s2,
            home: cell.home,
            path: cell.path,
            qual: cell.qual,
            decl: cell.decl,
            ..Cell::neutral()
        };
        if *cell != neutral {
            return Some(Verdict::NonCanonical);
        }
    } else {
        let item = match path.unclaimed {
            Some(_) => Item::Bare,
            None => Item::CfgOff,
        };
        let neutral = Cell {
            s0: cell.s0,
            s1: cell.s1,
            s2: cell.s2,
            home: cell.home,
            path: cell.path,
            item,
            ..Cell::neutral()
        };
        let variant_named = path
            .unclaimed
            .is_some_and(|unclaimed| unclaimed.mark == "A");
        if *cell != neutral || (variant_named && cell.s0.descriptor().is_struct()) {
            return Some(Verdict::NonCanonical);
        }
    }
    let silent = Cell {
        path: Path::Block,
        ..*cell
    };
    // `any()` is the model's `cfg` that does not hold. A mark for `m`
    // outside a restatement is for a method this build leaves out, which
    // the carrier names.
    let reported = match path.unclaimed {
        Some(unclaimed) => unclaimed.cfg != Some("any()"),
        None => unlisted,
    };
    if !reported {
        return Some(verdict(&silent));
    }
    let expected = Expected {
        limit,
        anchor: Anchor::BlockSignature,
    };
    Some(match verdict(&silent) {
        Verdict::Pass => Verdict::Limit(vec![expected]),
        Verdict::Limit(mut limits) => {
            limits.push(expected);
            Verdict::Limit(limits)
        }
        // A rejected cell predicts no sentence beside rustc's error.
        Verdict::Rejected { .. } => {
            Verdict::Unmodelled("a mark for no method beside a forwarding no hand can write")
        }
        Verdict::Malformed(_) => Verdict::NonCanonical,
        other @ (Verdict::NonCanonical | Verdict::Unmodelled(_)) => other,
    })
}

/// An attribute that lists the methods forwarded as they are,
/// `forward(..)`, or `None` where no attribute gives the list. "With it the
/// block accounts for every method of the trait": each "is written in the
/// block, marked in it, or named in the list"; "the methods it does not
/// account for are one sentence on `forward`, naming all of them"; "an
/// entry is one sentence on its own name when it is given twice, when the
/// block writes or marks that method too, and when the trait has no such
/// method, with the closest name where one is a typo away", the block
/// writing or marking it "without a `#[cfg]`, which leaves the entry no
/// build"; "a listed
/// method that cannot be forwarded has its sentence on its name in the
/// list"; and "the impl is written either way, forwarding what the block
/// does not hold, so each sentence stands alone"
/// (a-block-may-account-for-every-method.md). The cell is therefore judged
/// as the same block without the list, its sentences added. "A method is
/// accounted for by its name. An item under a `#[cfg]` accounts for it in
/// every build", and "an entry for a method the trait compiles out is
/// passed over"; "in the builds an item under a `#[cfg]` leaves, a method
/// the list names too is forwarded; one it does not name is left to the
/// trait's default, as a hand-written impl has it there, and a required
/// method has no body, which is one sentence in those builds", on the
/// conditional item; "over a restatement the trait is the list the
/// restatement gives". "On the enum's or the struct's own attribute the
/// option is a sentence", on its keyword, and the impl is the attribute's
/// (partial-impl-blocks.md, "Where the option goes").
///
/// The lists are crossed with the subject, its variants, the trait's home,
/// the method's `#[cfg]` and whether it is provided, over the dispatchable
/// trait, whose methods are `base` and `m`; a receiver that cannot be
/// forwarded with the lists that name `m` and forward it; and the
/// restatement that lists the control method alone with the block silent
/// about `m`, which leaves a provided `m` to the real trait's default. An
/// entry behind a carrier written by an older `whichever`, a list given
/// twice, and a list beside another attribute or over many methods are
/// `tests/ui`'s.
fn listed(cell: &Cell) -> Option<Verdict> {
    let path = cell.path.descriptor();
    let list = path.forward?;
    let neutral = Cell {
        s0: cell.s0,
        s1: cell.s1,
        s2: cell.s2,
        home: cell.home,
        path: cell.path,
        item: cell.item,
        qual: cell.qual,
        recv: cell.recv,
        decl: cell.decl,
        ..Cell::neutral()
    };
    let signature = matches!(cell.qual, Qualifier::Plain | Qualifier::Provided)
        && matches!(cell.item, Item::Bare | Item::CfgOn | Item::CfgOff);
    if *cell != neutral || !signature {
        return Some(Verdict::NonCanonical);
    }
    // A receiver that cannot be forwarded is the sentence of a method the
    // list names and the impl forwards, which the attribute's own list
    // never reaches but stands beside; and of a required method the list
    // leaves out, which is forwarded beside the sentence that names it, where
    // a provided one is left to the trait's default with no sentence of its
    // own.
    let crossed = matches!(
        cell.path,
        Path::BlockForward | Path::AttributeForward | Path::BlockForwardMissing
    );
    let refused = cell.recv.descriptor().unwrap.is_none();
    if cell.recv != Receiver::Shared && (!refused || !crossed) {
        return Some(Verdict::NonCanonical);
    }
    match cell.decl {
        Declaration::Dispatchable => {}
        Declaration::RemoteBase
            if matches!(cell.path, Path::BlockForward | Path::BlockForwardMissing)
                && cell.item == Item::Bare
                && cell.qual == Qualifier::Provided
                && cell.recv == Receiver::Shared => {}
        Declaration::RemoteBase
        | Declaration::Remote
        | Declaration::Foreign
        | Declaration::ForeignIterator
        | Declaration::Unsafe => return Some(Verdict::NonCanonical),
    }
    // Where the block marks the control method, `forward()` is the list
    // that leaves `m` out.
    if cell.path == Path::BlockForwardEmpty && !cell.base_reaches_all() {
        return Some(Verdict::NonCanonical);
    }
    // "A provided method the block leaves out stays at the trait's default,
    // since under the list nothing is forwarded that nobody named. A
    // required method it leaves out is forwarded, so that the impl is
    // whole. [..] a missing method adds no error of its own, unless it is
    // required and cannot be forwarded either" (partial-impl-blocks.md, "The
    // rule"): a provided `m` the list leaves out is judged as a block that
    // leaves it there, so a sentence a forward of it would carry is not
    // predicted.
    let left_out = !list.on_subject
        && cell.forward_unaccounted().contains(&"m")
        && cell.qual.descriptor().provided;
    let alone = verdict(&Cell {
        path: match left_out {
            true => Path::BlockDefault,
            false => list.alone,
        },
        ..*cell
    });
    let mut sentences = Vec::new();
    let entries = cell.forward_entries();
    let methods = cell.method_names();
    if list.on_subject {
        sentences.push(Expected {
            limit: Limit::ForwardOnSubject,
            anchor: Anchor::Attribute,
        });
    } else {
        let mut seen: Vec<&str> = Vec::new();
        for (index, entry) in entries.iter().enumerate() {
            // A method the trait compiles out is named by its carrier as
            // left out of this build.
            let compiled_out = *entry == "m" && !cell.method_present();
            let limit = if seen.contains(entry) {
                Some(Limit::ForwardEntryTwice)
            } else if !methods.contains(entry) {
                (!compiled_out).then_some(Limit::ForwardEntryForNoMethod)
            } else if cell.block_holds_always(entry) {
                Some(Limit::ForwardEntryHeld)
            } else {
                None
            };
            seen.push(entry);
            let Some(limit) = limit else {
                continue;
            };
            // The rendering anchors the last entry alone.
            if index + 1 != entries.len() {
                return Some(Verdict::Unmodelled(
                    "a sentence on an entry of `forward(..)` before the last",
                ));
            }
            sentences.push(Expected {
                limit,
                anchor: Anchor::BlockEntry,
            });
        }
        if !cell.forward_unaccounted().is_empty() {
            sentences.push(Expected {
                limit: Limit::ForwardUnaccounted,
                anchor: Anchor::BlockForward,
            });
        }
    }
    // A method the block lists and forwards is asked for by its name in
    // the list, so a sentence that it cannot be forwarded is on the
    // entry, where it is on the trait's method otherwise.
    let entry_asks = !list.on_subject
        && entries.contains(&"m")
        && methods.contains(&"m")
        && !cell.block_holds("m");
    // A method the block writes under a `cfg` that does not hold, and the
    // list does not name, is the trait's default in this build, judged as
    // a block that leaves it there; where the trait gives it no default
    // body, the sentence is on the conditional item's name rather than on
    // the mark a block that leaves it there would hold.
    let left_to_default = list.written_off && !entries.contains(&"m");
    let alone = match alone {
        Verdict::Limit(limits) if left_to_default => Verdict::Limit(
            limits
                .into_iter()
                .map(|expected| match expected.limit {
                    Limit::DefaultWithoutDefault => Expected {
                        // The method's name, in the written item's
                        // signature, which carries no mark, so that the
                        // method's anchor is that line.
                        limit: Limit::ForwardConditionalWithoutDefault,
                        anchor: Anchor::BlockMethod,
                    },
                    _ => expected,
                })
                .collect(),
        ),
        other => other,
    };
    Some(match alone {
        Verdict::Pass if sentences.is_empty() => Verdict::Pass,
        Verdict::Pass => Verdict::Limit(sentences),
        Verdict::Limit(limits) => {
            let mut moved = Vec::new();
            for expected in limits {
                if expected.anchor != Anchor::Method || !entry_asks {
                    moved.push(expected);
                    continue;
                }
                // A sentence on the trait's method about one of the
                // variants is that variant's arm, written beside the
                // others, not the method's error as a whole.
                if !expected.limit.replaces_method() {
                    return Some(Verdict::Unmodelled(
                        "a listed method's sentence about one variant",
                    ));
                }
                moved.push(Expected {
                    anchor: Anchor::BlockEntry,
                    ..expected
                });
            }
            moved.extend(sentences);
            Verdict::Limit(moved)
        }
        Verdict::Rejected { .. } if sentences.is_empty() => alone,
        // A rejected cell predicts no sentence beside rustc's error.
        Verdict::Rejected { .. } => {
            Verdict::Unmodelled("a list of forwarded methods beside a forwarding no hand can write")
        }
        Verdict::Malformed(_) => Verdict::NonCanonical,
        other @ (Verdict::NonCanonical | Verdict::Unmodelled(_)) => other,
    })
}

/// A partial block that writes `m` in full and also marks it, or `None`
/// where the block holds one item named `m`. "A method written in full
/// without a `#[cfg]` is the block's in every build, so a mark of its name,
/// under a `#[cfg]` or not, applies to nothing", and so does
/// "`#[dispatch(default)]` under the very `#[cfg]` a written method of its
/// name is under, spelled the same": each is one sentence on the mark's
/// method name, under the mark's own `#[cfg]`, "with the impl written as
/// before so that the sentence stands alone"
/// (a-mark-beside-the-written-method-is-a-sentence.md). The cell is
/// therefore judged as the block without the item beside, the sentence
/// added where the mark is in this build. A method written under a `cfg`
/// that does not hold, beside a mark without one, is the documented form,
/// and the mark takes this build.
///
/// A mark that forwards beside a method written under the same `#[cfg]`
/// is rustc's E0201, which `tests/ui` holds; the model writes none. The
/// pairs are crossed with the subject, its variants, the trait's home and
/// whether `m` is provided alone.
fn beside_written(cell: &Cell) -> Option<Verdict> {
    let path = cell.path.descriptor();
    let beside = path.beside?;
    let neutral = Cell {
        s0: cell.s0,
        s1: cell.s1,
        s2: cell.s2,
        home: cell.home,
        path: cell.path,
        qual: cell.qual,
        ..Cell::neutral()
    };
    if *cell != neutral || !matches!(cell.qual, Qualifier::Plain | Qualifier::Provided) {
        return Some(Verdict::NonCanonical);
    }
    let alone = verdict(&Cell {
        path: beside.alone,
        ..*cell
    });
    let pair = beside.pair(path.mark);
    // `any()` is the model's `cfg` that does not hold, and `all()` one
    // that does.
    let holds = |predicate: Option<&str>| predicate != Some("any()");
    let limit = if !holds(pair.mark_cfg) {
        None
    } else if pair.written_cfg.is_none() {
        Some(Limit::MarkBesideWritten)
    } else if pair.mark == "default" && pair.written_cfg == pair.mark_cfg {
        Some(Limit::MarkBesideWrittenUnderCfg)
    } else {
        None
    };
    let Some(limit) = limit else {
        return Some(alone);
    };
    let expected = Expected {
        limit,
        anchor: Anchor::BlockSignature,
    };
    Some(match alone {
        Verdict::Pass => Verdict::Limit(vec![expected]),
        Verdict::Limit(mut limits) => {
            limits.push(expected);
            Verdict::Limit(limits)
        }
        // A rejected cell predicts no sentence beside rustc's error.
        Verdict::Rejected { .. } => Verdict::Unmodelled(
            "a mark beside the written method of a forwarding no hand can write",
        ),
        Verdict::Malformed(_) => Verdict::NonCanonical,
        other @ (Verdict::NonCanonical | Verdict::Unmodelled(_)) => other,
    })
}

/// A mark under `cfg_attr`, or `None` where the subject has none. "A mark
/// cannot go under `cfg_attr`. [..] You get an error on the mark, and the
/// item is read as if the mark were plain, so nothing else follows"
/// (limits.md): the impl is written beside it, and the subject is judged as any other, the
/// sentence added in `limits`. Only the axes that make it so and the
/// variants beside it depart from the neutral cell.
fn under_cfg_attr(cell: &Cell) -> Option<Verdict> {
    if !cell.s0.descriptor().under_cfg_attr {
        return None;
    }
    let neutral = Cell {
        s0: cell.s0,
        s1: cell.s1,
        ..Cell::neutral()
    };
    (*cell != neutral).then_some(Verdict::NonCanonical)
}

/// The sentence of a `clone` that cannot apply where it is written, or
/// `None` where the first variant's field has none. "`clone` without
/// `deref` is a sentence: the pointer it speaks of is the one `deref` goes
/// through", and "`clone` on a holder that ends in neither is a sentence on
/// `clone`" (a-shared-pointer-is-cloned-where-its-holder-says-so.md), on
/// the word.
pub fn misplaced_clone(target: Target) -> Option<Limit> {
    match target {
        Target::MarkedClone => Some(Limit::CloneWithoutDeref),
        Target::MarkedBoxClone => Some(Limit::CloneOnOtherPointer),
        _ => None,
    }
}

/// A first variant whose `clone` cannot apply, or `None` where it has none.
/// The field is read as its sentence's way out has it, `clone` beside no
/// route as if `deref` were there, and `clone` on a pointer of no kind as
/// if it were not there (the target's descriptor), and the impl is written
/// beside the sentence, added in `limits`. Only the variants and the
/// receiver depart from the neutral cell, the receivers that take a clone
/// among them.
fn clone_misplaced(cell: &Cell) -> Option<Verdict> {
    misplaced_clone(cell.s0)?;
    let neutral = Cell {
        s0: cell.s0,
        s1: cell.s1,
        recv: cell.recv,
        ..Cell::neutral()
    };
    (*cell != neutral).then_some(Verdict::NonCanonical)
}

/// A method that names two fields of a struct, or `None` where the path
/// names none. "An inherent method of a dispatch struct forwards to one
/// field [..]. Every value holds every field, so a second field in the list
/// would be an arm no value reaches, and you get an error" (limits.md). The
/// fields are selected for a partial block's method as for an inherent one,
/// so the block's is the same sentence. The struct is one whose held field
/// is marked beside a label, which the mark names second.
fn two_fields(cell: &Cell) -> Option<Verdict> {
    if cell.path_descriptor().mark != Some(super::path::TWO_FIELDS) {
        return None;
    }
    let neutral = Cell {
        s0: Target::StructMarked,
        s1: Second::Absent,
        path: cell.path,
        ..Cell::neutral()
    };
    if *cell != neutral {
        return Some(Verdict::NonCanonical);
    }
    Some(Verdict::Limit(vec![Expected {
        limit: Limit::TwoFieldsNamed,
        anchor: Anchor::BlockMethod,
    }]))
}

/// A struct of several fields that marks none, or `None` where the subject
/// is another. "A dispatch struct with several fields marks the one to
/// forward to. [..] Otherwise the attribute cannot tell which field is
/// meant, and you get an error. The impl is still written, around no
/// field, so you get the one error and no follow-on errors" (limits.md):
/// the sentence is on the struct's name, whether the trait is named on the
/// struct's attribute or a partial block implements it, and the probe
/// through the trait resolves, where a withheld impl would be its error
/// (#46). The sentence stands alone, so only the path departs from the
/// neutral cell, and of the paths the two that name the trait without
/// naming a field: the attribute and a block silent about the method.
fn no_field_marked(cell: &Cell) -> Option<Verdict> {
    if !cell.s0.marks_no_field() {
        return None;
    }
    let neutral = Cell {
        s0: cell.s0,
        s1: Second::Absent,
        path: cell.path,
        ..Cell::neutral()
    };
    let named = matches!(cell.path, Path::Attribute | Path::Block);
    if *cell != neutral || !named {
        return Some(Verdict::NonCanonical);
    }
    Some(Verdict::Limit(vec![Expected {
        limit: Limit::NoFieldMarked,
        anchor: Anchor::Enum,
    }]))
}

/// The shapes of a struct whose field names the trait under test beside a
/// bare label, or `None` where the field names none. "A field names the
/// traits it is the target of, whichever home implements them. A trait
/// the struct's attributes do not name is a partial block's", and the
/// field names it "as its home spells it"; "a trait whose home finds no
/// field of its spelling, beside a field that names it with more or fewer
/// path segments [..] is one sentence", at the home; and "a method of a
/// partial block that names another field than the trait's is told where
/// the trait goes" (a-fields-trait-may-be-a-partial-blocks.md). A field
/// that names the trait with a typo, beside the bare label, is asked about
/// on its mark at either home (a-typo-in-a-fields-trait-is-a-sentence.md).
///
/// The label is a `u64`, which implements nothing, so a trait sent to it
/// is rustc's error, and every other trait would go to it: the second
/// trait, the inherent paths, whose `*` is the bare field, and generics,
/// whose arguments a field would have to repeat, stay the plain struct's.
/// Where the home spells the trait otherwise, the sentence stands alone at
/// either home: the home hands the struct on with the field naming the
/// trait as the home spells it, so the impl is written for the field that
/// was meant, and the probe through the trait resolves; were it written
/// for the bare `u64`, that would be rustc's E0277, and were it withheld,
/// the probe's error.
fn field_trait(cell: &Cell) -> Option<Verdict> {
    let target = cell.s0.descriptor();
    target.trait_on_field()?;
    let path = cell.path_descriptor();
    let alone = path.site != PathSite::Inherent
        && !path.holds_unread()
        && cell.stack == Stack::Absent
        && cell.generic == Generics::Bare
        && cell.owner == Owner::Local
        && matches!(cell.decl, Declaration::Dispatchable | Declaration::Unsafe)
        && cell.conv == Conversion::Unchecked;
    if !alone {
        return Some(Verdict::NonCanonical);
    }
    let named = cell.s0.spells_trait_otherwise()
        || cell.s0.misspells_trait()
        || path.form == PathForm::First;
    if !named {
        return None;
    }
    // A sentence stands alone: the method's own axes stay neutral.
    let neutral = Cell {
        s0: cell.s0,
        s1: cell.s1,
        path: cell.path,
        home: cell.home,
        decl: cell.decl,
        ..Cell::neutral()
    };
    if *cell != neutral {
        return Some(Verdict::NonCanonical);
    }
    // A typo is told on the field's mark, whichever home finds it.
    if cell.s0.misspells_trait() {
        let limit = match (path.site, cell.path) {
            (PathSite::Attribute, _) => Limit::FieldTraitTypo,
            (PathSite::Block, Path::Block) => Limit::BlockTraitTypo,
            _ => return Some(Verdict::NonCanonical),
        };
        return Some(Verdict::Limit(vec![Expected {
            limit,
            anchor: Anchor::Variant(0),
        }]));
    }
    let expected = match (cell.s0.spells_trait_otherwise(), path.site) {
        (true, PathSite::Attribute) => Expected {
            limit: Limit::FieldTraitSpelt,
            anchor: Anchor::Variant(0),
        },
        (true, PathSite::Block) if cell.path == Path::Block => Expected {
            limit: Limit::BlockTraitSpelt,
            anchor: Anchor::BlockHeader,
        },
        (true, _) => return Some(Verdict::NonCanonical),
        (false, _) => Expected {
            limit: Limit::FieldElsewhere,
            anchor: Anchor::BlockMethod,
        },
    };
    Some(Verdict::Limit(vec![expected]))
}

/// The shapes a restated enum takes (restatements.md, "Enums from other
/// crates"), or `None` where the cell is judged as any other. The real
/// enum is another crate's, generic over what its variants hold, as the
/// golden `restated_enum` and the behaviour test `restated_enum` write it.
fn owned(cell: &Cell) -> Option<Verdict> {
    if cell.owner == Owner::Local {
        return None;
    }
    // "A struct another crate defines is restated the same way [..]. The
    // fields are forwarded as a dispatch struct's are: the one field, the
    // field marked `#[dispatch]`, or a field that lists the trait"
    // (restatements.md); the field that lists the trait is the plain
    // struct's alone (`field_trait`).
    let first = matches!(
        cell.s0,
        Target::Plain
            | Target::DerefBox
            | Target::Struct
            | Target::StructNamed
            | Target::StructMarked
            | Target::StructMarkedLast
    );
    let second = matches!(
        cell.s1,
        Second::Plain | Second::Absent | Second::DerefBox | Second::Unit
    );
    let third = matches!(
        cell.s2,
        Third::Absent | Third::Plain | Third::DerefBox | Third::Unit
    );
    if !(first && second && third) {
        return Some(Verdict::Unmodelled(
            "a restated enum over a variant other than a payload, a boxed payload or a unit",
        ));
    }
    if cell.home == Home::Crate || cell.decl.descriptor().foreign.is_some() {
        return Some(Verdict::Unmodelled(
            "a restated enum beside a trait of another crate, an impl the orphan rules refuse",
        ));
    }
    if cell.path.descriptor().site == PathSite::Inherent {
        return Some(Verdict::Unmodelled(
            "an inherent block over a restated enum, which is its sentence",
        ));
    }
    let plain = cell.generic == Generics::Bare
        && cell.cfg == Cfg::Absent
        && cell.deprecated == Deprecation::Absent;
    if !plain {
        return Some(Verdict::Unmodelled(
            "a restated enum with generics, `#[cfg]` or `#[deprecated]` the real enum would share",
        ));
    }
    // The enum's own conversion options are the sentence; the checked
    // default and a variant's options would ask the law for conversions
    // the restatement does not get.
    let conversion = cell.conv.descriptor();
    if conversion.checked && conversion.option.is_none() {
        return Some(Verdict::Unmodelled(
            "the conversions a restated enum does not get, which no impl beside it can prove",
        ));
    }
    // The payloads are type parameters, so a pinned receiver needs each to
    // be `Unpin`, and an associated type taken from the first needs every
    // other bound to agree, bounds the model spells for no generic subject
    // (as `unpredicted_generics` says of a type-parameter payload).
    if matches!(cell.recv, Receiver::PinShared | Receiver::PinExclusive) {
        return Some(Verdict::Unmodelled(
            "a restated enum under a pinned receiver, which needs its parameters `Unpin`",
        ));
    }
    let typed = cell
        .agree
        .descriptor()
        .items
        .iter()
        .any(|item| item.kind == ItemKind::Type);
    if typed || !cell.ret.node().associated().is_empty() {
        return Some(Verdict::Unmodelled(
            "an associated type over a restated enum, which its parameters would have to agree on",
        ));
    }
    None
}

/// The shapes a trait restated beside the subject or shipped in
/// `whichever::foreign` takes (restatements.md), or `None` where the cell
/// is judged as any other.
fn declared(cell: &Cell) -> Option<Verdict> {
    let declaration = cell.decl.descriptor();
    let path = cell.path.descriptor();
    if let Some(foreign) = declaration.foreign {
        // `whichever::foreign::Display` has one method, `fmt(&self, f)`,
        // which the payloads implement for `core::fmt::Display`; the axes
        // of the method under test, of the trait's own items and of where
        // it lives are `Probe`'s, and a mark of `default` meets a method
        // with no default body in a trait of another crate.
        //
        // `whichever::foreign::Iterator` is there for one promise: each
        // restated provided method is forwarded, so a payload's override
        // is what runs through the enum (foreign-traits-are-restated.md).
        // Its `next` and `any` take `&mut self`, which the `recv` axis
        // does not say, so it is crossed only with the targets a `&mut`
        // reaches through and with the enum's attribute and a block silent
        // about both, beside a second variant that holds a payload, none
        // or no payload. The first variant supplies `Item`, so it holds
        // its target by a type.
        if foreign == Foreign::Iterator {
            let first = matches!(
                cell.s0,
                Target::Plain
                    | Target::DerefBox
                    | Target::MarkedTuple
                    | Target::Struct
                    | Target::StructNamed
            );
            let second = matches!(
                cell.s1,
                Second::Plain | Second::Absent | Second::DerefBox | Second::ViaField | Second::Unit
            );
            let plain = matches!(cell.path, Path::Attribute | Path::Block)
                && cell.cfg == Cfg::Absent
                && cell.conv == Conversion::Unchecked
                && cell.deprecated == Deprecation::Absent
                && cell.s2 == Third::Absent;
            if !(first && second && plain) {
                return Some(Verdict::NonCanonical);
            }
        }
        let neutral = cell.recv == Receiver::Shared
            && cell.ret == Return::Tag
            && cell.arg == Argument::Absent
            && cell.qual == Qualifier::Plain
            && cell.item == Item::Bare
            && cell.home == Home::Local
            && cell.generic == Generics::Bare
            && cell.agree == Agreement::Absent
            && cell.stack == Stack::Absent;
        let block = matches!(path.form, PathForm::Default) || path.site == PathSite::Inherent;
        if !neutral || block {
            return Some(Verdict::NonCanonical);
        }
        return None;
    }
    if !declaration.restated {
        return None;
    }
    // An inherent method is no trait's, so the restatement would list the
    // control method alone, which every other cell forwards already.
    if path.site == PathSite::Inherent {
        return Some(Verdict::NonCanonical);
    }
    // The bound is the signature's, which the restatement repeats.
    if !matches!(cell.item, Item::Bare | Item::Sized) {
        return Some(Verdict::Unmodelled(
            "attributes on a restated method, whose home is the restatement's",
        ));
    }
    // Open question: whether a restatement repeats the supertrait the real
    // trait requires is not documented.
    if cell.stack == Stack::Required {
        return Some(Verdict::Unmodelled(
            "a restated trait that requires a supertrait",
        ));
    }
    if declaration.lists_method {
        return None;
    }
    // A restatement that leaves the method out forwards it not at all, so
    // the impl takes the real trait's default; a required method has none,
    // and a mark or a mismatch would name a method the restatement does
    // not have. A mark that forwards or leaves `m` to its default is the
    // sentence of `unclaimed`; a mismatch, a method the block writes and a
    // mark naming fields are left here.
    if path.in_block || cell.arg != Argument::Absent {
        return Some(Verdict::Unmodelled(
            "a mark or a mismatch for a method the restatement leaves out",
        ));
    }
    None
}

/// The model cannot say what the macro answers, or cannot write the
/// payloads.
fn unpredicted(cell: &Cell) -> Option<&'static str> {
    let node = cell.ret.node();
    let receiver = cell.recv.descriptor();
    let argument = cell.arg.descriptor();
    let qualifier = cell.qual.descriptor();

    if node.borrows_from_the_call() && receiver.lends == Lends::Nothing {
        return Some("a reference return that borrows from the `Self` argument");
    }
    // A return for the subject's own lifetime names `'a`, which only a
    // subject over `&'a P0` declares, and only an inherent method can
    // spell; the model writes it for a place read through such variants,
    // and for a payload's method that borrows its receiver, called on the
    // first variant's `&'a P0` beside any second variant, which answers
    // for `'a` where the arm's binding is a reference (`rejections`).
    if cell.ret == Return::Lent {
        let inherent = cell.path_descriptor().site == PathSite::Inherent;
        let place = matches!(
            cell.callee,
            Callee::Value | Callee::Field | Callee::Borrowing
        );
        let lent = match cell.callee {
            Callee::Borrowing => cell.s0 == Target::DerefShared,
            Callee::Method
            | Callee::Renamed
            | Callee::Listed
            | Callee::Reordered
            | Callee::Value
            | Callee::Field => cell
                .live_slots()
                .iter()
                .all(|(_, target, _)| *target == Target::DerefShared),
        };
        let plain = cell.lift == Lift::Bare
            && cell.arg == Argument::Absent
            && cell.cfg == Cfg::Absent
            && cell.qual == Qualifier::Plain;
        if !(inherent && place && lent && plain) {
            return Some(
                "a return for the subject's lifetime outside an inherent place over `&'a P0`",
            );
        }
    }
    let path = cell.path_descriptor();
    // A body the block writes answers a constant of the type the enum
    // declares, which a struct that takes the type from its field does not.
    if cell.takes_gat_from_field() && path.form == PathForm::Written {
        return Some("a written body answering the field's own generic associated type");
    }
    if let Some(reason) = unpredicted_generics(cell) {
        return Some(reason);
    }
    if let Some(reason) = unpredicted_conversions(cell) {
        return Some(reason);
    }
    if let Some(reason) = unpredicted_stack(cell) {
        return Some(reason);
    }
    // Where the first arm of the method returning the trait's own type is
    // not of the type the enum takes, the supplier's, rustc reports the
    // arm as `mismatched types` rather than the arms as incompatible, an
    // E0308 the catalogue cannot tell from any other.
    let kinds = returned_kinds(cell);
    let supplied = cell.supplier().and_then(|supplier| {
        cell.agree
            .descriptor()
            .items
            .iter()
            .find(|item| item.kind == ItemKind::Type)
            .map(|item| item.values[supplier.holds])
    });
    if let (Some(first), Some(supplied)) = (kinds.first(), supplied) {
        if *first != supplied {
            return Some(
                "a returned associated type whose first arm is not the supplier's, a bare E0308",
            );
        }
    }
    // An enum whose every variant is under `#[cfg]` may leave no variant in
    // a build, and "a method whose receiver is a reference matches `match
    // *self` with `ref` bindings, so the empty build still compiles, as a
    // hand-written one does" (what-is-generated.md). In that build there is
    // no value to build, so the law has nothing to run, and the cell passes
    // when it compiles without a diagnostic. The hand's impl over the empty
    // enum carries the `#[allow(unused_variables)]` a hand needs for the
    // arguments no arm reads; the subject's impl is
    // `#[automatically_derived]` and is not asked the same, and a partial
    // block's or an inherent block's method allows them itself, as a hand's
    // does (CHANGELOG, Unreleased).
    //
    // A method with a `Self` argument keeps its tuple scrutinee, "which has
    // the fallback arm in every build" (docs/decisions/an-enum-that-may-be-
    // empty-is-matched-by-place.md), and a mark may name a variant under
    // `#[cfg]`: "In a build where the variant is compiled out, the method
    // uses its body" (inherent-methods.md; partial-impl-blocks.md: a
    // block's method lists its variants as an inherent method does).
    let inherent = path.site == PathSite::Inherent;
    if cell.s0.descriptor().is_struct() {
        // "Two values of the struct always hold the same field, and the
        // argument is unwrapped to it" (structs.md): no mismatch to give.
        if argument.kind.is_some() && argument.mismatch == MismatchSite::Enum && !inherent {
            return Some("a mismatch option on a struct, which has no second variant");
        }
        // An inherent block on a dispatch struct "forwards the same way":
        // "`*` is the field marked with a bare `#[dispatch]`, or the only
        // field", and "A field's name is that field, marked or not"
        // (inherent-methods.md); the model names no field.
        if path.form == PathForm::First {
            return Some("a struct's inherent or block method naming its field, not modelled yet");
        }
    }
    if inherent {
        // An inherent method forwards by method-call syntax to the
        // payloads' own `m` (inherent-methods.md), under the receivers the
        // trait's forwarding takes. Under `self: Rc<Self>` and `self:
        // Arc<Self>` it is not modelled, nor is the sentence of a receiver
        // that is not forwarded in its words; `tests/ui` holds them.
        let forwarded = match cell.recv {
            Receiver::Shared
            | Receiver::Exclusive
            | Receiver::Owned
            | Receiver::Boxed
            | Receiver::PinShared
            | Receiver::PinExclusive => true,
            Receiver::Rc | Receiver::Arc | Receiver::PinBoxed => false,
        };
        if !forwarded {
            return Some(
                "an inherent method under `self: Rc<Self>`, `self: Arc<Self>` or `self: Pin<Box<Self>>`",
            );
        }
        if let Some(reason) = unpredicted_callee(cell) {
            return Some(reason);
        }
        // The payload takes the enum it is handed as a type parameter of
        // its own, which a turbofish naming the method's would have to
        // spell too.
        let enum_argument = argument.kind.is_some() && !cell.s0.descriptor().is_struct();
        if enum_argument && cell.qual == Qualifier::Turbofish {
            return Some("an inherent turbofish beside a `Self` argument the payload takes as a type parameter");
        }
        // An inherent opaque future names the receiver's lifetime alone,
        // `+ '_` (golden `async_returns`), so the `async move` block that
        // awaits the arms cannot capture a borrowed argument or a type
        // parameter, which a hand would have to name with `use<..>`.
        let opaque = matches!(node.future(), Some((FutureKind::Opaque, _)));
        let borrowed = matches!(
            argument.kind,
            Some(ArgumentKind::Shared | ArgumentKind::Exclusive)
        );
        let generic = qualifier.generic == Some(Generic::Fixed);
        if opaque && (borrowed || generic) {
            return Some(
                "an inherent opaque future that captures an argument its `+ '_` does not name",
            );
        }
        let supported = match cell.ret {
            Return::Tag
            | Return::Unit
            | Return::Shared
            | Return::Exclusive
            | Return::This
            | Return::OptionThis
            | Return::ResultThis
            | Return::FallibleThis
            | Return::Future
            | Return::Lent => true,
            Return::TupleThis
            | Return::Assoc
            | Return::Out
            | Return::OptionOut
            | Return::ResultError
            | Return::ResultThisError
            | Return::FutureThis
            | Return::BoxedFuture
            | Return::BoxedFutureOut
            | Return::VecThis
            | Return::OptionTupleThis
            | Return::Gat
            | Return::GatUndeclared => false,
            // "An inherent block on a dispatch struct forwards the same way
            // [..]. A return-position `impl Trait` is forwarded as it is"
            // (inherent-methods.md), which an enum's arms cannot.
            Return::Iterator => cell.s0.descriptor().is_struct(),
        };
        if !supported && cell.s0.descriptor().is_struct() {
            return Some("an inherent method with a return type the inherent docs do not describe for a struct");
        }
        if !supported {
            return Some("an inherent method with a return type the inherent docs do not describe for an enum");
        }
        // "A method returning `Self`, `Option<Self>` or `Result<Self, E>`
        // wraps the payload's result back into the variant, as a trait's
        // forwarding impl does" (inherent-methods.md), so a variant reached
        // through a route or a marked field gets the trait's sentences,
        // below, ending in the inherent method's way out.
        let method_route = cell
            .method_slots()
            .iter()
            .any(|(_, _, target)| target.ends_in_method());
        if method_route && cell.recv != Receiver::Shared {
            return Some("an inherent method through a route ending in a method call under a receiver other than `&self`");
        }
        let loan_route = cell
            .method_slots()
            .iter()
            .any(|(_, _, target)| target.reads_through_a_loan());
        if loan_route && cell.recv != Receiver::Shared {
            return Some("an inherent method through a field of what a method lends under a receiver other than `&self`");
        }
        let lifetime = cell
            .live_slots()
            .iter()
            .any(|(_, _, target)| target.borrows());
        if cell.ret == Return::Future && lifetime {
            return Some("an inherent opaque future on an enum with a lifetime, whose capture needs `use<..>`");
        }
        if cell
            .method_slots()
            .iter()
            .any(|(_, _, target)| target.ends_in_temporary())
        {
            return Some("an inherent method through a route whose method yields its target");
        }
    }
    // A body a block writes, for the variants a mark leaves out or for
    // every variant, is a constant of the return type, which under a
    // function lift is the lift's own.
    if matches!(
        path.form,
        PathForm::First | PathForm::Written | PathForm::Arms
    ) {
        let node = arm_node(cell);
        if node.holds_future() {
            return Some("a block body for a future return");
        }
        // A restated enum's variant around a fresh payload is of another
        // instantiation than `Self`.
        let nameable = cell.s0.descriptor().storage == Storage::Payload
            && cell.cfg.of(0) != Some("any()")
            && cell.owner == Owner::Local;
        if !node.has_constant(nameable) {
            return Some("a block body for a return type that needs a payload to make");
        }
    }
    if argument.kind.is_some() && argument.mismatch != MismatchSite::Missing && !inherent {
        // For a method that returns a future, "Where the arms are awaited,
        // the expression is the future's output. This is the case for an
        // `async fn`, an `impl Future`, and a boxed future whose output is
        // converted", and "Where a boxed future is forwarded as it is, the
        // expression is a value of the declared future type" (options.md).
        let output = match node.future() {
            Some((_, output)) => *output,
            None => node,
        };
        // A `Self` in the mismatch is the first variant built around a
        // fresh payload, which only the enum's attribute can name: an
        // expression on the trait method or on the enum can use "The
        // method's parameters, a `Self` argument included" (options.md),
        // and the trait names no variant, nor can it make a `Self` of a
        // reference to one. A place no payload holds is leaked.
        let nameable = argument.mismatch == MismatchSite::Enum
            && cell.cfg.of(0) != Some("any()")
            && cell.generic != Generics::Payload
            && cell.owner == Owner::Local;
        let on_trait = argument.mismatch == MismatchSite::Trait;
        if on_trait && output.holds_this() && !output.has_constant(nameable) {
            return Some(
                "a mismatch on the trait answering `Self`, which the trait names no variant of",
            );
        }
        if !output.has_constant(nameable) {
            return Some("a mismatch expression for a return type that needs a payload to make");
        }
    }
    if qualifier.asyncness && node.holds_future() {
        return Some("an `async fn` that returns a future");
    }
    let yielded = cell
        .live_slots()
        .iter()
        .all(|(_, _, target)| target.ends_in_temporary());
    if qualifier.provided && yielded {
        return Some("a default body that calls a control method taking `self`");
    }
    // A default body may answer `self` where the method takes it by value
    // or in a box; left to the default by a block, such an answer is the
    // enum itself, which the law has no twin of, since `Defaulted` answers
    // a `Defaulted`.
    let owns = matches!(cell.recv, Receiver::Owned | Receiver::Boxed);
    if qualifier.provided && !node.has_default(owns) {
        return Some("a default body that would need a payload to make its answer");
    }
    if qualifier.provided && path.form == PathForm::Default && node.holds_this() {
        return Some("a default answering `Self` left to the default, whose twin is no enum");
    }
    None
}

/// The second trait and the deprecated variant the model writes.
fn unpredicted_stack(cell: &Cell) -> Option<&'static str> {
    let stack = cell.stack.descriptor();
    // "The conversions belong to the enum, not to a trait. They are written
    // once, however many attributes the enum has" (options.md); the values
    // that spell an option on the second attribute check that, and an
    // option on the first alone beside a second attribute is left to the
    // cells without one.
    let other_option = cell.conv.descriptor().other_option.is_some();
    if stack.present && cell.conv != Conversion::Unchecked && !other_option {
        return Some("conversion options beside a second attribute");
    }
    // The type-parameter payload's `from = false` would have to be spelled
    // on the second attribute too.
    if stack.present && cell.generic == Generics::Payload {
        return Some("a type-parameter payload beside a second attribute");
    }
    // The second trait declares the associated items `Probe` does, so a
    // `Self::Kind` in a signature of a trait that requires it finds the
    // name twice, rustc's E0221 in the trait itself.
    if stack.required && cell.agree.descriptor().returned {
        return Some("a returned associated type a required supertrait declares too");
    }
    // A supertrait would name the trait's const parameter, which the second
    // trait does not take.
    if stack.supertrait && cell.generic == Generics::Own {
        return Some("a supertrait generic over the enum's const parameter");
    }
    // The same for a parameter only a block's header declares, and the
    // instantiation's `from = false` would have to be spelled on the
    // second attribute.
    if stack.supertrait && cell.generic == Generics::Every {
        return Some("a supertrait over a trait whose parameter only a block's header declares");
    }
    if stack.present && cell.generic == Generics::Instance {
        return Some("a block for one instantiation beside a second attribute");
    }
    // "The deprecation still reaches the code that names the variant"
    // (what-is-generated.md): a mismatch or a body the user writes names
    // the first variant, and would be warned of as the user's own code; so
    // does the constant an arm of the method's own answers for `Self`.
    let path = cell.path_descriptor();
    let names_first = cell.arg.descriptor().kind.is_some()
        || matches!(
            path.form,
            PathForm::First | PathForm::Written | PathForm::Arms
        );
    // An arm of the method's own names the second variant.
    let names_second = path.form == PathForm::Arms;
    if cell.deprecated == Deprecation::Second && names_second {
        return Some("an arm of the user's naming the deprecated variant");
    }
    if cell.deprecated == Deprecation::First && names_first {
        return Some("a mismatch or a body of the user's naming the deprecated variant");
    }
    None
}

/// The conversions the model checks: over payloads it builds by value,
/// in a build that holds every variant.
fn unpredicted_conversions(cell: &Cell) -> Option<&'static str> {
    let conversion = cell.conv.descriptor();
    if !conversion.checked {
        return None;
    }
    let live = cell.live_slots();
    if live.iter().any(|(_, _, target)| target.borrows()) {
        return Some(
            "conversions of a subject that borrows, whose payloads the law cannot hand over",
        );
    }
    if cell.cfg != Cfg::Absent {
        return Some("conversions beside variants under `#[cfg]`");
    }
    let is_struct = cell.s0.descriptor().is_struct();
    if is_struct && conversion.variant_option.is_some() {
        return Some("a variant's conversion option on a struct, which has no variant");
    }
    // `TryFrom` is written for the type a variant of one field stores, as
    // `From` is: the golden `inherent` writes `TryFrom<AnyShape> for
    // Box<Square>` for a `deref` variant over `Box<Square>`, and a variant
    // with other fields gets none (routes.md); see `Cell::try_slots`.
    //
    // A type-parameter payload's conversions are the parameter's own,
    // which the docs bound for the bare parameter alone.
    if cell.generic == Generics::Payload && cell.s0 != Target::Plain {
        return Some("conversions of a type-parameter payload behind a pointer");
    }
    // Open question: `into` converts "each payload"; for a variant that
    // stores a pointer, a wrapper or a pair, whether that is the stored
    // type or the target is not said.
    if conversion.variant_option.is_some() && cell.s0 != Target::Plain {
        return Some("a variant's conversion option beside a variant option of its own");
    }
    if conversion.into && !is_struct {
        let reached = live.iter().all(|(_, target, descriptor)| {
            *target == Target::Plain || (descriptor.has_other_fields() && !descriptor.is_routed())
        });
        let pair = cell
            .slots()
            .iter()
            .any(|slot| slot.variant == super::SlotVariant::Pair);
        if !reached || pair {
            return Some(
                "`into` over a variant that stores more than its payload, or several fields",
            );
        }
    }
    None
}

/// The generics the model writes: one parameter, of the trait or of the
/// subject, on a subject that borrows nothing.
fn unpredicted_generics(cell: &Cell) -> Option<&'static str> {
    if cell.generic == Generics::Bare {
        return None;
    }
    let borrows = cell
        .live_slots()
        .iter()
        .any(|(_, _, target)| target.borrows());
    if borrows {
        return Some("a generic beside the lifetime the subject takes");
    }
    // An associated type taken from a type parameter is the parameter's
    // own, which a hand bounds or overrides; the model spells neither.
    let typed = cell
        .agree
        .descriptor()
        .items
        .iter()
        .any(|item| item.kind == ItemKind::Type);
    if !cell.ret.node().associated().is_empty() || typed {
        return Some(
            "an associated type beside generics, which the model spells for the plain trait",
        );
    }
    // A variant compiled out may leave the subject's parameter unused; a
    // trait's parameter is the trait's, which the subject only names.
    let parameter = cell.generic.descriptor().parameter.is_some();
    if parameter && cell.cfg != Cfg::Absent {
        return Some("a subject's generic parameter beside variants under `#[cfg]`");
    }
    // A generic struct is documented, "`struct Wrapper<T>(T)` gets `impl<T:
    // Shape> Shape for Wrapper<T>`" (options.md); the law builds and takes
    // apart a tuple struct by its path with the argument spelled,
    // `E::<P0>(..)`, which an alias cannot.
    if !matches!(cell.generic, Generics::Payload | Generics::Instance) {
        return None;
    }
    // "A payload that is a type parameter of the enum gives the impl a
    // bound on that parameter", `Raw: Trait`, and "So does `Box<Raw>` under
    // `deref`" (options.md); a partial block's header is the user's, and
    // spells the bound itself. A wrapper or a pair the model writes holds
    // the payload's own type, which would leave the parameter unused.
    if !matches!(cell.s0, Target::Plain | Target::DerefBox | Target::Struct) {
        return Some("a type-parameter payload reached through a route or a marked field");
    }
    // An impl for one instantiation names the payload's type, which needs
    // no bound and is `Unpin`.
    if cell.generic == Generics::Instance {
        return None;
    }
    if cell.path != super::Path::Attribute {
        return Some(
            "a type-parameter payload through a partial block, whose header is the user's",
        );
    }
    // A pinned receiver needs every payload to be `Unpin`
    // (what-is-generated.md), a bound on the parameter the model does not
    // write.
    if matches!(cell.recv, Receiver::PinShared | Receiver::PinExclusive) {
        return Some("a type-parameter payload under a pinned receiver, which needs `T: Unpin`");
    }
    None
}

/// The callees and lifts the model writes, as inherent-methods.md
/// describes them; the rest is unmodelled.
fn unpredicted_callee(cell: &Cell) -> Option<&'static str> {
    let plain_place = cell
        .method_slots()
        .iter()
        .all(|(_, _, target)| !target.is_routed());
    let lift = cell.lift;
    // An inherent method that names the first variant has a body for the
    // rest, a constant of the declared type; only rendering builds that
    // type, so its constant is read here from the target's.
    let first = matches!(
        cell.path_descriptor().form,
        PathForm::First | PathForm::Arms
    );
    let constant = match lift {
        Lift::Bare | Lift::Into => cell.target_node().has_constant(false),
        Lift::Some | Lift::Ok | Lift::ByRef | Lift::ByValue => true,
    };
    if first && !constant {
        return Some("an inherent body for a return type that needs a payload to make");
    }
    match cell.callee {
        Callee::Method
        | Callee::Renamed
        | Callee::Borrowing
        | Callee::Listed
        | Callee::Reordered => {
            if let Lifted::Unpredicted(reason) = lifted(cell) {
                return Some(reason);
            }
        }
        Callee::Value | Callee::Field => {
            if !matches!(
                cell.ret,
                Return::Tag | Return::Shared | Return::Exclusive | Return::Lent
            ) {
                return Some("a place read as a return type other than a value or a reference");
            }
            if cell.qual != Qualifier::Plain {
                return Some("a place under an `async`, `unsafe` or generic method");
            }
            // A place reads the target alone, so a `Self` argument would be
            // the user's own unused argument.
            if cell.arg != Argument::Absent {
                return Some("a place beside a `Self` argument, which nothing reads");
            }
            // "Any other `with` is handed the target as it stands"
            // (inherent-methods.md), which for `Into::into` is the binding
            // or the place, converted into a type of the method's choosing.
            if lift == Lift::Into {
                return Some("a place lifted through `Into::into`, not modelled yet");
            }
            let function = matches!(lift, Lift::ByRef | Lift::ByValue);
            if function && cell.ret != Return::Tag {
                return Some("a function lift declared with a return type other than its own");
            }
            if function && !plain_place {
                return Some("a function lift handed a place reached through a route");
            }
        }
    }
    None
}

/// How a lift over an inherent method's call meets what the call answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lifted {
    /// The lift takes the answer, or there is no lift.
    Takes,
    /// rustc refuses the lift's call, with the code, for the reason.
    Refused(&'static str, &'static str),
    /// The model does not predict it, for the reason.
    Unpredicted(&'static str),
}

/// Returns how the cell's lift meets what its method's call answers.
/// "`with = path` passes each forwarded result through `path` on its way
/// out" (inherent-methods.md). A method returning `Self` or `Option<Self>`
/// wraps the payload's result back into the variant, and "with `with`, the
/// payload returns the plain value and `with` lifts the wrapped variant";
/// the arms are awaited where the method is `async` or returns `impl
/// Future`. Under `support::by_ref` and `support::by_value` the declared
/// type is theirs, `u64`, which names neither, so the function is handed
/// the payload's answer as it is, the payload's own type or its future
/// included; the payloads count as `support::Counted` there. Under the
/// other lifts the awaited answer is not modelled yet.
fn lifted(cell: &Cell) -> Lifted {
    let future = cell.ret.node().future().is_some();
    let unpredicted =
        Lifted::Unpredicted("a lift over an answer whose type the model does not spell");
    match cell.lift {
        Lift::Bare => Lifted::Takes,
        Lift::Some | Lift::Ok | Lift::Into if future => Lifted::Unpredicted("a lift over a future"),
        Lift::Some | Lift::Ok => Lifted::Takes,
        // `with = Into::into` "rebuilds the enum through its `From`
        // impls": the payload answers its own type, which converts into
        // the enum named in the return type, or a value that converts
        // into itself.
        Lift::Into => match cell.ret {
            Return::Tag | Return::Unit | Return::Shared | Return::Exclusive => Lifted::Takes,
            Return::This if cell.into_rebuilds() => Lifted::Takes,
            Return::This | Return::OptionThis => Lifted::Refused(
                "E0277",
                "`Into::into` handed an answer no `From` impl converts into the declared type",
            ),
            _ => unpredicted,
        },
        // A function taking `&T` takes a shared reference, and a mutable
        // one coerced to it.
        Lift::ByRef => match cell.ret {
            Return::Shared | Return::Exclusive | Return::Lent => Lifted::Takes,
            Return::Tag | Return::Unit | Return::This | Return::OptionThis | Return::Future => {
                Lifted::Refused(
                    "E0308",
                    "a function taking `&T` handed an answer that is no reference",
                )
            }
            _ => unpredicted,
        },
        // `support::by_value` takes a `T: Counted`, which `u64` and the
        // payloads are.
        Lift::ByValue => match cell.ret {
            Return::Tag | Return::This => Lifted::Takes,
            Return::Unit
            | Return::Shared
            | Return::Exclusive
            | Return::Lent
            | Return::OptionThis
            | Return::Future => Lifted::Refused(
                "E0277",
                "a function taking a `T: Counted` handed an answer that is not counted",
            ),
            _ => unpredicted,
        },
    }
}

/// Returns the return type the arms of the method under test meet. A
/// function lift's declared type is its own, `u64`, which names no `Self`
/// and no future, so its arms rewrap and await nothing and no limit of the
/// payload's answer concerns them (`lifted`).
fn arm_node(cell: &Cell) -> Node {
    match cell.lift {
        Lift::ByRef | Lift::ByValue => cell.declared_node(),
        Lift::Bare | Lift::Some | Lift::Ok | Lift::Into => cell.ret.node(),
    }
}

/// The sentences the docs promise for the cell, each with where it is
/// reported.
fn limits(cell: &Cell) -> Vec<Expected> {
    let mut expected = Vec::new();
    let mut expect = |limit, anchor| {
        let entry = Expected { limit, anchor };
        if !expected.contains(&entry) {
            expected.push(entry);
        }
    };
    let node = arm_node(cell);
    let receiver = cell.recv.descriptor();
    let argument = cell.reached_argument();
    let slots = cell.slots();
    let path = cell.path_descriptor();
    // The variant-specific rules of `m` concern the variants it is
    // forwarded to, and the method-wide ones apply when it is forwarded at
    // all: a method a block writes, or leaves to the default, is no
    // forwarding.
    let method_live = cell.method_slots();
    let forwarded = matches!(
        path.form,
        PathForm::Forwarded | PathForm::First | PathForm::Arms
    );

    // A sentence on the whole method sits on its signature in the block
    // when the block holds it, and on the trait's method otherwise.
    let on_method = match path.in_block {
        true => Anchor::BlockSignature,
        false => Anchor::Method,
    };

    // A method has no body for the rest when its mark names every variant,
    // `*` or "Every variant, one by one", since "No variant is left for a
    // body to serve" (inherent-methods.md,
    // `inherent_list_of_every_variant_with_body`); the model gives a body
    // under `*` no arms, so the sentence it reaches is the named list's.
    // `*` names a variant that holds no payload too
    // (`inherent_all_with_unforwardable`), whose way out depends on whether
    // the method may hold arms of its own (`wording`). "Naming every
    // variant, the conditional one included, is exhaustive in every build,
    // so the method takes no body" (behaviour test
    // `inherent_list_naming_a_conditional_variant`): the mark names `A`, so
    // the variants counted are those the enum declares. Under `*` with arms
    // of its own, "a variant with neither a payload nor an arm is an error
    // on that variant" (the decision record), and an arm under a `#[cfg]`
    // that does not hold leaves its variant forwarded.
    let unreachable = slots
        .iter()
        .any(|slot| slot.target().is_none() && !cell.answered_by_arm(slot));
    if path.form == PathForm::First && cell.declared_slots().len() == 1 {
        expect(Limit::BodyNeverRuns, Anchor::BlockSignature);
    }
    if path.mark == Some("*") && unreachable {
        expect(Limit::StarOverUnforwardable, Anchor::BlockSignature);
    }
    if path.form == PathForm::Arms {
        // "A body under `*` must be one `match self`. Any other body would
        // never run, because every variant is forwarded, so you get an
        // error" (limits.md); "A struct has one field and no variant for an
        // arm to name, so under `#[dispatch(*)]` a body would never run,
        // whatever it holds" (`inherent_all_with_body_on_a_struct`).
        let unmatched = cell.arms == Arms::Unmatched || cell.s0.descriptor().is_struct();
        if unmatched {
            expect(Limit::BodyNeverRuns, Anchor::BlockSignature);
        }
        // A body with code before its `match self` is told so, with the
        // way around it, "move this body's `match self` into an inherent
        // method marked `#[dispatch(*, call = name)]`"
        // (`inherent_all_with_code_around_its_match`), and the sentence is
        // the method's body, on an inherent block as in a partial block,
        // so the body as written, whose `match` names only the variants
        // the enum handles itself, never reaches rustc (#45). The body is
        // refused before its arms are read, as a body that is no
        // `match self` is.
        let preceded = cell.arms == Arms::Preceded && !cell.s0.descriptor().is_struct();
        if preceded {
            expect(Limit::BodyAroundItsMatch, Anchor::BlockSignature);
        }
        let unmatched = unmatched || preceded;
        // Open question: the documents do not order the sentences on the
        // body; a wildcard arm, as a body that is no `match self`, is read
        // as reported alone, before what the arms would meet.
        let wildcard = cell.arms == Arms::Wildcard;
        // "A trait method with a `Self` argument cannot have arms you write
        // yourself under `*`" and "A method with a reference receiver
        // cannot have arms you write yourself under `*` when every variant
        // of the enum is under `#[cfg]`" (limits.md).
        if !unmatched && !wildcard && cell.reached_argument().kind.is_some() {
            expect(Limit::ArmsBesideSelfArgument, Anchor::BlockSignature);
        }
        if !unmatched && !wildcard && cell.matched_by_place() {
            expect(Limit::ArmsMatchedByPlace, Anchor::BlockSignature);
        }
        // "Each arm you write names its variants by path, `Self::Name(..)`.
        // An arm that names none, `_` or a binding, is an arm for every
        // other variant, [..]. So you get an error" (limits.md).
        if wildcard {
            expect(Limit::ArmNamingNoVariant, Anchor::Arm);
        }
    }

    // "`#[dispatch(default)]` on a method without a body leaves the method
    // to the trait's default" (partial-impl-blocks.md), which a required
    // method has none of. "Over a restatement, that is the real trait's
    // default, which the restatement cannot see", so no sentence is written
    // there, and the impl lacks the method as a hand's does.
    let restated = cell.decl.descriptor().restated;
    if path.form == PathForm::Default && !cell.qual.descriptor().provided && !restated {
        expect(Limit::DefaultWithoutDefault, Anchor::BlockMethod);
    }

    // "A method that requires `Self: Sized` cannot be forwarded to a
    // `deref` variant that holds a trait object. [..] Leave the method to
    // the trait's default with `#[dispatch(default)]` in a partial impl
    // block" (limits.md, `dyn_payload_under_sized_method`). The sentence
    // names the variant, so it is that variant's arm, under its `#[cfg]`:
    // "An error about one variant follows that variant's `#[cfg]`. That
    // covers both the variant's form and the way a method reaches it", and
    // "Each variant a method cannot reach gets an error of its own"
    // (limits.md).
    //
    // Open question: the snapshot holds the enum's attribute alone, the
    // sentence on the trait's method; on a block that holds the method it
    // is read as staying there, on "the offending trait item" (limits.md),
    // the declaration whose bound the trait object does not meet.
    if forwarded && cell.requires_sized() {
        for (_, _, target) in &method_live {
            if target.is_object() {
                expect(Limit::SizedOnObject, Anchor::Method);
            }
        }
    }

    // A mark under `cfg_attr` is one sentence on the mark, which is on the
    // line of the field it marks (`under_cfg_attr`).
    if cell.s0.descriptor().under_cfg_attr {
        expect(Limit::MarkUnderCfgAttr, Anchor::Variant(0));
    }
    // A `clone` that cannot apply is one sentence on the word, on the line
    // of the field it is written on (`clone_misplaced`).
    if let Some(limit) = misplaced_clone(cell.s0) {
        expect(limit, Anchor::Variant(0));
    }

    // "Every other receiver with a type stays unforwarded. Its sentence now
    // names the method, the receiver and the way out" (a-shared-pointer-is-
    // cloned-where-its-holder-says-so.md): `self: Pin<Box<Self>>` would need
    // an allocation (receivers-that-allocate-are-rejected.md).
    if forwarded && receiver.unwrap.is_none() {
        expect(Limit::Receiver, on_method);
    }

    // "Every variant a trait is dispatched to holds exactly one unnamed
    // field, `Name(Payload)`, or marks the field to forward to with
    // `#[dispatch]`." A block method that names the variants it forwards
    // to is how a trait reaches the others, the control method included,
    // so the sentence stands where some method is forwarded to every
    // variant with no mark: the control method, or the method under test
    // a block is silent about.
    let silent = path.form == PathForm::Forwarded && path.mark.is_none() && cell.method_present();
    // The second trait is forwarded to every variant through its own
    // attribute.
    let stacked = cell.stack.descriptor().present;
    let dispatched = cell.base_reaches_all() || silent || stacked;
    for slot in slots.iter().filter(|_| dispatched) {
        match slot.variant {
            super::SlotVariant::Live(_) => {}
            super::SlotVariant::Unit => expect(Limit::UnitVariant, Anchor::Variant(slot.index)),
            super::SlotVariant::Pair => expect(Limit::TwoFields, Anchor::Variant(slot.index)),
        }
    }

    // `mismatch` in docs/options.md: a `Self` argument needs the result
    // for two different variants, which one variant never meets. The
    // variants counted are those the enum declares, since some build holds
    // a variant compiled out in this one.
    if path.form == PathForm::Forwarded
        && argument.kind.is_some()
        && argument.mismatch == MismatchSite::Missing
        && cell.needs_mismatch()
    {
        expect(Limit::SelfArgumentWithoutMismatch, Anchor::Method);
    }

    // "An enum cannot forward a method that returns `impl Trait`, at any
    // depth of the return type"; "The exception is `impl Future<Output =
    // T>`" (limits.md). With `with`, the payload returns the plain value
    // and the lift wraps the variant (inherent-methods.md); "Under `with =
    // Some` or `with = Ok` on an inherent method, the return type cannot
    // wrap `Self` twice, as in `Option<Option<Self>>`" (limits.md,
    // `lift_over_a_wrapped_self`).
    let lifted = matches!(cell.lift, Lift::Some | Lift::Ok);
    if lifted && node.holds_this() && node != Node::This {
        expect(Limit::SelfInReturn, on_method);
    }

    // "A return-position `impl Trait` is forwarded as it is. A struct's
    // `match` has one arm, so there is only one hidden type. An enum cannot
    // do this" (structs.md).
    let one_arm = cell.s0.descriptor().is_struct();
    let opaque = forwarded && !one_arm && matches!(node, Node::Iterator);
    if opaque {
        expect(Limit::OpaqueReturn, on_method);
    }

    // "`Self` anywhere else in a return type is an error", which "covers
    // [..] `Self` inside any other type" and "a tuple under an `Option` or
    // a `Result`" (what-is-generated.md).
    let conversion = node.conversion();
    if forwarded && conversion.is_none() && !matches!(node, Node::Iterator) {
        expect(Limit::SelfInReturn, on_method);
    }

    // "A variant reached through a route, `deref` included, cannot take
    // part in a method returning `Self`."
    //
    // The marked field of a variant with several gets the sentence of a
    // struct's marked field, `struct_self_return_other_fields`, since the
    // rebuild would drop the other fields (docs/structs.md); a marked field
    // with a route of its own gets the route's. Open question:
    // `docs/limits.md` and `tests/ui` hold the struct's case only.
    //
    // Open question: a route of several steps that starts with `*`, `via =
    // *.payload`, is read as a route, whose sentence names it, rather than
    // as `deref`; `tests/ui` pins `deref` alone and a field alone.
    //
    // Under `with = Into::into` the return type names the enum rather than
    // `Self`, so the payload's answer reaches `Into::into` as it is and
    // nothing is rewrapped; a variant without a `From` impl for it is a
    // rejection (`lifted`).
    let rewraps = cell.lift != Lift::Into;
    if rewraps && conversion.is_some() && node.holds_this() {
        for (slot, _, target) in &method_live {
            let anchor = Anchor::Variant(slot.index);
            if target.is_deref() {
                expect(Limit::DerefSelfReturn, anchor);
            } else if target.is_routed() {
                expect(Limit::RouteSelfReturn, anchor);
            } else if target.has_other_fields() {
                expect(Limit::SelfReturnOtherFields, anchor);
            }
        }
    }

    // A struct whose one field is named has no path that builds it, so
    // `Self` inside an `Option` or a `Result`, which `.map(..)` rebuilds
    // through a path, is reported on the field; `-> Self` is rebuilt by
    // the braces (docs/decisions/a-named-field-is-not-rebuilt-under-a-
    // wrapper.md).
    //
    // "A variant whose one field is named and marked, `Named { #[dispatch]
    // shape: Square }`, cannot forward a method that returns `Option<Self>`
    // or `Result<Self, E>`. [..] Write it as a tuple variant,
    // `Named(Square)`" (limits.md); its sentence names the variant and the
    // tuple variant.
    let mapped = rewraps
        && forwarded
        && node
            .conversion()
            .is_some_and(|conversion| maps(&conversion));
    if mapped && cell.s0.descriptor().form == Form::StructNamed {
        expect(Limit::NamedFieldUnderWrapper, Anchor::Variant(0));
    }
    if mapped {
        for (slot, _, target) in &method_live {
            if target.form == Form::MarkedNamed {
                expect(Limit::NamedVariantUnderWrapper, Anchor::Variant(slot.index));
            }
        }
    }

    // "`self: Box<Self>` is forwarded only to `deref` variants that hold a
    // `Box`" (limits.md); a plain variant is an error, since boxing it
    // again would allocate, and a `deref` variant over another pointer has
    // no `Box` to hand over (`box_self_on_a_shared_pointer`).
    //
    // Open question: a variant reached through a field is read as getting
    // the plain variant's sentence. A route that dereferences a pointer and
    // reads a field of what it points at, `*.payload`, holds a pointer but
    // none of the target, so it gets the sentence of a pointer that is no
    // `Box`: "there is no box to hand over" (limits.md), whatever the
    // pointer is.
    let place = matches!(cell.callee, Callee::Value | Callee::Field);
    if cell.recv == Receiver::Boxed && !place {
        for (slot, _, target) in &method_live {
            let deref = target.is_deref();
            let limit = match target.pointer() {
                Some(Pointer::Box) if deref => continue,
                Some(
                    Pointer::Box
                    | Pointer::Rc
                    | Pointer::Arc
                    | Pointer::Shared
                    | Pointer::Exclusive,
                ) => Limit::BoxSelfOnSharedPointer,
                None => Limit::BoxSelfPlain,
            };
            expect(limit, Anchor::Variant(slot.index));
        }
    }

    // "`clone`, beside `deref`, on the variant or field that holds the
    // pointer [..]. With it, a method that takes the enum or struct in the
    // same kind of pointer is forwarded. [..] Without it, or where the holder
    // is not that pointer dereferenced, the method is one sentence on the
    // payload. It names the method, the mark to add where the pointer is
    // already there, and the way out" (a-shared-pointer-is-cloned-where-
    // its-holder-says-so.md): a pointer there without the mark, a pointer of
    // another kind, and a payload held plain are each a sentence of its own.
    // "The pointer's kind is read from the name its type ends in, [..] and
    // the receiver's and the holder's have to match." An inherent method is
    // not modelled under these receivers (`unpredicted`).
    if let Some(pointer) = cell.recv.shared_pointer() {
        for (slot, _, target) in &method_live {
            // Open question: a trait object under a method that requires
            // `Self: Sized` is that sentence alone on its arm, which the
            // documents do not order against this one; the arm carries one.
            if target.is_object() && cell.requires_sized() {
                continue;
            }
            // Open question: a `clone` written where it cannot apply is told
            // once, on the word, and a method it would have served says
            // nothing more about that variant; the documents name only the
            // sentence on the word.
            if slot.index == 0 && misplaced_clone(cell.s0).is_some() {
                continue;
            }
            let limit = match target.no_clone(pointer) {
                None => continue,
                Some(NoClone::Unmarked) => Limit::SharedSelfUnmarked,
                Some(NoClone::OtherPointer) => Limit::SharedSelfOnOtherPointer,
                Some(NoClone::PastPointer) => Limit::SharedSelfPastPointer,
                Some(NoClone::Plain) => Limit::SharedSelfPlain,
            };
            expect(limit, Anchor::Variant(slot.index));
        }
    }

    // "A value cannot be moved out of a `deref` variant that holds
    // anything but a `Box`: a method taking `self` is reported on the
    // payload."
    //
    // A `Self` argument by value gets the same sentence, naming the
    // argument that would move.
    // An inherent place under `self: Box<Self>` is moved too, unless the
    // return type borrows it: the case
    // `place_moves_through_a_shared_pointer_under_a_boxed_receiver` holds
    // the same fragment.
    // A place the return type borrows moves nothing, under `self` by value
    // as under `self: Box<Self>`: the arm hands over the reference the
    // variant holds.
    //
    // An inherent method forwarded by name calls the payload's own method,
    // which borrows or moves its target as its own receiver says: the arm is
    // the hand's, `(*inner).m(x)`, and rustc's to judge (`rejections`), so
    // only a trait's method, whose target the signature takes by value, and
    // a place moved out are the sentence (limits.md).
    let moved_place = place && !node.borrows();
    let moves = match cell.recv {
        Receiver::Owned => (!place && !cell.inherent_call()) || moved_place,
        Receiver::Boxed => moved_place,
        Receiver::Shared
        | Receiver::Exclusive
        | Receiver::PinShared
        | Receiver::PinExclusive
        | Receiver::Rc
        | Receiver::Arc
        | Receiver::PinBoxed => false,
    };
    if moves || argument.kind == Some(ArgumentKind::Owned) {
        for (slot, _, target) in &method_live {
            if target.pointer().is_some_and(|pointer| !pointer.owns()) {
                expect(
                    Limit::MovesThroughSharedPointer,
                    Anchor::Variant(slot.index),
                );
            }
        }
    }

    // `deref` dispatches `Rc<T>`, `Arc<T>` and `&T` "like a plain `T`"
    // (docs/options.md), but nothing can be borrowed mutably through them:
    // a method that borrows its target mutably gets one sentence on the
    // payload (docs/decisions/a-borrow-a-shared-pointer-cannot-lend-is-a-
    // sentence.md). An inherent place borrows mutably only where its
    // declared type does.
    let exclusive = (receiver.lends == Lends::Exclusive
        || argument.kind == Some(ArgumentKind::Exclusive))
        && (!place || node.borrows_mutably());
    if exclusive {
        for (slot, _, target) in &method_live {
            if target
                .pointer()
                .is_some_and(|pointer| !pointer.lends_mutably())
            {
                expect(
                    Limit::MutableBorrowThroughSharedPointer,
                    Anchor::Variant(slot.index),
                );
            }
        }
    }

    // A `mismatch` on the enum names a method of every build: one under a
    // `#[cfg]` that does not hold takes its mismatch on the trait method
    // (docs/decisions/an-option-names-an-item-of-every-build.md), and the
    // option is reported where it is written.
    let enum_mismatch = path.form == PathForm::Forwarded
        && path.site != PathSite::Inherent
        && cell.arg.descriptor().kind.is_some()
        && cell.arg.descriptor().mismatch == MismatchSite::Enum;
    if enum_mismatch && !cell.method_present() {
        let anchor = match path.site {
            PathSite::Block => Anchor::BlockAttribute,
            PathSite::Attribute | PathSite::Inherent => Anchor::Attribute,
        };
        expect(Limit::MismatchForAbsentMethod, anchor);
    }

    // "Without `via_mut`, a mutable borrow through a route that ends in a
    // method call is an error on the variant. [..] The error names
    // `via_mut`" (routes.md): a method that borrows
    // the target mutably, by `&mut self`, by `self: Pin<&mut Self>` or in
    // a `&mut Self` argument, over a route that ends in a method call and
    // names no route for a mutable borrow. The sentence names the receiver
    // or the argument as the signature has it.
    if receiver.lends == Lends::Exclusive || argument.kind == Some(ArgumentKind::Exclusive) {
        for (slot, _, target) in &method_live {
            if target.borrows_mutably_through_a_call() {
                expect(Limit::MethodRouteOnMutSelf, Anchor::Variant(slot.index));
            }
        }
    }

    // "`from`, `try_from` and `into` are options of an enum; a struct gets
    // no conversions" (struct_from_option), and under `into` "Every variant
    // has to hold a payload and take part in the conversions" (options.md),
    // which a variant with other fields or none does not hold alone.
    let conversion = cell.conv.descriptor();
    if one_arm && conversion.option.is_some() {
        expect(Limit::StructConversion, Anchor::Attribute);
    }
    // "Two attributes may give `from` the same value. An attribute that
    // gives it the other value contradicts the first, and you get an
    // error", and "A target listed twice, on two attributes or on one,
    // would be the same `From` written twice, and you get an error"
    // (options.md), on the later option. A struct's conversion options are
    // its one sentence.
    if conversion.repeated && !one_arm {
        let anchor = match conversion.other_option {
            Some(_) => Anchor::OtherAttribute,
            None => Anchor::Attribute,
        };
        let limit = match conversion.into {
            true => Limit::IntoRepeated,
            false => Limit::FromContradicted,
        };
        expect(limit, anchor);
    }
    // A restated enum gets "No conversions and no inherent impl. The orphan
    // rules and the language refuse both for a type from another crate"
    // (restatements.md), and an option asking for one, or for none, is its
    // sentence (`restated_enum_conversions`). A restated struct gets "No
    // inherent impl and no conversions, as for an enum. [..] no struct gets
    // conversions" (restatements.md), the struct's sentence alone.
    if cell.owner == Owner::Remote && conversion.option.is_some() && !one_arm {
        expect(Limit::RestatedConversions, Anchor::Attribute);
    }
    // A variant whose payload is the enum's type parameter: "`I` is a type
    // parameter of `Adapter`, so `From<I>` would overlap the other variants'
    // `From` impls" (`from_overlap_type_parameter`), and "`TryFrom<Kind>
    // for T` would implement a foreign trait for a type parameter, which
    // the orphan rules forbid" (`try_from_type_parameter`), each on the
    // variant. The unchecked default writes `from = false` beside another
    // variant, as the golden `generic_payloads` does.
    //
    // Open question: the sentence names "the other variants' `From`
    // impls"; it is read as standing where another variant gets one.
    let parameter = cell.generic == Generics::Payload
        && cell.conv != Conversion::Unchecked
        && slots.first().is_some_and(|slot| slot.index == 0);
    if parameter {
        let from = cell.from_slots();
        let own = from.iter().any(|slot| slot.index == 0);
        let others = from.iter().any(|slot| slot.index != 0);
        if own && others {
            expect(Limit::FromOverlapTypeParameter, Anchor::Variant(0));
        }
        if conversion.try_from.is_some() && !conversion.first_left_out {
            expect(Limit::TryFromTypeParameter, Anchor::Variant(0));
        }
    }
    if conversion.into && !one_arm {
        for slot in &slots {
            match slot.variant {
                super::SlotVariant::Unit => expect(Limit::IntoWithoutPayload, Anchor::Attribute),
                super::SlotVariant::Pair => {}
                super::SlotVariant::Live(target) => {
                    if target.descriptor().has_other_fields() {
                        expect(Limit::IntoOtherFields, Anchor::Attribute);
                    }
                }
            }
        }
    }

    // `type X;` becomes `type X = <FirstVariant as Trait>::X;`
    // (what-is-generated.md), and a variant whose target has no nameable
    // type takes no part (routes.md): with no variant whose target is
    // named, the sentence of `all_variants_conditional` is on the enum.
    // "Associated types and consts come from the first variant that is
    // always compiled in and whose target has a type the attribute can
    // name" (what-is-generated.md), so only those can supply it. "A generic
    // associated type comes from the enum or the struct, in a partial impl
    // block. It cannot come from the first variant" (limits.md,
    // `generic_associated_type`), and a block that does not declare it gets
    // the same sentence (`gat_undeclared_in_block`), on the trait's
    // declaration of the type, which the enum reads.
    let gat = node
        .associated()
        .iter()
        .any(|(associated, _)| *associated == Associated::Item);
    if gat && !cell.declares_gat() && !cell.takes_gat_from_field() {
        expect(Limit::GenericAssociatedType, Anchor::Associated);
    }

    let items = cell.agree.descriptor().items;
    // A method without a receiver is no item taken from the first variant:
    // an enum leaves it to its default.
    let taken = node.associated().iter().any(|(_, overridden)| !overridden)
        || items
            .iter()
            .any(|item| item.overridden.is_none() && item.kind != ItemKind::Function);
    let supplier = cell.supplier();
    if taken && supplier.is_none() {
        expect(Limit::UnsuppliedType, Anchor::Enum);
    }

    // "Every other variant is checked to agree, and a disagreement is an
    // error on that variant", for a type and, for a const, when "the
    // const's type is an integer, a float, `bool`, `char` or `&str`" and
    // "the enum has no type or const parameter (lifetime parameters do not
    // matter here)" (what-is-generated.md). A variant whose target has no
    // nameable type gets "No agreement check" (routes.md), nor does one
    // that holds no payload: "a variant reached through a field or a method
    // is left out of the check: its const is not compared with the first
    // variant's" (limits.md), so it disagrees silently.
    //
    // Open question: a variant under a `#[cfg]` that holds is read as
    // checked in the builds that hold it, its check carried under the
    // `cfg` as its arm is.
    // "a disagreeing associated type shows up as a type error in the arm of
    // a method that returns it" (routes.md): the arms of `kind` hand over
    // each payload's own type, so where two of them differ the `match` is
    // rustc's E0308, on the enum (`associated_type_disagreement`), beside
    // the agreement check's E0271 on the variant, or alone where the
    // variant takes no part in the check. A type no variant supplies holds
    // its sentence, which the arms meet as no type of theirs.
    let kinds = returned_kinds(cell);
    if supplier.is_some() && kinds.iter().any(|kind| *kind != kinds[0]) {
        expect(Limit::ArmsDisagree, Anchor::Enum);
    }
    if let Some(supplier) = supplier {
        for item in items.iter().filter(|item| item.overridden.is_none()) {
            let checked = match item.kind {
                ItemKind::Type => true,
                ItemKind::Function => false,
                // The second trait declares the same consts, and its impl,
                // which the enum's attribute writes, has none of a block's
                // header parameters, so its check runs where the enum has
                // none of its own.
                ItemKind::Const => {
                    let enum_generic = cell.generic.descriptor().parameter.is_some()
                        || cell.owner == Owner::Remote;
                    let second = cell.stack.descriptor().present && !enum_generic;
                    item.comparable && (!cell.is_generic() || second)
                }
            };
            if !checked {
                continue;
            }
            let limit = match item.kind {
                ItemKind::Type => Limit::TypeDisagreement,
                ItemKind::Const | ItemKind::Function => Limit::ConstDisagreement,
            };
            for slot in &slots {
                let other = slot.index != supplier.index && slot.names_its_target();
                if other && item.differs(supplier.holds, slot.holds) {
                    expect(limit, Anchor::Variant(slot.index));
                }
            }
        }
    }

    // Open question: the documents do not order a sentence on the
    // signature against one on the body's arms. A return a lift cannot
    // wrap keeps the method as written beside its sentence, and the run
    // has the arms of that body unread, its wildcard arm not reported,
    // where a body that is no `match self` or holds a statement before it
    // is reported before the signature is read; the model takes that
    // reading.
    let signature_refused = expected
        .iter()
        .any(|expected| expected.limit == Limit::SelfInReturn);
    if signature_refused {
        expected.retain(|expected| expected.limit != Limit::ArmNamingNoVariant);
    }
    expected.sort();
    expected
}

/// Returns the type each arm of the method returning the trait's own type
/// hands over, in the order of the arms: the type of the payload each
/// variant the control method reaches holds; none where the trait has no
/// such method.
fn returned_kinds(cell: &Cell) -> Vec<&'static str> {
    if !cell.agree.descriptor().returned {
        return Vec::new();
    }
    let Some(kind) = cell
        .agree
        .descriptor()
        .items
        .iter()
        .find(|item| item.kind == ItemKind::Type)
    else {
        return Vec::new();
    };
    cell.base_slots()
        .iter()
        .map(|(slot, _, _)| kind.values[slot.holds])
        .collect()
}

/// Returns whether a conversion rebuilds `Self` through a path that
/// `.map(..)` or `.map_err(..)` takes.
fn maps(conversion: &super::returns::Conversion) -> bool {
    use super::returns::Conversion as Step;
    match conversion {
        Step::Keep | Step::Rewrap | Step::Into => false,
        Step::Map(inner) => matches!(**inner, Step::Rewrap) || maps(inner),
        Step::Result(ok, error) => {
            matches!(**ok, Step::Rewrap)
                || matches!(**error, Step::Rewrap)
                || maps(ok)
                || maps(error)
        }
        Step::Tuple(elements) => elements.iter().any(maps),
    }
}

/// The forwardings no hand can write, each with the rustc error the hand
/// gets. Where the macro answers such a shape with a sentence, the shape is
/// a limit rule instead.
fn rejections(cell: &Cell) -> Vec<Rejection> {
    let mut rejections = Vec::new();
    let mut reject = |code, reason, method| {
        rejections.push(Rejection {
            code,
            reason,
            method,
        })
    };
    let node = cell.ret.node();
    let receiver = cell.recv.descriptor();
    let argument = cell.reached_argument();
    let qualifier = cell.qual.descriptor();
    let live = cell.method_slots();
    // The method's body is written wherever it is forwarded, even when every
    // arm is a variant's sentence or no variant is left in the build, so
    // what the body itself captures is rejected whatever the variants hold.
    let form = cell.path_descriptor().form;
    let forwarded = cell.method_present()
        && matches!(form, PathForm::Forwarded | PathForm::First | PathForm::Arms);
    let any = |predicate: &dyn Fn(&super::target::TargetDescriptor) -> bool| {
        live.iter().any(|(_, _, target)| predicate(target))
    };

    // A route ending in a method call hands the method's result over as it
    // is (docs/decisions/an-arm-reaches-its-target-through-a-route.md): a
    // method that lends serves the receivers that take a reference, one
    // that yields the target by value serves `self` by value. The other
    // pairing is a type error the hand's call gets as well.
    let owned = cell.recv == Receiver::Owned || argument.kind == Some(ArgumentKind::Owned);
    // The call is qualified by the trait alone where the route ends in a
    // method (routes.md), so under `self` by value its `Self` is inferred
    // from the reference the method lends, which does not implement the
    // trait; a `Self` argument by value beside a reference receiver is the
    // reference where the payload was expected.
    if any(&|target| target.ends_in_loan()) && owned {
        let code = match cell.recv {
            Receiver::Owned => "E0277",
            Receiver::Shared
            | Receiver::Exclusive
            | Receiver::Boxed
            | Receiver::PinShared
            | Receiver::PinExclusive
            | Receiver::Rc
            | Receiver::Arc
            | Receiver::PinBoxed => "E0308",
        };
        reject(
            code,
            "a lent target handed to a method that takes it by value",
            Forwarded::Method,
        );
    }
    let borrowed = matches!(
        argument.kind,
        Some(ArgumentKind::Shared | ArgumentKind::Exclusive)
    );
    if any(&|target| target.ends_in_temporary()) && (receiver.lends == Lends::Shared || borrowed) {
        reject(
            "E0308",
            "a yielded target handed to a method that takes a reference",
            Forwarded::Method,
        );
    }
    // An inherent `value` reads the target itself, and a route ending in a
    // method call hands the method's result over as it is (routes.md: "a
    // route ending in a method call yields a value";
    // docs/decisions/an-arm-reaches-its-target-through-a-route.md). A
    // method that lends yields a reference, so the target declared by
    // value, or handed to `Some` or `Ok`, is the reference, a type error a
    // hand handing the result over as it is gets too.
    //
    // Open question: the decision is written for the trait's forwarding;
    // a place read through a route is read as following it, so `value` is
    // never dereferenced out of what the method lends.
    let by_value_place = cell.callee == Callee::Value
        && cell.target_node() == Node::Payload
        && matches!(cell.lift, Lift::Bare | Lift::Some | Lift::Ok);
    if by_value_place && any(&|target| target.ends_in_loan()) {
        reject(
            "E0308",
            "a lent target read by value, which hands the reference over as it is",
            Forwarded::Method,
        );
    }
    // A route that reads a field of what a method lends, `via =
    // .get().payload`, reaches a place behind the shared reference the call
    // returned (routes.md: `.method()` for what a method returns, "in any
    // sequence"), which can be neither borrowed mutably nor moved out of.
    // The sentence for a route through a method concerns one that ends in
    // the call (limits.md), so a hand's call gets rustc's error, and so
    // does the attribute's.
    // A method left to the default of a real trait that gives it none,
    // through a mark of `default` or a restatement that leaves it out, is
    // missing from the impl, a hand's included.
    let defaulted = cell.path_descriptor().form == PathForm::Default;
    if defaulted && cell.decl.descriptor().restated && !qualifier.provided {
        reject(
            "E0046",
            "a method left to the real trait's default, which it does not have",
            Forwarded::Method,
        );
    }
    // A trait object has no size known to the call: moved out of its box
    // for `self` by value, or pinned again for a pinned receiver, which
    // needs that "every payload has to be `Unpin`" (what-is-generated.md),
    // it is rustc's E0277 for a hand's call too. A method that requires
    // `Self: Sized` has its sentence as that arm instead.
    let unsized_handover = matches!(
        cell.recv,
        Receiver::Owned | Receiver::PinShared | Receiver::PinExclusive
    );
    if any(&|target| target.is_object()) && unsized_handover && !cell.requires_sized() {
        reject(
            "E0277",
            "a trait object moved out of its box or pinned again, which its size or `Unpin` refuses",
            Forwarded::Method,
        );
    }
    let through_loan = any(&|target| target.reads_through_a_loan());
    let exclusive =
        receiver.lends == Lends::Exclusive || argument.kind == Some(ArgumentKind::Exclusive);
    if through_loan && exclusive {
        reject(
            "E0596",
            "a field of what a method lends, borrowed mutably",
            Forwarded::Method,
        );
    }
    if through_loan && owned {
        reject(
            "E0507",
            "a field of what a method lends, moved out of the loan",
            Forwarded::Method,
        );
    }
    let base_slots = cell.base_slots();
    let some_yield = base_slots
        .iter()
        .any(|(_, _, target)| target.ends_in_temporary());
    let every_yield = base_slots
        .iter()
        .all(|(_, _, target)| target.ends_in_temporary());
    if some_yield && !every_yield {
        reject(
            "E0308",
            "a yielded target handed to the control method, which takes `&self`",
            Forwarded::Base,
        );
    }
    // The second trait's method takes the receiver its own variants allow,
    // over every variant.
    let live_all = cell.live_slots();
    let other_some = live_all
        .iter()
        .any(|(_, _, target)| target.ends_in_temporary());
    let other_every = live_all
        .iter()
        .all(|(_, _, target)| target.ends_in_temporary());
    if cell.stack.descriptor().present && other_some && !other_every {
        reject(
            "E0308",
            "a yielded target handed to the second trait's method, which takes `&self`",
            Forwarded::Base,
        );
    }

    // "Any other `with` is handed the target as it stands. Under `&self`,
    // that is the reference the pattern binds. For a place reached through
    // `via` or `field`, it is the place by value" (inherent-methods.md): a
    // function taking `&T` is handed a value where the binding owns or the
    // place is a field, and one taking `T` is handed a reference where the
    // binding borrows. A build that compiles every variant out has no arm
    // to hand anything over (an inherent `*` over an enum that may be
    // empty).
    let by_reference = cell.recv.descriptor().lends != Lends::Nothing;
    let value = cell.callee == Callee::Value && !live.is_empty();
    let field = cell.callee == Callee::Field && !live.is_empty();
    if cell.lift == Lift::ByRef && ((value && !by_reference) || field) {
        reject(
            "E0308",
            "a function taking `&T` handed the target or a field by value",
            Forwarded::Method,
        );
    }
    if cell.lift == Lift::ByValue && value && by_reference {
        reject(
            "E0277",
            "a function taking `T` handed the reference the pattern binds",
            Forwarded::Method,
        );
    }
    // A lift over a call that does not take what the call answers is a
    // type error the hand's call of the same function gets as well.
    let called = cell.callee.calls();
    if let Lifted::Refused(code, reason) = lifted(cell) {
        if called && forwarded && !live.is_empty() {
            reject(code, reason, Forwarded::Method);
        }
    }

    // A boxed future whose output is converted is one `async move` block
    // that holds the receiver and the arguments across the arms' `.await`
    // (docs/decisions/a-boxed-future-is-rewrapped-by-boxing.md), and the
    // future is `+ Send`, as `#[async_trait]` writes it. The block is
    // `Send` only where the enum is `Sync` under a shared receiver, and
    // `Send` under any other; a variant over an `Rc` is neither, and nor is
    // a block that holds `self: Rc<Self>`, so a
    // hand's block is refused too, with rustc's error for a future, which
    // has no code. A boxed future forwarded as it is holds nothing of the
    // enum, except under `self: Rc<Self>` and `self: Arc<Self>`, whose
    // `match` "sits in a future of its own that the pointer moves into"
    // whatever the output (a-shared-pointer-is-cloned-where-its-holder-
    // says-so.md), so under `self: Rc<Self>` that future is not `Send`.
    let shared = cell.recv.shared_pointer().is_some();
    let in_a_block = node.future().is_some_and(|(kind, output)| {
        kind == FutureKind::Boxed
            && (shared
                || output
                    .conversion()
                    .is_some_and(|conversion| !conversion.is_keep()))
    });
    let unsendable = cell
        .live_slots()
        .iter()
        .any(|(_, _, target)| target.pointer() == Some(Pointer::Rc))
        || cell.recv == Receiver::Rc;
    if forwarded && in_a_block && unsendable {
        reject(
            "future cannot be sent between threads safely",
            "a boxed future, `+ Send`, whose `async move` block holds an `Rc`",
            Forwarded::Method,
        );
    }
    // An inherent call by name is written as the hand writes it, `(*inner).
    // m(x)`, under `self` by value as under any receiver (limits.md): a
    // payload's method that takes `self` moves its target out from behind
    // a pointer that does not own it, rustc's E0507 for the hand's arm as
    // well. A variant whose arm is a sentence rewrapping `Self` calls
    // nothing. Borrow checking runs only over a method that type-checks,
    // so the error comes after every other.
    let rewrapped = cell.lift != Lift::Into
        && arm_node(cell).holds_this()
        && arm_node(cell).conversion().is_some();
    let consumed = cell.recv == Receiver::Owned
        && cell.inherent_call()
        && cell.callee != Callee::Borrowing
        && !rewrapped;
    if consumed
        && forwarded
        && any(&|target| target.pointer().is_some_and(|pointer| !pointer.owns()))
    {
        reject(
            "E0507",
            "a payload's method taking `self` called on a target behind a pointer that does not own it",
            Forwarded::Method,
        );
    }
    // A payload's method that borrows its receiver answers for the borrow
    // of the target, which is `'a` where the arm binds the `&'a P0` the
    // variant holds, or a reborrow through `&'a mut P0`; a binding that
    // owns its target, a payload, a wrapper or a pointer that owns or
    // counts, is dropped at the end of the arm, so a borrow of it returned
    // for `'a` is rustc's E0515 for the hand's arm as well.
    let lent = cell.callee == Callee::Borrowing && arm_node(cell) == Node::Lent;
    if lent && forwarded && any(&|target| !target.borrows()) {
        reject(
            "E0515",
            "a borrow of a target the arm owns and drops, returned for the subject's lifetime",
            Forwarded::Method,
        );
    }
    rejections
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Return;

    #[test]
    fn the_neutral_cell_passes() {
        assert_eq!(verdict(&Cell::neutral()), Verdict::Pass);
    }

    #[test]
    fn a_receiver_not_forwarded_is_a_limit_on_the_method() {
        let cell = Cell {
            recv: Receiver::PinBoxed,
            ..Cell::neutral()
        };
        assert_eq!(
            verdict(&cell),
            Verdict::Limit(vec![Expected {
                limit: Limit::Receiver,
                anchor: Anchor::Method
            }])
        );
    }

    #[test]
    fn a_shared_receiver_is_judged_per_target() {
        let judged = |id: &str| verdict(&Cell::parse(id).expect("an id"));
        let on = |limit, slot| {
            Verdict::Limit(vec![Expected {
                limit,
                anchor: Anchor::Variant(slot),
            }])
        };
        assert_eq!(
            judged("s0=deref-rc-clone s1=deref-rc-clone recv=rc"),
            Verdict::Pass
        );
        assert_eq!(judged("s0=deref-arc-clone s1=none recv=arc"), Verdict::Pass);
        assert_eq!(
            judged("s0=struct-deref-arc-clone s1=none recv=arc"),
            Verdict::Pass
        );
        assert_eq!(
            judged("s0=deref-rc-clone recv=rc"),
            on(Limit::SharedSelfPlain, 1)
        );
        assert_eq!(
            judged("s0=deref-rc s1=none recv=rc"),
            on(Limit::SharedSelfUnmarked, 0)
        );
        assert_eq!(
            judged("s0=deref-arc-clone s1=none recv=rc"),
            on(Limit::SharedSelfOnOtherPointer, 0)
        );
        assert_eq!(
            judged("s0=struct-deref-arc s1=none recv=arc"),
            on(Limit::SharedSelfUnmarked, 0)
        );
        assert_eq!(judged("s0=marked-clone"), on(Limit::CloneWithoutDeref, 0));
        assert_eq!(
            judged("s0=marked-box-clone"),
            on(Limit::CloneOnOtherPointer, 0)
        );
    }

    #[test]
    fn a_parameter_the_call_leaves_out_is_read_or_unmodelled() {
        let judged = |id: &str| verdict(&Cell::parse(id).expect("an id"));
        // The method's arms under `*` read it, or its body for the rest.
        assert_eq!(judged("path=inherent-arms callee=listed"), Verdict::Pass);
        assert_eq!(judged("path=inherent-some callee=listed"), Verdict::Pass);
        // Nothing reads it: the user's own unused argument.
        assert!(matches!(
            judged("path=inherent callee=listed"),
            Verdict::Unmodelled(_)
        ));
        assert!(matches!(
            judged("path=inherent-arms callee=listed arms=cfg-off"),
            Verdict::Unmodelled(_)
        ));
        // A call that names every parameter leaves nothing out.
        assert_eq!(judged("path=inherent callee=reordered"), Verdict::Pass);
        // Beside a sentence about the method it is read where the error is.
        assert!(matches!(
            judged("s1=unit path=inherent callee=listed"),
            Verdict::Limit(_)
        ));
    }

    #[test]
    fn a_mutable_return_under_a_shared_receiver_is_malformed() {
        let cell = Cell {
            ret: Return::Exclusive,
            ..Cell::neutral()
        };
        assert!(matches!(verdict(&cell), Verdict::Malformed(_)));
        let departed = Cell {
            s0: Target::DerefBox,
            ..cell
        };
        assert_eq!(verdict(&departed), Verdict::NonCanonical);
    }
}
