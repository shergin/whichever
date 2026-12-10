//! The carrier macro is written once per combination of the trait items'
//! distinct `#[cfg]` predicates, so an eighth one is reported.
#[whichever::dispatchable]
pub trait Wide {
    #[cfg(unix)]
    fn a(&self);
    #[cfg(windows)]
    fn b(&self);
    #[cfg(test)]
    fn c(&self);
    #[cfg(debug_assertions)]
    fn d(&self);
    #[cfg(target_pointer_width = "64")]
    fn e(&self);
    #[cfg(target_endian = "little")]
    fn f(&self);
    #[cfg(panic = "unwind")]
    fn g(&self);
    #[cfg(target_has_atomic = "64")]
    fn h(&self);
}

fn main() {}
