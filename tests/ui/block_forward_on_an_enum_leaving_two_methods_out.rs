//! An enum's block with `forward(..)` accounts for every method of the
//! trait as a struct's does: the two it leaves out are one sentence on
//! `forward`, and a method without a receiver counts like any other.
#[whichever::dispatchable]
pub trait Store {
    fn get(&self) -> u32;
    fn label(&self) -> &'static str {
        "store"
    }
    fn kinds() -> u32 {
        1
    }
}

pub struct Disk;

impl Store for Disk {
    fn get(&self) -> u32 {
        1
    }
}

pub struct Memory;

impl Store for Memory {
    fn get(&self) -> u32 {
        2
    }
}

#[whichever::dispatch]
pub enum Any {
    Disk(Disk),
    Memory(Memory),
}

#[whichever::dispatch(forward(get))]
impl Store for Any {}

fn main() {}
