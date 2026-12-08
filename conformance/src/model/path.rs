//! What a path is: where the trait's impl for the subject is written, and
//! how the method under test reaches the variants.

use super::axes::Path;

/// Where the forwarding is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// The trait named on the subject's `#[whichever::dispatch(..)]`.
    Attribute,
    /// A `#[whichever::dispatch] impl Probe for E` block, the subject
    /// carrying a bare `#[whichever::dispatch]`.
    Block,
    /// An inherent `#[whichever::dispatch] impl E` block, beside the trait
    /// named on the subject for the control method.
    Inherent,
}

/// What the method under test is on the subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Forwarded to every variant.
    Forwarded,
    /// Forwarded to the first variant, with a body for the others.
    First,
    /// Left to the trait's default with `#[dispatch(default)]`.
    Default,
    /// Written by the block itself.
    Written,
    /// Forwarded to every variant but those the body's own arms answer,
    /// `#[dispatch(*)]` with a body that is one `match self`.
    Arms,
}

/// A path's description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathDescriptor {
    /// Where the forwarding is asked for.
    pub site: Site,
    /// What the method under test is.
    pub form: Form,
    /// The `#[dispatch(..)]` on the method in the block: `*`, `A` or
    /// `default`; `None` when the method carries none or is not in it.
    pub mark: Option<&'static str>,
    /// Whether the block holds the method under test.
    pub in_block: bool,
    /// Whether the block holds a macro invocation, which the block's
    /// reader cannot see into and reports (limits.md).
    pub invocation: bool,
    /// Whether the block holds `m` without a body and without a mark,
    /// which nothing gives a body, so the block's reader reports it
    /// (limits.md).
    pub bodiless: bool,
    /// The predicate of the `#[cfg]` the item the block cannot read, the
    /// invocation or the bodiless method, is under, if any. "An item of a
    /// partial impl block that cannot be read also follows its own
    /// `#[cfg]`. [..] Where the `cfg` is off, the block is read without the
    /// item and forwards as usual" (limits.md).
    pub unread_cfg: Option<&'static str>,
    /// Whether the block's mark on `m`, or the method it writes, is under
    /// the trait method's own `#[cfg]`, as a hand writes the item.
    pub follows_cfg: bool,
    /// A mark the block holds for a method the trait does not have, beside
    /// what it says about `m`, if any.
    pub unclaimed: Option<Unclaimed>,
    /// A second item named `m` the block holds beside the one the path
    /// writes, a mark beside the method written in full or the method
    /// beside a mark, if any.
    pub beside: Option<Beside>,
}

/// A second item named `m` in a partial block, beside the path's own: a
/// mark beside the method the block writes in full, or the method written
/// in full beside the path's mark
/// (a-mark-beside-the-written-method-is-a-sentence.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beside {
    /// The `#[dispatch(..)]` the item beside carries, or `None` where it is
    /// `m` written in full.
    pub mark: Option<&'static str>,
    /// The predicate of the `#[cfg]` the item beside is under, if any.
    pub cfg: Option<&'static str>,
    /// The predicate of the `#[cfg]` the path's own item is under, if any.
    pub own_cfg: Option<&'static str>,
    /// The path the cell forwards as, which is the block without the item
    /// beside.
    pub alone: Path,
}

impl Beside {
    /// Returns the written method and the mark of the pair, whichever of
    /// them the path writes; `own_mark` is the path's own mark, which is
    /// the pair's where the item beside is the written method.
    pub fn pair(&self, own_mark: Option<&'static str>) -> PairOfItems {
        match self.mark {
            Some(mark) => PairOfItems {
                written_cfg: self.own_cfg,
                mark_cfg: self.cfg,
                mark,
            },
            None => PairOfItems {
                written_cfg: self.cfg,
                mark_cfg: self.own_cfg,
                mark: own_mark.unwrap_or("default"),
            },
        }
    }
}

/// The method a block writes in full and the mark of its name, as the
/// block holds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairOfItems {
    /// The predicate of the `#[cfg]` the written method is under, if any.
    pub written_cfg: Option<&'static str>,
    /// The predicate of the `#[cfg]` the mark is under, if any.
    pub mark_cfg: Option<&'static str>,
    /// The `#[dispatch(..)]` the mark carries.
    pub mark: &'static str,
}

/// A marked method of a partial block whose name the trait does not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unclaimed {
    /// The method's name.
    pub name: &'static str,
    /// The `#[dispatch(..)]` it carries.
    pub mark: &'static str,
    /// Whether it has a body for the variants the mark does not name.
    pub body: bool,
    /// The predicate of the `#[cfg]` the marked method is under, if any.
    pub cfg: Option<&'static str>,
}

/// A name the trait under test never had, and no method's typo.
pub const GONE: &str = "purge";

