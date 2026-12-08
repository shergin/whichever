//! `forward(..)` speaks of a partial impl block, so on a struct's own
//! attribute, which forwards every method, it is one sentence on the
//! keyword, and the impl is written without it.
#[whichever::dispatchable]
pub trait Store {
    fn name(&self) -> String;
}

pub struct Disk;

impl Store for Disk {
    fn name(&self) -> String {
        "disk".to_owned()
    }
}

#[whichever::dispatch(Store, forward(name))]
pub struct Retrying {
    inner: Disk,
}

fn main() {
    let _ = Retrying { inner: Disk }.name();
}
