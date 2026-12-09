//! `clone` on a struct's field goes with `deref`: the pointer it lets the
//! method be handed a clone of is the one `deref` goes through.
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
struct Wrapper {
    #[dispatch(clone)]
    inner: Arc<Base>,
}

fn main() {}
