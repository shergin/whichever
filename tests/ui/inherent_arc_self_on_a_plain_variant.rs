//! An inherent method taking `self: Arc<Self>` over a plain variant: the
//! way out is the inherent path's, a body.
use std::sync::Arc;

struct Base;

impl Base {
    fn spawn(self: Arc<Self>) -> u32 {
        1
    }
}

#[whichever::dispatch]
enum Kind {
    #[dispatch(deref, clone)]
    Shared(Arc<Base>),
    Plain(Base),
}

#[whichever::dispatch]
impl Kind {
    #[dispatch(*)]
    fn spawn(self: Arc<Self>) -> u32;
}

fn main() {}
