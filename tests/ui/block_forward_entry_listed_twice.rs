//! An entry of `forward(..)` given twice is one sentence on the second.
#[whichever::dispatchable]
pub trait Store {
    fn name(&self) -> String;
    fn get(&self) -> u32;
}

pub struct Disk;

impl Store for Disk {
    fn name(&self) -> String {
        "disk".to_owned()
    }
    fn get(&self) -> u32 {
        1
    }
}

#[whichever::dispatch]
pub struct Retrying {
    inner: Disk,
}

#[whichever::dispatch(forward(name, get, name))]
impl Store for Retrying {}

fn main() {}
