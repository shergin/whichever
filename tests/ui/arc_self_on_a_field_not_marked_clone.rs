//! A struct's field that dereferences an `Arc` but does not say `clone`:
//! handing the method a clone of the `Arc` is a reference count a call,
//! which is never done unasked, and the sentence names the mark.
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
    #[dispatch(deref)]
    inner: Arc<Base>,
}

fn main() {}
