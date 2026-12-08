//! A read-only wrapper whose mark names a method the trait renamed: the
//! mark applies to nothing, so the wrapper would pass the renamed method on
//! where it meant to refuse it, and the mark is one sentence instead.
#[whichever::dispatchable]
pub trait Store {
    fn name(&self) -> String;
    fn purge_all(&self) -> &'static str {
        "refused"
    }
}

pub struct Disk;

impl Store for Disk {
    fn name(&self) -> String {
        "disk".to_owned()
    }
    fn purge_all(&self) -> &'static str {
        "purged"
    }
}

#[whichever::dispatch]
pub struct ReadOnly {
    inner: Disk,
}

#[whichever::dispatch]
impl Store for ReadOnly {
    #[dispatch(default)]
    fn purge(&self) -> &'static str;
}

fn main() {}
