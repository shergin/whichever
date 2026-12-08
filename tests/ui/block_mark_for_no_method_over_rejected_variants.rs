//! A block over an enum whose every variant is rejected still reports a
//! mark on a name the trait does not have, beside the variants' sentences.
#[whichever::dispatchable]
pub trait Grow {
    fn grow(&self, by: u64) -> u64;
}

pub struct Square(pub u64);

impl Grow for Square {
    fn grow(&self, by: u64) -> u64 {
        self.0 + by
    }
}

#[whichever::dispatch]
pub enum Shape {
    #[cfg(any())]
    Square(Square),
    Nothing,
}

#[whichever::dispatch]
impl Grow for Shape {
    #[dispatch(default)]
    fn shrink(&self, by: u64) -> u64;
}

fn main() {}
