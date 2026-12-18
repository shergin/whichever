//! Beside a variant's own error, the parameters a call written in full
//! leaves out draw no lint: the arm that keeps the `match` exhaustive reads
//! them, so the error stands alone.
pub struct Add;

impl Add {
    pub fn forward(&self, operands: &[u32]) -> u32 {
        operands.iter().sum()
    }
}

#[whichever::dispatch]
pub enum Op {
    Add(Add),
    Pair(Add, Add),
}

#[whichever::dispatch]
impl Op {
    #[dispatch(*, call = forward(operands))]
    pub fn forward(&self, operands: &[u32], slots: &[u32], (scale, bias): (u32, u32)) -> u32;
}

fn main() {}
