//! A field names a trait as the struct's attribute spells it; a name a
//! typo away from one the attribute names, and no field names, is asked
//! about, and the impl is written for the field that was meant, so the
//! sentence stands alone: no error on the bare field, which does not
//! implement the trait, and none at the call.
#[whichever::dispatchable]
trait YoutubeUrlAlg {
    fn throttle(&self) -> u32;
}

#[whichever::dispatchable]
trait Managed {
    fn manage(&self) -> u32;
}

struct Youtube;

impl YoutubeUrlAlg for Youtube {
    fn throttle(&self) -> u32 {
        1
    }
}

struct Manager;

impl Managed for Manager {
    fn manage(&self) -> u32 {
        2
    }
}

#[whichever::dispatch(YoutubeUrlAlg)]
#[whichever::dispatch(Managed)]
struct Env {
    #[dispatch(YoutubeUrAlg)]
    youtube: Youtube,
    #[dispatch]
    manager: Manager,
}

fn used(env: &Env) -> u32 {
    env.throttle() + env.manage()
}

fn main() {}
