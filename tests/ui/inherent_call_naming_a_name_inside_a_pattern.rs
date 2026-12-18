//! A name a parameter's pattern binds is no parameter's name: the call
//! hands on a parameter whole, and one written as a pattern has no name of
//! its own.
pub struct Scale;

impl Scale {
    pub fn forward(&self, scale: f32) -> f32 {
        scale
    }
}

#[whichever::dispatch]
pub enum Op {
    Scale(Scale),
}

#[whichever::dispatch]
impl Op {
    #[dispatch(*, call = forward(scale))]
    pub fn forward(&self, operands: &[f32], (scale, bias): (f32, f32)) -> f32;
}

fn main() {}
