//! A `#[cfg]` on a trait item is decided where the trait is: the carrier is
//! written once per combination of the predicates, and the generated item
//! exists exactly when the trait's does.

#[whichever::dispatchable]
pub trait Counted {
    #[cfg(test)]
    const PRESENT: u32;
    #[cfg(not(test))]
    const ABSENT: u32;
    fn plain(&self) -> u32;
    #[cfg(test)]
    fn present(&self) -> u32;
    #[cfg(not(test))]
    fn absent(&self) -> u32;
}

pub struct One;

impl Counted for One {
    const PRESENT: u32 = 7;
    fn plain(&self) -> u32 {
        1
    }
    fn present(&self) -> u32 {
        2
    }
}

#[whichever::dispatch(Counted)]
pub enum Any {
    One(One),
}

#[test]
fn the_items_that_exist_are_forwarded() {
    let any = Any::One(One);
    assert_eq!((any.plain(), any.present(), Any::PRESENT), (1, 2, 7));
}

// Seven distinct predicates, the most a trait's items may carry, write 128
// definitions of the carrier macro. The trait still compiles, and the enum
// dispatches the methods this build has. Some of the predicates hold on a
// usual 64-bit host and some do not, so both kinds of method are in play.
#[whichever::dispatchable]
pub trait Wide {
    fn plain(&self) -> u32;
    #[cfg(unix)]
    fn on_unix(&self) -> u32;
    #[cfg(not(unix))]
    fn off_unix(&self) -> u32;
    #[cfg(debug_assertions)]
    fn debug(&self) -> u32;
    #[cfg(target_pointer_width = "64")]
    fn pointers_are_64_bits(&self) -> u32;
    #[cfg(target_endian = "big")]
    fn big_endian(&self) -> u32;
    #[cfg(panic = "unwind")]
    fn unwinds(&self) -> u32;
    #[cfg(target_has_atomic = "64")]
    fn atomics_are_64_bits(&self) -> u32;
}

pub struct First;

impl Wide for First {
    fn plain(&self) -> u32 {
        0
    }
    #[cfg(unix)]
    fn on_unix(&self) -> u32 {
        1
    }
    #[cfg(not(unix))]
    fn off_unix(&self) -> u32 {
        2
    }
    #[cfg(debug_assertions)]
    fn debug(&self) -> u32 {
        3
    }
    #[cfg(target_pointer_width = "64")]
    fn pointers_are_64_bits(&self) -> u32 {
        4
    }
    #[cfg(target_endian = "big")]
    fn big_endian(&self) -> u32 {
        5
    }
    #[cfg(panic = "unwind")]
    fn unwinds(&self) -> u32 {
        6
    }
    #[cfg(target_has_atomic = "64")]
    fn atomics_are_64_bits(&self) -> u32 {
        7
    }
}

pub struct Second;

impl Wide for Second {
    fn plain(&self) -> u32 {
        10
    }
    #[cfg(unix)]
    fn on_unix(&self) -> u32 {
        11
    }
    #[cfg(not(unix))]
    fn off_unix(&self) -> u32 {
        12
    }
    #[cfg(debug_assertions)]
    fn debug(&self) -> u32 {
        13
    }
    #[cfg(target_pointer_width = "64")]
    fn pointers_are_64_bits(&self) -> u32 {
        14
    }
    #[cfg(target_endian = "big")]
    fn big_endian(&self) -> u32 {
        15
    }
    #[cfg(panic = "unwind")]
    fn unwinds(&self) -> u32 {
        16
    }
    #[cfg(target_has_atomic = "64")]
    fn atomics_are_64_bits(&self) -> u32 {
        17
    }
}

#[whichever::dispatch(Wide)]
pub enum Both {
    First(First),
    Second(Second),
}

#[test]
fn seven_predicates_compile_and_dispatch() {
    let (first, second) = (Both::First(First), Both::Second(Second));
    assert_eq!((first.plain(), second.plain()), (0, 10));
    #[cfg(unix)]
    assert_eq!((first.on_unix(), second.on_unix()), (1, 11));
    #[cfg(not(unix))]
    assert_eq!((first.off_unix(), second.off_unix()), (2, 12));
    #[cfg(debug_assertions)]
    assert_eq!((first.debug(), second.debug()), (3, 13));
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        (first.pointers_are_64_bits(), second.pointers_are_64_bits()),
        (4, 14)
    );
    #[cfg(target_endian = "big")]
    assert_eq!((first.big_endian(), second.big_endian()), (5, 15));
    #[cfg(panic = "unwind")]
    assert_eq!((first.unwinds(), second.unwinds()), (6, 16));
    #[cfg(target_has_atomic = "64")]
    assert_eq!(
        (first.atomics_are_64_bits(), second.atomics_are_64_bits()),
        (7, 17)
    );
}
