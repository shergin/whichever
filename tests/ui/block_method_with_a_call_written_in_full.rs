//! A trait method has the trait's signature on both sides, so there is
//! nothing for a call's list to leave out; `call` stays refused.
#[whichever::dispatchable]
trait Priced {
    fn price(&self, count: u32) -> u32;
}

struct Book(u32);

impl Priced for Book {
    fn price(&self, count: u32) -> u32 {
        self.0 * count
    }
}

#[whichever::dispatch]
enum Item {
    Book(Book),
    Gift,
}

#[whichever::dispatch]
impl Priced for Item {
    #[dispatch(Book, call = price(count))]
    fn price(&self, count: u32) -> u32 {
        count
    }
}

fn main() {}
