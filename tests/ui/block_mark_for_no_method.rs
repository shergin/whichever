//! A mark on a name the trait does not have applies to nothing, so it is
//! one sentence on the method's name, in the block's order, and the impl is
//! written without it: a default mark, a forwarding mark without a body, a
//! list of variants with a body, and `*` over the enum's own arms.
#[whichever::dispatchable]
trait Store {
    fn get(&self) -> u32;
    fn size(&self) -> u32 {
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
    #[dispatch(default)]
    fn purge(&self) -> u32;

    #[dispatch(*)]
    fn flush(&self) -> u32;

    #[dispatch(Disk)]
    fn rename(&self) -> u32 {
        2
    }

    #[dispatch(*)]
    fn compact(&self) -> u32 {
        match self {
            Self::Empty(_) => 3,
        }
    }
}

fn main() {}
