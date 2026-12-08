//! `clone` said twice on one variant.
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
    #[dispatch(deref, clone, clone)]
    Shared(Arc<Base>),
}

fn main() {}
