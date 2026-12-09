//! A marked method with a body in a partial impl block, whose argument
//! mentions `Self` where no arm can match it: the way out is the body's,
//! which can handle every variant, though the trait gives the method a
//! default.
#[whichever::dispatchable]
pub trait Merge {
    fn size(&self) -> u32;
    fn merge(&self, other: Option<&Self>) -> u32 {
        self.size() + other.map_or(0, Merge::size)
    }
}

pub struct A(pub u32);
pub struct B(pub u32);

impl Merge for A {
    fn size(&self) -> u32 {
        self.0
    }
}

impl Merge for B {
    fn size(&self) -> u32 {
        self.0
    }
}

#[whichever::dispatch]
pub enum Kind {
    A(A),
    B(B),
}

#[whichever::dispatch(forward(size))]
impl Merge for Kind {
    #[dispatch(A)]
    fn merge(&self, other: Option<&Self>) -> u32 {
        self.size() + other.map_or(0, Merge::size)
    }
}

fn main() {}
