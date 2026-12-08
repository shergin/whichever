//! A method taking `self: Arc<Self>` cannot be forwarded through a struct
//! whose field holds its payload plainly: there is no `Arc` to clone, and
//! making one would allocate on every call.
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
struct Wrapper(Base);

fn main() {}
