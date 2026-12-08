//! An entry of `forward(..)` a typo away from a method of the trait names
//! the method. The method itself is then not accounted for, which is the
//! sentence on `forward`.
#[whichever::dispatchable]
pub trait Store {
    fn name(&self) -> String;
    fn audit(&self) -> u32 {
        0
    }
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

#[whichever::dispatch(forward(name, adit))]
impl Store for Retrying {}

fn main() {}
