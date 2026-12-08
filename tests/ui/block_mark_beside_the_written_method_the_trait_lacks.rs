//! A name the trait does not have, written in full and marked: the mark is
//! the sentence of a mark for no method, and the written method is rustc's
//! E0407. The mark is not also reported for standing beside the method.
#[whichever::dispatchable]
trait Store {
    fn get(&self) -> u32;
}

struct Disk;

impl Store for Disk {
    fn get(&self) -> u32 {
        1
    }
}

#[whichever::dispatch]
enum Any {
    Disk(Disk),
}

#[whichever::dispatch]
impl Store for Any {
    fn purge_all(&self) -> u32 {
        1
    }

    #[dispatch(default)]
    fn purge_all(&self) -> u32;
}

fn main() {}
