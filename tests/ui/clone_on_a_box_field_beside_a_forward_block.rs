//! `clone` on a struct's `Box` field is one sentence on the word, and the
//! struct and its partial impl block are otherwise as they would be: the
//! block's `forward(..)` list and its `#[dispatch(default)]` mark give no
//! error of their own.
use std::sync::Arc;

#[whichever::dispatchable]
pub trait Service {
    fn name(&self) -> &'static str;
    fn spawn(self: Arc<Self>) -> u32 {
        0
    }
}

pub struct Base;

impl Service for Base {
    fn name(&self) -> &'static str {
        "base"
    }
}

#[whichever::dispatch]
pub struct Wrapper {
    #[dispatch(deref, clone)]
    inner: Box<Base>,
}

#[whichever::dispatch(forward(name))]
impl Service for Wrapper {
    #[dispatch(default)]
    fn spawn(self: Arc<Self>) -> u32;
}

fn main() {
    let wrapper = Wrapper {
        inner: Box::new(Base),
    };
    let _ = wrapper.name();
}
