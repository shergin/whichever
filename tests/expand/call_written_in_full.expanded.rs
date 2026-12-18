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
pub enum Op {
    Add(Add),
    Mul(Mul),
    Parameter(usize),
    Input(usize),
}
#[automatically_derived]
impl ::core::convert::From<Add> for Op {
    #[inline]
    fn from(__value: Add) -> Self {
        Self::Add(__value)
    }
}
#[automatically_derived]
impl ::core::convert::From<Mul> for Op {
    #[inline]
    fn from(__value: Mul) -> Self {
        Self::Mul(__value)
    }
}
#[doc(hidden)]
#[allow(unused_imports)]
pub(crate) use __whichever_dispatch_Op_5641ddd32640093a_36_1 as Op;
impl Op {
    pub fn forward(&self, operands: &[f32], parameters: &[f32], inputs: &[f32]) -> f32 {
        match self {
            Self::Add(__inner) => __inner.forward(operands),
            Self::Mul(__inner) => __inner.forward(operands),
            Self::Parameter(slot) => parameters[*slot],
            Self::Input(slot) => inputs[*slot],
        }
    }
    pub fn evaluate(&self, operands: &[f32], inputs: &[f32]) -> f32 {
        match self {
            Self::Add(__inner) => __inner.forward(operands),
            Self::Mul(__inner) => __inner.forward(operands),
            _ => {
                match self {
                    Self::Input(slot) => inputs[*slot],
                    _ => 0.0,
                }
            }
        }
    }
    pub fn reordered(&self, left: u32, right: u32) -> u32 {
        match self {
            Self::Add(__inner) => __inner.triple(right, left, left),
            Self::Mul(__inner) => __inner.triple(right, left, left),
            _ => left + right,
        }
    }
    pub fn inputs_taken(&self, source_arity: usize) -> usize {
        match self {
            Self::Add(__inner) => __inner.arity(),
            Self::Mul(__inner) => __inner.arity(),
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
pub struct Gauge(Level);
#[doc(hidden)]
#[allow(unused_imports)]
pub(crate) use __whichever_dispatch_Gauge_875da7427403952d_83_1 as Gauge;
impl Gauge {
    pub fn max_with(&self, other: &Self, _ignored: &Self) -> Level {
        match (self, other) {
            (Self(__inner), Self(__same0)) => __inner.max_with(__same0),
        }
    }
}
fn main() {}
