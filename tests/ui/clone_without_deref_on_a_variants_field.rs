//! `clone` on the field of a variant with named fields goes with `deref`
//! there as well.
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
    Shared {
        #[dispatch(clone)]
        inner: Arc<Base>,
        label: &'static str,
    },
}

fn main() {}
