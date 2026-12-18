//! `call = name(a, b)` writes the call of every forwarding arm in full. The
//! operations' `forward` takes the operands alone, so each forwarding arm
//! of `Op::forward` is `inner.forward(operands)`, and the sources' arms,
//! the method's own, read the two parameters the call leaves out. A named
//! list keeps its body for the rest; a call names its parameters in any
//! order, one of them twice, or none at all; and on a struct a `Self` the
//! call names is matched beside the receiver while one it leaves out is
//! not looked at.
pub struct Add;
pub struct Mul;

impl Add {
    pub fn forward(&self, operands: &[f32]) -> f32 {
        operands.iter().sum()
    }
    pub fn triple(&self, first: u32, second: u32, third: u32) -> u32 {
        first + second + third
    }
    pub fn arity(&self) -> usize {
        2
    }
}

impl Mul {
    pub fn forward(&self, operands: &[f32]) -> f32 {
        operands.iter().product()
    }
    pub fn triple(&self, first: u32, second: u32, third: u32) -> u32 {
        first * second * third
    }
    pub fn arity(&self) -> usize {
        2
    }
}

#[whichever::dispatch]
pub enum Op {
    Add(Add),
    Mul(Mul),
    Parameter(usize),
    Input(usize),
}

#[whichever::dispatch]
impl Op {
    #[dispatch(*, call = forward(operands))]
    pub fn forward(&self, operands: &[f32], parameters: &[f32], inputs: &[f32]) -> f32 {
        match self {
            Self::Parameter(slot) => parameters[*slot],
            Self::Input(slot) => inputs[*slot],
        }
    }

    #[dispatch(Add, Mul, call = forward(operands))]
    pub fn evaluate(&self, operands: &[f32], inputs: &[f32]) -> f32 {
        match self {
            Self::Input(slot) => inputs[*slot],
            _ => 0.0,
        }
    }

    #[dispatch(Add, Mul, call = triple(right, left, left))]
    pub fn reordered(&self, left: u32, right: u32) -> u32 {
        left + right
    }

    #[dispatch(*, call = arity())]
    pub fn inputs_taken(&self, source_arity: usize) -> usize {
        match self {
            Self::Parameter(_) | Self::Input(_) => source_arity,
        }
    }
}

pub struct Level(pub u64);

impl Level {
    pub fn max_with(&self, other: &Self) -> Self {
        Level(self.0.max(other.0))
    }
}

#[whichever::dispatch]
pub struct Gauge(Level);

#[whichever::dispatch]
impl Gauge {
    #[dispatch(*, call = max_with(other))]
    pub fn max_with(&self, other: &Self, _ignored: &Self) -> Level;
}

fn main() {}
