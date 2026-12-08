//! A method taking `self: Rc<Self>` over a variant that dereferences an
//! `Arc` and says `clone`: the pointer handed over has to be the kind the
//! receiver names, and an `Arc` is no `Rc`.
use std::rc::Rc;
use std::sync::Arc;

#[whichever::dispatchable]
trait Service {
    fn spawn(self: Rc<Self>) -> u32;
}

struct Base;

impl Service for Base {
    fn spawn(self: Rc<Self>) -> u32 {
        1
    }
}

#[whichever::dispatch(Service)]
enum Kind {
    #[dispatch(deref, clone)]
    Shared(Arc<Base>),
}

fn main() {}
