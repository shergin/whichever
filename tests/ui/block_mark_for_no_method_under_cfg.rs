//! A mark is read in the build it is in. A trait method under a `#[cfg]`
//! that does not hold is not in this build, so a mark for it without the
//! same `#[cfg]` applies to nothing; under that `#[cfg]` the mark is in no
//! build that lacks the method. A mark on a stale name is reported where
//! its own `#[cfg]` holds. `#[cfg(all())]` stands for a `cfg` that holds
//! in this build and `#[cfg(any())]` for one that does not.
#[whichever::dispatchable]
trait Store {
    fn get(&self) -> u32;
    #[cfg(any())]
    fn compact(&self) -> u32 {
        0
    }
    #[cfg(any())]
    fn vacuum(&self) -> u32 {
        0
    }
}

struct Disk;

impl Store for Disk {
    fn get(&self) -> u32 {
        1
    }
}

#[whichever::dispatch]
enum Any {
    Disk(Disk),
}

#[whichever::dispatch]
impl Store for Any {
    #[dispatch(default)]
    fn compact(&self) -> u32;

    #[cfg(any())]
    #[dispatch(default)]
    fn vacuum(&self) -> u32;

    #[cfg(all())]
    #[dispatch(*)]
    fn purge(&self) -> u32;

    #[cfg(any())]
    #[dispatch(*)]
    fn rename(&self) -> u32;
}

fn main() {}
