//! `clone` on a variant's field that dereferences a reference: a reference
//! is no `Rc` or `Arc`, and the mark is refused on the field.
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
    Borrowed {
        #[dispatch(deref, clone)]
        inner: &'static Base,
        label: &'static str,
    },
}

fn main() {}
