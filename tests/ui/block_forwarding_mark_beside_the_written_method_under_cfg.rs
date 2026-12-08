//! A mark that forwards, under the `#[cfg]` a written method of its name is
//! under, writes the forwarded method next to the block's. The two are
//! rustc's E0201 in exactly the builds that have both, so the macros add no
//! sentence of their own.
#[whichever::dispatchable]
trait Store {
    fn get(&self) -> u32;
    fn purge_all(&self) -> u32 {
        0
    }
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
    #[cfg(all())]
    fn purge_all(&self) -> u32 {
        1
    }

    #[cfg(all())]
    #[dispatch(*)]
    fn purge_all(&self) -> u32;
}

fn main() {}
