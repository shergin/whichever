//! `clone` without `deref` on a struct's `Arc` field is one sentence on the
//! word; the field is read as if `deref` were there, as the sentence says
//! to write, so the method that takes `self: Arc<Self>` is forwarded and a
//! call of it gives no error of its own.
use std::sync::Arc;

#[whichever::dispatchable]
trait Service {
    fn name(&self) -> &'static str;
    fn spawn(self: Arc<Self>) -> u32;
}

struct Base;

impl Service for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn spawn(self: Arc<Self>) -> u32 {
        1
    }
}

#[whichever::dispatch(Service)]
struct Wrapper {
    #[dispatch(clone)]
    inner: Arc<Base>,
}

fn main() {
    let wrapper = Arc::new(Wrapper {
        inner: Arc::new(Base),
    });
    let _ = wrapper.name();
    let _ = wrapper.spawn();
}