/// A name one edit from the method under test, `m`.
pub const TYPO: &str = "mm";

/// The mark of a method that names two fields of a struct, the held field
/// first and the label second.
pub const TWO_FIELDS: &str = "held, label";

impl PathDescriptor {
    /// Returns whether the block holds an item it cannot read, an
    /// invocation or a bodiless method, in some build.
    pub fn holds_unread(&self) -> bool {
        self.invocation || self.bodiless
    }

    /// Returns whether the block holds an item it cannot read in this
    /// build, which it is then not read for.
    pub fn reads_unread(&self) -> bool {
        self.holds_unread() && self.unread_cfg != Some("any()")
    }
}

impl Path {
    /// Returns the path's description.
    pub fn descriptor(self) -> PathDescriptor {
        let with = |site, form, mark, in_block| PathDescriptor {
            site,
            form,
            mark,
            in_block,
            invocation: false,
            bodiless: false,
            unread_cfg: None,
            follows_cfg: true,
            unclaimed: None,
            beside: None,
        };
        let unclaimed = |name, mark, body, cfg| PathDescriptor {
            unclaimed: Some(Unclaimed {
                name,
                mark,
                body,
                cfg,
            }),
            ..with(Site::Block, Form::Forwarded, None, false)
        };
        let mark_beside_written = |mark, cfg, own_cfg| PathDescriptor {
            beside: Some(Beside {
                mark: Some(mark),
                cfg,
                own_cfg,
                alone: Path::BlockWritten,
            }),
            ..with(Site::Block, Form::Written, None, true)
        };
        match self {
            Path::Attribute => with(Site::Attribute, Form::Forwarded, None, false),
            Path::Block => with(Site::Block, Form::Forwarded, None, false),
            Path::BlockStar => with(Site::Block, Form::Forwarded, Some("*"), true),
            Path::BlockSome => with(Site::Block, Form::First, Some("A"), true),
            Path::BlockDefault => with(Site::Block, Form::Default, Some("default"), true),
            Path::BlockWritten => with(Site::Block, Form::Written, None, true),
            Path::Inherent => with(Site::Inherent, Form::Forwarded, Some("*"), true),
            Path::InherentSome => with(Site::Inherent, Form::First, Some("A"), true),
            Path::BlockArms => with(Site::Block, Form::Arms, Some("*"), true),
            Path::InherentArms => with(Site::Inherent, Form::Arms, Some("*"), true),
            Path::InherentFields => with(Site::Inherent, Form::Forwarded, Some(TWO_FIELDS), true),
            Path::BlockFields => with(Site::Block, Form::Forwarded, Some(TWO_FIELDS), true),
            Path::BlockMacro => PathDescriptor {
                invocation: true,
                ..with(Site::Block, Form::Forwarded, None, false)
            },
            Path::BlockMacroOn => PathDescriptor {
                invocation: true,
                unread_cfg: Some("all()"),
                ..with(Site::Block, Form::Forwarded, None, false)
            },
            Path::BlockMacroOff => PathDescriptor {
                invocation: true,
                unread_cfg: Some("any()"),
                ..with(Site::Block, Form::Forwarded, None, false)
            },
            Path::BlockBodilessOn => PathDescriptor {
                bodiless: true,
                unread_cfg: Some("all()"),
                ..with(Site::Block, Form::Forwarded, None, true)
            },
            Path::BlockBodilessOff => PathDescriptor {
                bodiless: true,
                unread_cfg: Some("any()"),
                ..with(Site::Block, Form::Forwarded, None, true)
            },
            Path::BlockDefaultGone => unclaimed(GONE, "default", false, None),
            Path::BlockStarGone => unclaimed(GONE, "*", false, None),
            Path::BlockSomeGone => unclaimed(GONE, "A", true, None),
            Path::BlockStarTypo => unclaimed(TYPO, "*", false, None),
            Path::BlockDefaultGoneOff => unclaimed(GONE, "default", false, Some("any()")),
            Path::BlockDefaultUnconditional => PathDescriptor {
                follows_cfg: false,
                ..with(Site::Block, Form::Default, Some("default"), true)
            },
            Path::BlockWrittenDefault => mark_beside_written("default", None, None),
            Path::BlockWrittenStar => mark_beside_written("*", None, None),
            Path::BlockWrittenDefaultOff => mark_beside_written("default", Some("any()"), None),
            Path::BlockWrittenDefaultSame => {
                mark_beside_written("default", Some("all()"), Some("all()"))
            }
            Path::BlockWrittenOffDefault => PathDescriptor {
                beside: Some(Beside {
                    mark: None,
                    cfg: Some("any()"),
                    own_cfg: None,
                    alone: Path::BlockDefault,
                }),
                ..with(Site::Block, Form::Default, Some("default"), true)
            },
        }
    }
}
