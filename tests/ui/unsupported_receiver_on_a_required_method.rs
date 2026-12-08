//! A required method whose receiver no arm can be written for has no
//! default to leave it to: the way out is to write it in a partial impl
//! block.
use std::pin::Pin;

#[whichever::dispatchable]
trait Service {
    fn pinned(self: Pin<Box<Self>>) -> u32;
}

struct Base;

impl Service for Base {
    fn pinned(self: Pin<Box<Self>>) -> u32 {
        1
    }
}

#[whichever::dispatch(Service)]
enum Kind {
    Base(Base),
}

fn main() {}
