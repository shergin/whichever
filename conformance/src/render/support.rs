//! The support module every shard holds: the types and the executor the
//! cells share.

/// The source of a shard's `support` module.
pub const SOURCE: &str = r#"//! What every cell of the shard shares.

use core::cell::Cell;
use core::future::Future;
use core::task::{Context, Poll, Waker};

std::thread_local! {
    /// What the last call of a method answering `()` noted: the number its
    /// answer would have been made from, which the law reads back.
    static NOTE: Cell<u64> = const { Cell::new(0) };
    /// How many times a wrapper's mutable getter has lent since the law
    /// last asked: what it does besides lending, which a route to the
    /// field in its place would skip.
    static LENT_MUT: Cell<u64> = const { Cell::new(0) };
    /// What the last code that read an inherent method's `spare` kept: the
    /// method's own arm or body, or a payload's method the call hands it
    /// to.
    static KEPT: Cell<u64> = const { Cell::new(0) };
}

/// Keeps the `spare` a method was handed, so that the law sees which code
/// read it.
pub fn keep(spare: u64) {
    KEPT.with(|kept| kept.set(spare));
}

/// Returns the `spare` last kept, and forgets it.
pub fn take_kept() -> u64 {
    KEPT.with(|kept| kept.replace(0))
}

/// Counts a loan of a wrapper's mutable getter.
pub fn lend_mut() {
    LENT_MUT.with(|count| count.set(count.get() + 1));
}

/// Returns how many times a mutable getter has lent, and forgets it.
pub fn take_lent_mut() -> u64 {
    LENT_MUT.with(|count| count.replace(0))
}

/// Notes what a method answering `()` was called on and with, so that a
/// dropped call or a wrong argument shows in the law.
pub fn note(value: u64) {
    NOTE.with(|note| note.set(value));
}

/// Returns what the last call noted, and forgets it.
pub fn take_note() -> u64 {
    NOTE.with(|note| note.replace(0))
}

/// What an inherent method of a payload answers: a forwarding that calls it
/// instead of the trait's method shows in the law.
pub const POISON: u64 = 999_999_999;

/// The place a poisoned reference points at.
pub static POISON_PLACE: u64 = POISON;

/// The place a mismatched reference points at.
pub static MISMATCH: u64 = 424_242;

/// The low end of the range a tuple const is fixed at on the enum.
pub const LOW: u8 = 1;

/// The high end of the range a tuple const is fixed at on the enum.
pub const HIGH: u8 = 9;

/// The argument of the method under test, named by a `crate::` path where
/// the trait lives away from the subject.
pub type Count = u64;

/// What a generic trait is dispatched at.
pub trait Format {
    /// The value the method under test takes.
    type Value;
    /// A value generic over a type, which a projection names with
    /// arguments of its own.
    type Pair<T>;
}

/// The format every generic trait is dispatched at.
pub struct Json;

impl Format for Json {
    type Value = u64;
    type Pair<T> = u64;
}

/// What `into = support::Sink` converts the enum into: the slot of the
/// payload it came from, and its state.
#[derive(Debug, PartialEq, Eq)]
pub struct Sink(pub u64, pub u64);

/// The error a payload answers with.
#[derive(Debug, PartialEq, Eq)]
pub struct Fault(pub u64);

/// A module whose `Result` takes one argument, as `std::io` does.
pub mod fallible {
    /// A result whose error is a `Fault`.
    pub type Result<T> = core::result::Result<T, super::Fault>;
}

/// What every payload's own associated type converts into, the type the
/// enum overrides an associated type with.
#[derive(Debug, PartialEq, Eq)]
pub struct Wide {
    /// The slot of the payload whose value it was.
    pub slot: u64,
    /// The value.
    pub value: u64,
}

impl Wide {
    /// The mismatch of a method returning the overridden type.
    pub const MISMATCH: Wide = Wide {
        slot: 9,
        value: 424_242,
    };
}

/// The associated type of `P0`.
#[derive(Debug, PartialEq, Eq)]
pub struct Narrow0(pub u64);

/// The associated type of `P1`.
#[derive(Debug, PartialEq, Eq)]
pub struct Narrow1(pub u64);

impl From<Narrow0> for Wide {
    fn from(narrow: Narrow0) -> Wide {
        Wide {
            slot: 0,
            value: narrow.0,
        }
    }
}

impl From<Narrow1> for Wide {
    fn from(narrow: Narrow1) -> Wide {
        Wide {
            slot: 1,
            value: narrow.0,
        }
    }
}

/// The associated type of `P2`.
#[derive(Debug, PartialEq, Eq)]
pub struct Narrow2(pub u64);

impl From<Narrow2> for Wide {
    fn from(narrow: Narrow2) -> Wide {
        Wide {
            slot: 2,
            value: narrow.0,
        }
    }
}

/// What `P0`'s generic associated type is: a loan of its state.
pub struct Loan0<'a>(pub &'a u64);

/// What `P1`'s generic associated type is.
pub struct Loan1<'a>(pub &'a u64);

/// What `P2`'s generic associated type is.
pub struct Loan2<'a>(pub &'a u64);

/// What a partial block declares the enum's generic associated type as,
/// which every payload's loan converts into: the slot of the payload and
/// the place it lent.
#[derive(Debug, PartialEq, Eq)]
pub struct View<'a> {
    /// The slot of the payload whose loan it was.
    pub slot: u64,
    /// The place lent.
    pub value: &'a u64,
}

impl View<'static> {
    /// The mismatch of a method returning the declared type.
    pub const MISMATCH: View<'static> = View {
        slot: 9,
        value: &424_242,
    };
}

impl<'a> From<Loan0<'a>> for View<'a> {
    fn from(loan: Loan0<'a>) -> View<'a> {
        View {
            slot: 0,
            value: loan.0,
        }
    }
}

impl<'a> From<Loan1<'a>> for View<'a> {
    fn from(loan: Loan1<'a>) -> View<'a> {
        View {
            slot: 1,
            value: loan.0,
        }
    }
}

impl<'a> From<Loan2<'a>> for View<'a> {
    fn from(loan: Loan2<'a>) -> View<'a> {
        View {
            slot: 2,
            value: loan.0,
        }
    }
}

/// Leaks a value, so that code with no place of its own, a default body,
/// a mismatch or a block's body, can lend it for any lifetime.
pub fn leak<T>(value: T) -> &'static mut T {
    Box::leak(Box::new(value))
}

/// A type parameter no argument fixes.
pub trait Weight {
    /// What the answer counts it as.
    const VALUE: u64;
}

/// The weight the law calls with.
pub struct Three;

impl Weight for Three {
    const VALUE: u64 = 3;
}

/// What a function lift counts a value as.
pub trait Counted {
    /// Returns the count.
    fn count(&self) -> u64;
}

impl Counted for u64 {
    fn count(&self) -> u64 {
        *self
    }
}

/// A lift taking its value by reference.
pub fn by_ref<T: Counted>(value: &T) -> u64 {
    value.count() * 2
}

/// A lift taking its value by value.
pub fn by_value<T: Counted>(value: T) -> u64 {
    value.count() * 3
}

/// Polls a future to completion; the cells' futures never wait. The
/// future is boxed rather than pinned with `pin!`, whose expansion holds
/// syntax `syn` does not read, so that `cargo expand` output parses.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}
"#;
