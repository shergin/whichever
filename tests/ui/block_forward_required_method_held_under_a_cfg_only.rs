//! With `forward(..)` a block forwards what the list names and what it
//! marks. In the builds an item of the block under a `#[cfg]` leaves, a
//! method the list does not name is left to the trait's default, and a
//! required method has none: that is one sentence on the conditional item,
//! under the complement of its `#[cfg]`. `#[cfg(any())]` holds in no build,
//! so its complement is this one; `#[cfg(all())]` holds in every build, so
//! its complement is none and says nothing. Listed, the required method is
//! forwarded where the item is not, and a provided one unlisted is left to
//! its default: neither says anything.
#[whichever::dispatchable]
pub trait Store {
    fn get(&self) -> u32;
    fn put(&self) -> u32;
    fn take(&self) -> u32;
    fn peek(&self) -> u32;
    fn size(&self) -> u32 {
        0
    }
}

pub struct Disk;

impl Store for Disk {
    fn get(&self) -> u32 {
        1
    }
    fn put(&self) -> u32 {
        2
    }
    fn take(&self) -> u32 {
        3
    }
    fn peek(&self) -> u32 {
        4
    }
}

#[whichever::dispatch]
pub struct Retrying {
    inner: Disk,
}

#[whichever::dispatch(forward(take))]
impl Store for Retrying {
    // Required, under a `#[cfg]` that never holds, and unlisted.
    #[cfg(any())]
    fn get(&self) -> u32 {
        10
    }

    // Required, under a `#[cfg]` that always holds, and unlisted.
    #[cfg(all())]
    fn put(&self) -> u32 {
        20
    }

    // Required, under a `#[cfg]` that never holds, and listed.
    #[cfg(any())]
    fn take(&self) -> u32 {
        30
    }

    // Required, marked under a `#[cfg]` that never holds, and unlisted.
    #[cfg(any())]
    #[dispatch(*)]
    fn peek(&self) -> u32;

    // Provided, under a `#[cfg]` that never holds, and unlisted.
    #[cfg(any())]
    fn size(&self) -> u32 {
        50
    }
}

fn main() {
    let retrying = Retrying { inner: Disk };
    let _ = (
        retrying.get(),
        retrying.put(),
        retrying.take(),
        retrying.peek(),
        retrying.size(),
    );
}
