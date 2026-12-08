//! A method the block lists in `forward(..)` that the payload cannot take
//! is refused as the subject's attribute refuses it, on the payload, in a
//! sentence that names the method; a receiver no arm is written for is on
//! the entry, `block_forward_entry_with_a_receiver_not_forwarded`.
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
