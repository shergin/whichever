//! A method taking `self: Rc<Self>` over a variant that dereferences an
//! `Rc` and does not say `clone`: the sentence names the mark that would
//! forward it.
use std::rc::Rc;

#[whichever::dispatchable]
trait Consume {
    fn consume(self: Rc<Self>) -> u32;
}

struct A;

impl Consume for A {
    fn consume(self: Rc<Self>) -> u32 {
        1
    }
}

#[whichever::dispatch(Consume)]
enum Kind {
    #[dispatch(deref)]
    A(Rc<A>),
}

fn main() {}
