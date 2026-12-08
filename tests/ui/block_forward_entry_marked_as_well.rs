//! An entry of `forward(..)` for a method the block marks says two things
//! of one method, so it is one sentence on the entry.
#[whichever::dispatchable]
pub trait Store {
    fn name(&self) -> String;
    fn rotate(&self) -> u32 {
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

#[whichever::dispatch(forward(name, rotate))]
impl Store for Retrying {
    #[dispatch(default)]
    fn rotate(&self) -> u32;
}

fn main() {}
