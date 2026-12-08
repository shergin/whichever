//! A `forward(..)` block that neither writes, marks nor lists a provided
//! method whose receiver is not forwarded: the method is left to the
//! trait's default beside the sentence about it, so the block gets that
//! one sentence and not a second about the receiver.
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

#[whichever::dispatch(forward(label))]
impl Task for Logged {}

fn main() {}
