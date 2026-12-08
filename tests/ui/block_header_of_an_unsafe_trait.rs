//! A sentence that spells the partial impl block to write spells it as an
//! `unsafe impl` for an `unsafe trait`, which rustc takes no other impl of.
pub struct Buffered<S>(pub S);

/// A trait whose every item needs a partial impl block.
///
/// # Safety
///
/// Nothing to uphold; the trait is `unsafe` to show that the block is.
#[whichever::dispatchable]
pub unsafe trait Lend {
    type Item<'a>
    where
        Self: 'a;
    fn presets() -> Vec<u32>;
    fn get(&self) -> u32;
    fn buffered(self) -> Buffered<Self>
    where
        Self: Sized,
    {
        Buffered(self)
    }
}

pub struct A;

unsafe impl Lend for A {
    type Item<'a> = &'a u32;
    fn presets() -> Vec<u32> {
        vec![1]
    }
    fn get(&self) -> u32 {
        1
    }
}

#[whichever::dispatch(Lend)]
pub enum Kind {
    A(A),
}

fn main() {}
