//! A method taking `self: Arc<Self>` is handed a clone of the payload's own
//! `Arc`, so it is forwarded only to a variant that dereferences one and
//! says `clone`. Every other holder is one sentence on its payload: an
//! `Arc` dereferenced without the mark, another pointer dereferenced, an
//! `Arc` held without `deref`, and a plain payload. `Cloned` is right and
//! gives nothing.
use std::sync::Arc;

#[whichever::dispatchable]
trait Service {
    fn spawn(self: Arc<Self>) -> u32;
}

struct First;
struct Second;
struct Third;
struct Fourth;
struct Fifth;

impl Service for First {
    fn spawn(self: Arc<Self>) -> u32 {
        1
    }
}

impl Service for Second {
    fn spawn(self: Arc<Self>) -> u32 {
        2
    }
}

impl Service for Third {
    fn spawn(self: Arc<Self>) -> u32 {
        3
    }
}

impl Service for Fourth {
    fn spawn(self: Arc<Self>) -> u32 {
        4
    }
}

impl Service for Fifth {
    fn spawn(self: Arc<Self>) -> u32 {
        5
    }
}

#[whichever::dispatch(Service)]
enum Kind {
    #[dispatch(deref)]
    Unmarked(Arc<First>),
    #[dispatch(deref)]
    Boxed(Box<Second>),
    Held(Arc<Third>),
    Plain(Fourth),
    #[dispatch(deref, clone)]
    Cloned(Arc<Fifth>),
}

fn main() {}
