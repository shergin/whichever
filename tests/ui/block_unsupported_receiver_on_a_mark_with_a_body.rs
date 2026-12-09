//! A marked method with a body in a partial impl block, whose receiver no
//! arm can be written for: the way out is the body's, which can handle
//! every variant, and not the trait's default, which the method has.
use std::pin::Pin;

#[whichever::dispatchable]
pub trait Service {
    fn label(&self) -> u32;
    fn pinned(self: Pin<Box<Self>>) -> u32 {
        0
    }
}

pub struct Base;
pub struct Other;

impl Service for Base {
    fn label(&self) -> u32 {
        1
    }
}

impl Service for Other {
    fn label(&self) -> u32 {
        2
    }
}

#[whichever::dispatch]
pub enum Kind {
    Base(Base),
    Other(Other),
}

#[whichever::dispatch(forward(label))]
impl Service for Kind {
    #[dispatch(Base)]
    fn pinned(self: Pin<Box<Self>>) -> u32 {
        3
    }
}

fn main() {}
