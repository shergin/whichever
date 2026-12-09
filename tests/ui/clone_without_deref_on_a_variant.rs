//! `clone` speaks of the pointer `deref` reaches the target through, so a
//! variant that says `clone` says `deref` too.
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
    #[dispatch(clone)]
    Shared(Arc<Base>),
}

fn main() {}
