//! A call written in full hands on parameters by name and computes
//! nothing; a method written without a mark computes the value and passes
//! it to the marked one.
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
    #[dispatch(*, call = forward(&slots[1..]))]
    pub fn forward(&self, slots: &[u32]) -> u32;
}

fn main() {}
