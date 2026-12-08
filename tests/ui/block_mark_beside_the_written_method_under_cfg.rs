//! A method written under a `#[cfg]` leaves the other builds to a mark,
//! which is the form the mark is for. A mark is reported when the written
//! method leaves it no build: beside a method written without a `#[cfg]`,
//! where the mark's own `#[cfg]` holds, and as `#[dispatch(default)]` under
//! the very `#[cfg]` the method is written under, spelled the same.
//! `#[cfg(all())]` stands for a `cfg` that holds in this build and
//! `#[cfg(any())]` for one that does not.
#[whichever::dispatchable]
trait Store {
    fn get(&self) -> u32;
    fn wipe(&self) -> u32;
    fn purge_all(&self) -> u32 {
        0
    }
    fn flush(&self) -> u32 {
        0
    }
    fn rename(&self) -> u32 {
        0
    }
    fn compact(&self) -> u32 {
        0
    }
    fn vacuum(&self) -> u32 {
        0
    }
}

struct Disk;

impl Store for Disk {
    fn get(&self) -> u32 {
        1
    }
    fn wipe(&self) -> u32 {
        1
    }
}

#[whichever::dispatch]
enum Any {
    Disk(Disk),
}

#[whichever::dispatch]
impl Store for Any {
    // Written in every build, marked where the `cfg` holds: reported.
    fn purge_all(&self) -> u32 {
        1
    }

    #[cfg(all())]
    #[dispatch(*)]
    fn purge_all(&self) -> u32;

    // Written in every build, marked where the `cfg` does not hold: the
    // mark is in no build, so nothing is said.
    fn flush(&self) -> u32 {
        2
    }

    #[cfg(any())]
    #[dispatch(*)]
    fn flush(&self) -> u32;

    // Written and left to the default under the same `cfg`, which holds:
    // reported.
    #[cfg(all())]
    fn rename(&self) -> u32 {
        3
    }

    #[cfg(all())]
    #[dispatch(default)]
    fn rename(&self) -> u32;

    // The same under a `cfg` that does not hold: the mark is in no build.
    #[cfg(any())]
    fn compact(&self) -> u32 {
        4
    }

    #[cfg(any())]
    #[dispatch(default)]
    fn compact(&self) -> u32;

    // Written where the `cfg` does not hold and marked without one: the
    // mark takes this build, as the documented form has it.
    #[cfg(any())]
    fn vacuum(&self) -> u32 {
        5
    }

    #[dispatch(default)]
    fn vacuum(&self) -> u32;

    // A required method, which has no default, written and left to the
    // default under the same `cfg`, which holds: reported as `rename` is,
    // and the mark is not followed, so nothing asks for a default.
    #[cfg(all())]
    fn wipe(&self) -> u32 {
        6
    }

    #[cfg(all())]
    #[dispatch(default)]
    fn wipe(&self) -> u32;
}

fn main() {}
