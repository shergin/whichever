//! Over a restatement the trait is the list the restatement gives: a
//! method it does not list is left to the trait's default without a mark,
//! and a mark that forwards it needs it listed. A typo of a listed method
//! names the method.
pub mod real {
    pub trait Thing {
        fn first(&self) -> u32;
        fn second(&self) -> u32 {
            0
        }
        fn third(&self) -> u32 {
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

#[whichever::dispatch]
impl Thing for Any {
    #[dispatch(default)]
    fn second(&self) -> u32;

    #[dispatch(*)]
    fn third(&self) -> u32;

    #[dispatch(*)]
    fn frist(&self) -> u32;
}

fn main() {}
