//! A block that lists the methods it forwards as they are, `forward(..)`,
//! accounts for every method of the trait. A decorator that wraps `get`,
//! leaves `rotate` to the trait's default and forwards `name` says nothing
//! of `audit`, which the trait gained later: that is one sentence on
//! `forward`, and the impl is written, forwarding `audit` as it is.
#[whichever::dispatchable]
pub trait Store {
    fn name(&self) -> String;
    fn get(&self, key: &str) -> u32;
    fn rotate(&self) -> u32 {
        0
    }
    fn audit(&self) -> u32 {
        0
    }
}

pub struct Disk;

impl Store for Disk {
    fn name(&self) -> String {
        "disk".to_owned()
    }
    fn get(&self, key: &str) -> u32 {
        key.len() as u32
    }
}

#[whichever::dispatch]
pub struct Retrying {
    inner: Disk,
}

#[whichever::dispatch(forward(name))]
impl Store for Retrying {
    fn get(&self, key: &str) -> u32 {
        self.inner.get(key) + 100
    }

    #[dispatch(default)]
    fn rotate(&self) -> u32;
}

fn main() {
    let retrying = Retrying { inner: Disk };
    let _ = (retrying.name(), retrying.get("k"), retrying.audit());
}
