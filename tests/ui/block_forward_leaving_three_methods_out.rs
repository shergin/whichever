//! A block with `forward(..)` that accounts for none of three methods, the
//! way an upgrade of the trait's crate can add several at once, has one
//! sentence on `forward` naming all of them in the trait's order.
#[whichever::dispatchable]
pub trait Store {
    fn get(&self, key: &str) -> u32;
    fn audit(&self) -> u32 {
        0
    }
    fn compact(&self) -> u32 {
        0
    }
    fn rotate(&self) -> u32 {
        0
    }
}

pub struct Disk;

impl Store for Disk {
    fn get(&self, key: &str) -> u32 {
        key.len() as u32
    }
}

#[whichever::dispatch]
pub struct Retrying {
    inner: Disk,
}

#[whichever::dispatch(forward())]
impl Store for Retrying {
    fn get(&self, key: &str) -> u32 {
        self.inner.get(key) + 100
    }
}

fn main() {}
