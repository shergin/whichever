//! A method listed in `forward(..)` whose receiver no arm can be written
//! for: the sentence is on the entry that asks for it, and names the
//! method and the receiver.
use std::pin::Pin;

#[whichever::dispatchable]
pub trait Task {
    fn label(&self) -> &'static str;
    fn pinned(self: Pin<Box<Self>>) -> bool {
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

#[whichever::dispatch(forward(label, pinned))]
impl Task for Logged {}

fn main() {}
