//! A method the block lists in `forward(..)` is asked for by its name
//! there, so when it cannot be forwarded the sentence is on that name, in
//! one crate as well as across crates, where the trait's tokens are the
//! other crate's.
use std::rc::Rc;

#[whichever::dispatchable]
pub trait Task {
    fn label(&self) -> &'static str;
    fn spawn(self: Rc<Self>) -> bool {
        false
    }
}

pub struct Job;

impl Task for Job {
    fn label(&self) -> &'static str {
        "job"
    }
}

#[whichever::dispatch]
pub struct Logged {
    inner: Job,
}

#[whichever::dispatch(forward(label, spawn))]
impl Task for Logged {}

fn main() {}
