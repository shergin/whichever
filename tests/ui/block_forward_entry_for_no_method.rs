//! An entry of `forward(..)` that names no method of the trait, and is no
//! typo of one, has nothing to forward.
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

#[whichever::dispatch]
pub struct Retrying {
    inner: Disk,
}

#[whichever::dispatch(forward(name, wipe))]
impl Store for Retrying {}

fn main() {}
