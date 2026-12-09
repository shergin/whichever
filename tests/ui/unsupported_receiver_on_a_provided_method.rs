//! A provided method whose receiver no arm can be written for: the
//! sentence names the method and the receiver, since the receiver's tokens
//! may be another crate's, and offers the trait's default in a partial
//! impl block.
use std::pin::Pin;

#[whichever::dispatchable]
trait Service {
    fn label(&self) -> u32;
    fn pinned(self: Pin<Box<Self>>) -> u32 {
        0
    }
}

struct Base;

impl Service for Base {
    fn label(&self) -> u32 {
        1
    }
}

#[whichever::dispatch(Service)]
struct Wrapper(Base);

fn main() {}
