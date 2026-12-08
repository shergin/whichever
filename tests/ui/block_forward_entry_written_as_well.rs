//! An entry of `forward(..)` for a method the block writes says two things
//! of one method, so it is one sentence on the entry.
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

#[whichever::dispatch(forward(name, get))]
impl Store for Retrying {
    fn get(&self) -> u32 {
        self.inner.get() + 100
    }
}

fn main() {}
