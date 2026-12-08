//! A struct's block, like an enum's, reports a mark beside a method it
//! writes in full in every build: the written method stands, and the mark
//! applies to nothing.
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
    fn purge_all(&self) -> &'static str {
        "kept"
    }

    #[dispatch(default)]
    fn purge_all(&self) -> &'static str;
}

fn main() {}
