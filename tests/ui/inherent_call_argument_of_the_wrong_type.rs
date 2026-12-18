//! rustc judges the call written in full, and its error lands on the
//! argument where the mark names it.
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
    #[dispatch(*, call = forward(slot))]
    pub fn forward(&self, operands: &[u32], slot: usize) -> u32 {
        match self {
            Self::Input => operands[slot],
        }
    }
}

fn main() {}
