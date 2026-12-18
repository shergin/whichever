//! The receiver is the call's own; the list is what the call is handed
//! after it.
pub struct Add;

impl Add {
    pub fn forward(&self, operands: &[u32]) -> u32 {
        operands.iter().sum()
    }
}

#[whichever::dispatch]
pub enum Op {
    Add(Add),
}

#[whichever::dispatch]
impl Op {
    #[dispatch(*, call = forward(self, operands))]
    pub fn forward(&self, operands: &[u32]) -> u32;
}

fn main() {}
