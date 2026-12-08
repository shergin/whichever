//! A method written in full without a `#[cfg]` is the block's in every
//! build, so a mark of its name applies to nothing. Each mark is one
//! sentence on its method's name, and the impl is written with the method
//! the block writes: a default mark, a forwarding mark without a body, and
//! a list of variants with a body.
#[whichever::dispatchable]
trait Store {
    fn get(&self) -> u32;
    fn purge_all(&self) -> u32 {
        0
    }
    fn flush(&self) -> u32 {
        0
    }
    fn rename(&self) -> u32 {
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
    Empty(Disk),
}

#[whichever::dispatch]
impl Store for Any {
    fn purge_all(&self) -> u32 {
        1
    }

    #[dispatch(default)]
    fn purge_all(&self) -> u32;

    fn flush(&self) -> u32 {
        2
    }

    #[dispatch(*)]
    fn flush(&self) -> u32;

    #[dispatch(Disk)]
    fn rename(&self) -> u32 {
        3
    }

    fn rename(&self) -> u32 {
        4
    }
}

fn main() {}
