//! A method with no parameter written as a plain identifier has nothing a
//! call written in full can name.
pub struct Add;

impl Add {
    pub fn forward(&self, operand: u32) -> u32 {
        operand
    }
}

#[whichever::dispatch]
pub enum Op {
    Add(Add),
}

#[whichever::dispatch]
impl Op {
    #[dispatch(*, call = forward(operand))]
    pub fn m(&self) -> u32;
}

fn main() {}
