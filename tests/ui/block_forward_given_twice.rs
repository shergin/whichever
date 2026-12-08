//! `forward(..)` is one list; given twice in one attribute it is the
//! sentence of any option given twice.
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

#[whichever::dispatch(forward(name), forward(get))]
impl Store for Retrying {}

fn main() {}
