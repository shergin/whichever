//! A name in a call written in full that is close to no parameter is told
//! every parameter the method takes.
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
    #[dispatch(*, call = forward(inputs))]
    pub fn far(&self, operands: &[u32], slots: &[u32]) -> u32;
}

fn main() {}
