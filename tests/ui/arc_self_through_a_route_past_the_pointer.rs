//! A variant that holds the `Arc` a method taking `self: Arc<Self>` needs,
//! but whose route goes on past it to a field: what would be handed over
//! is the pointer whole, so the target is reached with `deref` alone.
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

struct Holder {
    inner: Base,
}

#[whichever::dispatch(Service)]
enum Kind {
    #[dispatch(via = *.inner)]
    Through(Arc<Holder>),
}

fn main() {}
