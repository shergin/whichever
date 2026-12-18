//! The sentence about a body that is more than its `match self` spells the
//! mark to move it under with the call written in full, list and all.
pub struct Add;

impl Add {
    pub fn forward(&self, operands: &[u32]) -> u32 {
        operands.iter().sum()
    }
}

#[whichever::dispatch]
pub enum Op {
    Add(Add),
    Input,
}

#[whichever::dispatch]
impl Op {
    #[dispatch(*, call = forward(operands))]
    pub fn forward(&self, operands: &[u32], slots: &[u32]) -> u32 {
        let first = slots[0];
        match self {
            Self::Input => first,
        }
    }
}

fn main() {}
