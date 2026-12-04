//! A public impl cannot take an associated type from a private type. The
//! attribute writes `type Item = <Inner as Store>::Item;` for the struct
//! and `<Memory as Store>::Item` for the enum, and rustc refuses each with
//! E0446, since `Inner` and `Memory` are private and the trait and the
//! subjects are `pub`. A macro cannot see a type's visibility, so the error
//! is rustc's; the way around is to write the type, with an override or
//! in a partial impl block.
#[whichever::dispatchable]
pub trait Store {
    type Item;
    fn first(&self) -> Self::Item;
}

pub(crate) struct Memory;

impl Store for Memory {
    type Item = u32;
    fn first(&self) -> u32 {
        1
    }
}

#[whichever::dispatch(Store)]
pub(crate) enum Inner {
    Memory(Memory),
}

#[whichever::dispatch(Store)]
pub struct Handle {
    inner: Inner,
}

#[allow(private_interfaces)]
#[whichever::dispatch(Store)]
pub enum Any {
    Memory(Memory),
}

fn main() {}
