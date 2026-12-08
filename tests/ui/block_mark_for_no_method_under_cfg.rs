//! A mark is read in the build it is in. A trait method under a `#[cfg]`
//! that does not hold is not in this build, and the carrier names it as
//! one the build leaves out, so a mark for it without a `#[cfg]`, of any
//! kind, is right and is passed over: it applies in the builds that have
//! the method. A mark on a name the trait has in no build is reported
//! where its own `#[cfg]` holds, and is not where it does not; one near a
//! method the trait has in another build names that method.
//! `#[cfg(all())]` stands for a `cfg` that holds in this build and
//! `#[cfg(any())]` for one that does not.
#[whichever::dispatchable]
trait Store {
    fn get(&self) -> u32;
    #[cfg(any())]
    fn compact(&self) -> u32 {
        0
    }
    #[cfg(any())]
    fn vacuum(&self) -> u32;
    #[cfg(any())]
    fn sync(&self) -> u32;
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

    #[dispatch(*)]
    fn vacuum(&self) -> u32;

    #[dispatch(Disk)]
    fn sync(&self) -> u32 {
        2
    }

    #[cfg(all())]
    #[dispatch(*)]
    fn purge(&self) -> u32;

    #[cfg(any())]
    #[dispatch(*)]
    fn rename(&self) -> u32;

    #[dispatch(default)]
    fn compactt(&self) -> u32;
}

fn main() {}
