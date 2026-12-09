//! Traits with the shapes a dispatch enum meets in practice, defined in
//! their own crate so that `smoke-enums` dispatches them across a crate
//! boundary.
#![allow(async_fn_in_trait)]
#![deny(missing_docs)]
use std::fmt::Debug;

use whichever::dispatchable;

/// A short description of something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Description(pub &'static str);

/// A flat shape.
#[dispatchable]
pub trait Shape: Debug {
    /// Returns the area.
    fn area(&self) -> u64;

    /// Returns the kind of shape; the default is generic.
    fn name(&self) -> &'static str {
        "shape"
    }

    /// Returns whether both shapes have the same dimensions; two different
    /// kinds of shape never do.
    #[dispatch(mismatch = false)]
    fn congruent(&self, other: &Self) -> bool
    where
        Self: Sized;

    /// Returns this shape scaled by `factor`.
    fn scaled(&self, factor: u64) -> Self
    where
        Self: Sized;

    /// Returns a description. The type is named through `crate::` on
    /// purpose: the path must survive the move into the enum's crate.
    fn describe(&self) -> crate::Description {
        crate::Description("a shape")
    }
}

/// A key-value store with an error type of its own.
#[dispatchable]
pub trait Storage {
    /// The error of this store.
    type Error;

    /// Returns the value stored under `key`.
    fn load(&self, key: &str) -> Result<u32, Self::Error>;

    /// Writes pending changes out.
    async fn flush(&mut self) -> Result<(), Self::Error>;
}

/// A serialisation format.
pub trait Format {
    /// The values this format carries.
    type Value;
}

/// Encodes the values of one format.
#[dispatchable]
pub trait Encoder<F: Format> {
    /// What encoding produces.
    type Output;

    /// Encodes one value.
    fn encode(&self, value: &F::Value) -> Self::Output;

    /// Encodes every value, in order.
    fn encode_all(&self, values: &[F::Value]) -> Vec<Self::Output> {
        values.iter().map(|value| self.encode(value)).collect()
    }
}

/// A peripheral device.
#[dispatchable]
pub trait Device: Debug + Sized {
    /// Returns the identifier.
    fn id(&self) -> &u32;

    /// Returns a copy with another identifier.
    fn with_id(&self, id: u32) -> Self;

    /// Returns the kind of device.
    fn kind(&self) -> &'static str {
        "device"
    }

    /// Prepares the device; nothing to do by default.
    async fn connect(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// Applies `f` to the identifier.
    fn apply<F: Fn(u32) -> u32>(&self, f: F) -> u32 {
        f(*self.id())
    }

    /// Returns the known kinds; a dispatch enum keeps this default.
    fn kinds() -> &'static [&'static str] {
        &["device"]
    }
}

/// A container that lends out a view of itself; the view's type is a
/// generic associated type, which the dispatching enum declares.
#[dispatchable]
pub trait Lend {
    /// What a borrow yields.
    type Item<'a>: Debug
    where
        Self: 'a;

    /// Borrows the item.
    fn lend(&self) -> Self::Item<'_>;

    /// Returns how many items there are.
    fn count(&self) -> usize;
}

/// A trait whose items are under this crate's features, which the enum's
/// crate does not have.
#[dispatchable]
pub trait Gated {
    /// Always there.
    fn plain(&self) -> u32;
    /// There under `extra`, a default feature.
    #[cfg(feature = "extra")]
    fn extra(&self) -> u32;
    /// There under `more`, which is off.
    #[cfg(feature = "more")]
    fn more(&self) -> u32;
}

/// The one implementor of `Gated`.
pub struct Gate(pub u32);

impl Gated for Gate {
    fn plain(&self) -> u32 {
        self.0
    }
    #[cfg(feature = "extra")]
    fn extra(&self) -> u32 {
        self.0 + 1
    }
    #[cfg(feature = "more")]
    fn more(&self) -> u32 {
        self.0 + 2
    }
}

/// A trait with methods under `more`, a feature of this crate alone that is
/// off unless a build turns it on: `smoke-enums` marks them in a partial
/// block without a `#[cfg]`, and builds with the feature on and off.
#[dispatchable]
pub trait Tiered {
    /// Always there.
    fn base(&self) -> u32;
    /// There under `more`, with a default.
    #[cfg(feature = "more")]
    fn bonus(&self) -> u32 {
        0
    }
    /// There under `more`.
    #[cfg(feature = "more")]
    fn rank(&self) -> u32;
    /// There under `more`.
    #[cfg(feature = "more")]
    fn level(&self) -> u32;
}

