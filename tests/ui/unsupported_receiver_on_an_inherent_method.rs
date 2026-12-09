//! An inherent method whose receiver no arm can be written for is given a
//! body, and one that has a body for the variants it does not name leaves
//! every variant to it.
use std::pin::Pin;

struct Base;

impl Base {
    fn pinned(self: Pin<Box<Self>>) -> u32 {
        1
    }
}

#[whichever::dispatch]
enum Kind {
    Base(Base),
}

#[whichever::dispatch]
impl Kind {
    #[dispatch(*)]
    fn pinned(self: Pin<Box<Self>>) -> u32;

    #[dispatch(Base, call = pinned)]
    fn pinned_or_zero(self: Pin<Box<Self>>) -> u32 {
        0
    }
}

fn main() {}
