//! A mark on a name a typo away from a method of the trait names the
//! method it probably meant: one edit away, or two between names of five
//! letters or more.
#[whichever::dispatchable]
trait Store {
    fn get(&self) -> u32;
    fn purge_all(&self) -> u32 {
        0
    }
    fn flush(&self) -> u32 {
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
    #[dispatch(default)]
    fn purge_al(&self) -> u32;

    #[dispatch(*)]
    fn flsh(&self) -> u32;

    #[dispatch(Disk)]
    fn purg_al(&self) -> u32 {
        2
    }
}

fn main() {}
