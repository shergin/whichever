//! Over a restatement the trait is the list the restatement gives, so an
//! entry of `forward(..)` for a method it does not list has nothing to
//! forward, and the way out is to list the method there.
pub mod real {
    pub trait Thing {
        fn first(&self) -> u32;
        fn second(&self) -> u32 {
            0
        }
    }
}

#[whichever::dispatchable(remote = real::Thing)]
trait Thing {
    fn first(&self) -> u32;
}

pub struct One;

impl real::Thing for One {
    fn first(&self) -> u32 {
        1
    }
}

#[whichever::dispatch]
pub enum Any {
    One(One),
}

#[whichever::dispatch(forward(first, second))]
impl Thing for Any {}

fn main() {}