/// Whether this crate is built with `more`, and `Tiered` has the methods
/// under it.
pub const MORE: bool = cfg!(feature = "more");

/// Returns what `value` answers for the methods of `Tiered` under `more`,
/// `bonus`, `rank` and `level` in that order, in a build that has them.
pub fn tiers<T: Tiered>(value: &T) -> Option<[u32; 3]> {
    #[cfg(feature = "more")]
    let answers = Some([value.bonus(), value.rank(), value.level()]);
    #[cfg(not(feature = "more"))]
    let answers = {
        let _ = value;
        None
    };
    answers
}

impl Tiered for Gate {
    fn base(&self) -> u32 {
        self.0
    }
    #[cfg(feature = "more")]
    fn bonus(&self) -> u32 {
        10
    }
    #[cfg(feature = "more")]
    fn rank(&self) -> u32 {
        20
    }
    #[cfg(feature = "more")]
    fn level(&self) -> u32 {
        30
    }
}

impl Tiered for u32 {
    fn base(&self) -> u32 {
        *self
    }
    #[cfg(feature = "more")]
    fn bonus(&self) -> u32 {
        11
    }
    #[cfg(feature = "more")]
    fn rank(&self) -> u32 {
        21
    }
    #[cfg(feature = "more")]
    fn level(&self) -> u32 {
        31
    }
}

/// A trait that gains a provided method, `audit`, under the feature `audit`
/// of this crate alone, as a trait gains one in a new release: a block of
/// `smoke-forward` that does not account for it fails to build with the
/// feature on.
#[dispatchable]
pub trait Ledger {
    /// Returns the balance.
    fn balance(&self) -> u32;
    /// Closes the books; nothing to do by default.
    fn close(&self) -> u32 {
        0
    }
    /// There under `audit`: audits the books; nothing to do by default.
    #[cfg(feature = "audit")]
    fn audit(&self) -> u32 {
        0
    }
}

/// Whether this crate is built with `audit`, and `Ledger` has `audit`.
pub const AUDIT: bool = cfg!(feature = "audit");

/// Returns what `value` answers for `audit`, in a build that has it.
pub fn audited<T: Ledger>(value: &T) -> Option<u32> {
    #[cfg(feature = "audit")]
    let answer = Some(value.audit());
    #[cfg(not(feature = "audit"))]
    let answer = {
        let _ = value;
        None
    };
    answer
}

/// The one implementor of `Ledger`.
pub struct Book(pub u32);

impl Ledger for Book {
    fn balance(&self) -> u32 {
        self.0
    }
    fn close(&self) -> u32 {
        1
    }
    #[cfg(feature = "audit")]
    fn audit(&self) -> u32 {
        2
    }
}

/// There under `pinned`: a trait whose provided method takes `self:
/// Pin<Box<Self>>`, a receiver no arm is written for. A block of
/// `smoke-forward` that forwards it fails to build with one sentence that
/// names the method and the receiver, though both are this crate's tokens.
#[cfg(feature = "pinned")]
#[dispatchable]
pub trait Account {
    /// Returns the balance.
    fn balance(&self) -> u32;
    /// Settles the account for good; nothing to do by default.
    fn settle(self: std::pin::Pin<Box<Self>>) -> u32 {
        0
    }
}

#[cfg(feature = "pinned")]
impl Account for Book {
    fn balance(&self) -> u32 {
        self.0
    }
}

/// There under `merged`: a trait whose required method takes an argument
/// that mentions `Self` where no arm can match it. A block of
/// `smoke-forward` over it fails to build with one sentence that names the
/// method, the argument and the block, though the method is this crate's.
#[cfg(feature = "merged")]
#[dispatchable]
pub trait Merge {
    /// Returns the balance, with the other's when there is one.
    fn merge(&self, other: Option<&Self>) -> u32;
}

#[cfg(feature = "merged")]
impl Merge for Book {
    fn merge(&self, other: Option<&Self>) -> u32 {
        self.0 + other.map_or(0, |other| other.0)
    }
}

/// An enum with no attribute at all, which `smoke-enums` restates and
/// forwards a trait of its own over.
pub enum Either<L, R> {
    /// The left one.
    Left(L),
    /// The right one.
    Right(R),
}

/// A struct with no attribute at all, which `smoke-enums` restates listing
/// only the field its impl forwards to.
pub struct Labelled<S> {
    /// What is labelled.
    pub shape: S,
    /// The label, which the restatement leaves out.
    pub label: &'static str,
}
