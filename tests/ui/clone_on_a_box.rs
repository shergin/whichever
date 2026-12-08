//! `clone` on a variant that dereferences a `Box`: there is no shared
//! pointer to hand a clone of, and the mark is refused where it is written.
use std::sync::Arc;

#[whichever::dispatchable]
trait Service {
    fn spawn(self: Arc<Self>) -> u32;
}

struct Base;

impl Service for Base {
    fn spawn(self: Arc<Self>) -> u32 {
        1
    }
}

#[whichever::dispatch(Service)]
enum Kind {
    #[dispatch(deref, clone)]
    Boxed(Box<Base>),
}

fn main() {}
