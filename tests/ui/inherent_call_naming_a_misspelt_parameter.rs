//! A call written in full names the method's parameters; a name one edit
//! away from one of them is told the name it is closest to.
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
    #[dispatch(*, call = forward(operand))]
    pub fn misspelt(&self, operands: &[u32], slots: &[u32]) -> u32;
}

fn main() {}
