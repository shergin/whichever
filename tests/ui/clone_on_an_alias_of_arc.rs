//! The pointer's kind is read from the name its type ends in, so an alias
//! of `Arc` is not one, and `clone` on it is refused with the way to spell
//! it.
use std::sync::Arc;

type Shared<T> = Arc<T>;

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
    #[dispatch(deref, clone)]
    inner: Shared<Base>,
}

fn main() {}
