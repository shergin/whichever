//! A provided method with an argument that mentions `Self` where no arm can
//! match it: the sentence names the method and the argument, and offers
//! the trait's default in a partial impl block named by its header.
#[whichever::dispatchable]
trait Merge {
    fn size(&self) -> u32;
    fn merge(&self, other: Option<&Self>) -> u32 {
        self.size() + other.map_or(0, Merge::size)
    }
}

struct A(u32);
struct B(u32);

impl Merge for A {
    fn size(&self) -> u32 {
        self.0
    }
}

impl Merge for B {
    fn size(&self) -> u32 {
        self.0
    }
}

#[whichever::dispatch(Merge)]
enum Kind {
    A(A),
    B(B),
}

fn main() {}
