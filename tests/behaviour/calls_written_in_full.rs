//! `call = name(a, b)` writes the call of every forwarding arm in full: the
//! parameters it names are handed on, in its order, and the ones it leaves
//! out are the method's own, read by the arms the method writes itself
//! under `*` or by its body for the rest. The motivating shape is topos's
//! `Op::forward`, over local stand-in types: the operations take the
//! operands alone, and the sources answer from two more parameters. Each
//! case is checked against a hand-written twin or a known answer.
//!
//! The module denies `unused_variables`: a parameter the call leaves out
//! and an arm reads draws no lint, and neither does one read only by an
//! arm under a `#[cfg]` that holds.
#![deny(unused_variables)]

/// An operation whose `forward` takes the operands alone.
pub struct Add;

/// Another, reached through a `Box` in one variant.
pub struct Mul;

impl Add {
    pub fn forward(&self, operands: &[f32]) -> f32 {
        operands.iter().sum()
    }

    pub fn arity(&self) -> usize {
        2
    }

    pub fn scaled<T: Into<f32>>(&self, by: T) -> f32 {
        by.into() * 2.0
    }

    /// Reads the whole enum it sits in, which it is handed as it is.
    pub fn depth(&self, whole: &Op) -> usize {
        match whole {
            Op::Add(_) => 1,
            _ => 0,
        }
    }
}

impl Mul {
    pub fn forward(&self, operands: &[f32]) -> f32 {
        operands.iter().product()
    }

    pub fn arity(&self) -> usize {
        2
    }

    pub fn scaled<T: Into<f32>>(&self, by: T) -> f32 {
        by.into() * 3.0
    }

    pub fn depth(&self, whole: &Op) -> usize {
        match whole {
            Op::Boxed(_) => 2,
            _ => 0,
        }
    }
}

#[whichever::dispatch]
pub enum Op {
    Add(Add),
    #[dispatch(deref)]
    Boxed(Box<Mul>),
    /// A source, answered from the run's parameter slots.
    Parameter(usize),
    /// A source, answered from the run's input slots.
    Input(usize),
    Constant(f32),
    /// A variant no build has; its payload has no methods at all.
    #[cfg(any())]
    Never(std::convert::Infallible),
}

#[whichever::dispatch]
impl Op {
    /// The engine's call per node: the operations are handed the operands,
    /// and the sources read the two slots the call leaves out.
    #[dispatch(*, call = forward(operands))]
    pub fn forward(&self, operands: &[f32], parameters: &[f32], inputs: &[f32]) -> f32 {
        match self {
            Self::Parameter(slot) => parameters[*slot],
            Self::Input(slot) => inputs[*slot],
            Self::Constant(value) => *value,
        }
    }

    /// A named list keeps a body for the rest, which reads what the call
    /// leaves out.
    #[dispatch(Add, Boxed, call = forward(operands))]
    pub fn evaluate(&self, operands: &[f32], inputs: &[f32]) -> f32 {
        match self {
            Self::Input(slot) => inputs[*slot],
            _ => f32::NAN,
        }
    }

    /// A method under another name that hands on nothing.
    #[dispatch(*, call = arity())]
    pub fn inputs_taken(&self, source_arity: usize) -> usize {
        match self {
            Self::Parameter(_) | Self::Input(_) | Self::Constant(_) => source_arity,
        }
    }

    /// A parameter the call leaves out may be written as a pattern.
    #[dispatch(*, call = forward(operands))]
    pub fn affine(&self, operands: &[f32], (scale, bias): (f32, f32)) -> f32 {
        match self {
            Self::Parameter(slot) | Self::Input(slot) => *slot as f32 * scale + bias,
            Self::Constant(value) => value * scale + bias,
        }
    }

    /// A generic method's call spells its generic argument as before.
    #[dispatch(*, call = scaled(by))]
    pub fn scaled<T: Into<f32>>(&self, by: T, fallback: f32) -> f32 {
        match self {
            Self::Parameter(_) | Self::Input(_) | Self::Constant(_) => fallback,
        }
    }

    /// An enum's `Self` argument is handed on as it is.
    #[dispatch(*, call = depth(whole))]
    pub fn depth(&self, whole: &Self, leaf: usize) -> usize {
        match self {
            Self::Parameter(_) | Self::Input(_) | Self::Constant(_) => leaf,
        }
    }

    /// An arm of the method's own under a `#[cfg]` that holds reads the
    /// parameter the call leaves out.
    #[dispatch(*, call = forward(operands))]
    pub fn conditional(&self, operands: &[f32], constant_bias: f32) -> f32 {
        match self {
            Self::Parameter(slot) | Self::Input(slot) => *slot as f32,
            #[cfg(test)]
            Self::Constant(value) => value + constant_bias,
        }
    }
}

/// The hand's `forward`: the `match` topos writes.
fn forward_by_hand(op: &Op, operands: &[f32], parameters: &[f32], inputs: &[f32]) -> f32 {
    match op {
        Op::Add(inner) => inner.forward(operands),
        Op::Boxed(inner) => inner.forward(operands),
        Op::Parameter(slot) => parameters[*slot],
        Op::Input(slot) => inputs[*slot],
        Op::Constant(value) => *value,
    }
}

fn ops() -> Vec<Op> {
    vec![
        Op::Add(Add),
        Op::Boxed(Box::new(Mul)),
        Op::Parameter(1),
        Op::Input(0),
        Op::Constant(0.5),
    ]
}

#[test]
fn operations_are_handed_the_operands_and_sources_read_the_slots() {
    let (operands, parameters, inputs) = ([2.0, 3.0, 4.0], [10.0, 20.0], [7.0]);
    for op in ops() {
        assert_eq!(
            op.forward(&operands, &parameters, &inputs),
            forward_by_hand(&op, &operands, &parameters, &inputs)
        );
    }
    assert_eq!(Op::Add(Add).forward(&operands, &[], &[]), 9.0);
    assert_eq!(Op::Boxed(Box::new(Mul)).forward(&operands, &[], &[]), 24.0);
    assert_eq!(Op::Parameter(1).forward(&[], &parameters, &inputs), 20.0);
}

#[test]
fn a_named_list_forwards_its_variants_and_the_body_answers_the_rest() {
    let (operands, inputs) = ([2.0, 3.0], [7.0]);
    assert_eq!(Op::Add(Add).evaluate(&operands, &inputs), 5.0);
    assert_eq!(Op::Boxed(Box::new(Mul)).evaluate(&operands, &inputs), 6.0);
    assert_eq!(Op::Input(0).evaluate(&operands, &inputs), 7.0);
    assert!(Op::Constant(1.0).evaluate(&operands, &inputs).is_nan());
}

#[test]
fn an_empty_list_hands_on_nothing() {
    let taken: Vec<usize> = ops().iter().map(|op| op.inputs_taken(0)).collect();
    assert_eq!(taken, [2, 2, 0, 0, 0]);
}

#[test]
fn a_parameter_written_as_a_pattern_is_the_methods_own() {
    let operands = [2.0, 3.0];
    assert_eq!(Op::Add(Add).affine(&operands, (10.0, 1.0)), 5.0);
    assert_eq!(Op::Input(2).affine(&operands, (10.0, 1.0)), 21.0);
    assert_eq!(Op::Constant(0.5).affine(&operands, (10.0, 1.0)), 6.0);
}

#[test]
fn a_generic_method_hands_on_its_generic_parameter() {
    assert_eq!(Op::Add(Add).scaled(2u8, -1.0), 4.0);
    assert_eq!(Op::Boxed(Box::new(Mul)).scaled(2.0f32, -1.0), 6.0);
    assert_eq!(Op::Constant(0.0).scaled(2u16, -1.0), -1.0);
}

#[test]
fn an_enums_self_argument_is_handed_on_as_it_is() {
    let add = Op::Add(Add);
    let boxed = Op::Boxed(Box::new(Mul));
    assert_eq!(add.depth(&add, 9), 1);
    assert_eq!(add.depth(&boxed, 9), 0, "the payload reads the other value");
    assert_eq!(boxed.depth(&boxed, 9), 2);
    assert_eq!(Op::Input(0).depth(&add, 9), 9);
}

#[test]
fn an_arm_under_a_cfg_that_holds_reads_what_the_call_leaves_out() {
    assert_eq!(Op::Add(Add).conditional(&[1.0, 2.0], 100.0), 3.0);
    assert_eq!(Op::Constant(1.0).conditional(&[], 100.0), 101.0);
    assert_eq!(Op::Input(4).conditional(&[], 100.0), 4.0);
}

/// Another name, another order and a repeat.
pub struct Triple;

impl Triple {
    pub fn triple(&self, first: u32, second: u32, third: u32) -> (u32, u32, u32) {
        (first, second, third)
    }
}

#[whichever::dispatch]
pub enum Tuples {
    Triple(Triple),
    Fixed,
}

#[whichever::dispatch]
impl Tuples {
    #[dispatch(*, call = triple(right, left, left))]
    pub fn reordered(&self, left: u32, right: u32) -> (u32, u32, u32) {
        match self {
            Self::Fixed => (left, right, 0),
        }
    }
}

#[test]
fn a_call_hands_on_in_its_own_order_and_repeats() {
    assert_eq!(Tuples::Triple(Triple).reordered(1, 2), (2, 1, 1));
    assert_eq!(Tuples::Fixed.reordered(1, 2), (1, 2, 0));
}

/// A payload reached through a route of the method's own.
pub struct Holder(pub Add);

impl Holder {
    pub fn get(&self) -> &Add {
        &self.0
    }
}

#[whichever::dispatch]
pub enum Held {
    First(Holder),
    Second(Holder),
}

#[whichever::dispatch]
impl Held {
    /// `with` and `via` stand beside the list; the tuple the call leaves
    /// out is a pattern that binds nothing.
    #[dispatch(*, via = .get(), call = forward(operands), with = Some)]
    pub fn checked(&self, operands: &[f32], _: (u8, u8)) -> Option<f32>;
}

#[test]
fn with_and_via_stand_beside_the_list() {
    let operands = [1.0, 2.0];
    assert_eq!(
        Held::First(Holder(Add)).checked(&operands, (0, 0)),
        Some(Holder(Add).get().forward(&operands))
    );
    assert_eq!(Held::Second(Holder(Add)).checked(&[], (9, 9)), Some(0.0));
}

/// A payload borrowed mutably and one taken by value.
pub struct Counter(pub u32);

impl Counter {
    pub fn bump(&mut self, by: u32) -> u32 {
        self.0 += by;
        self.0
    }

    pub fn into_total(self, extra: u32) -> u32 {
        self.0 + extra
    }

    pub async fn fetch(&self, key: u32) -> u32 {
        self.0 * key
    }
}

#[derive(Debug, PartialEq)]
#[whichever::dispatch]
pub enum Tally {
    Counter(Counter),
    Fixed(u32),
}

impl PartialEq for Counter {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl std::fmt::Debug for Counter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Counter({})", self.0)
    }
}

#[whichever::dispatch]
impl Tally {
    #[dispatch(*, call = bump(by))]
    pub fn bump(&mut self, by: u32, fixed_step: u32) -> u32 {
        match self {
            Self::Fixed(value) => {
                *value += fixed_step;
                *value
            }
        }
    }

    #[dispatch(*, call = into_total(extra))]
    pub fn into_total(self, extra: u32, fallback: u32) -> u32 {
        match self {
            Self::Fixed(value) => value + fallback,
        }
    }

    #[dispatch(*, call = fetch(key))]
    pub async fn fetch(&self, key: u32, cached: u32) -> u32 {
        match self {
            Self::Fixed(_) => cached,
        }
    }
}

#[test]
fn a_mutable_receiver_and_one_by_value_hand_on_the_list() {
    let mut counter = Tally::Counter(Counter(1));
    assert_eq!(counter.bump(2, 100), 3);
    assert_eq!(counter, Tally::Counter(Counter(3)));
    let mut fixed = Tally::Fixed(1);
    assert_eq!(fixed.bump(2, 100), 101);
    assert_eq!(Tally::Counter(Counter(3)).into_total(4, 100), 7);
    assert_eq!(Tally::Fixed(3).into_total(4, 100), 103);
}

#[test]
fn an_async_method_hands_on_the_list() {
    assert_eq!(
        pollster::block_on(Tally::Counter(Counter(3)).fetch(5, 100)),
        15
    );
    assert_eq!(pollster::block_on(Tally::Fixed(3).fetch(5, 100)), 100);
}

/// A struct's field and the other value's field, handed on beside the
/// receiver; a `Self` the call leaves out is not looked at.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Level(pub u64);

impl Level {
    pub fn max_with(&self, other: &Self) -> Self {
        Level(self.0.max(other.0))
    }

    pub fn from_parts(value: u64) -> Self {
        Level(value)
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
#[whichever::dispatch]
pub struct Gauge(Level);

#[whichever::dispatch]
impl Gauge {
    #[dispatch(*, call = max_with(other))]
    pub fn max_with(&self, other: &Self, _ignored: &Self) -> Self;

    /// A function without a receiver names some of its parameters; a
    /// `Self` it leaves out is not forwarded.
    #[dispatch(*, call = from_parts(value))]
    pub fn made(_unit: &str, value: u64, _like: &Self) -> Self;
}

#[test]
fn a_struct_hands_on_the_other_values_field_and_leaves_the_rest() {
    let (low, high) = (Gauge(Level(1)), Gauge(Level(5)));
    assert_eq!(low.max_with(&high, &Gauge(Level(99))), Gauge(Level(5)));
    assert_eq!(high.max_with(&low, &Gauge(Level(99))), Gauge(Level(5)));
    assert_eq!(Gauge::made("kg", 7, &high), Gauge(Level(7)));
}

/// An enum whose every variant is under a `#[cfg]` no build has: the
/// method gets `#[allow(unused_variables)]` as before, for the parameters
/// the call names and the ones it leaves out alike.
#[whichever::dispatch]
pub enum Gone {
    #[cfg(any())]
    Add(Add),
}

#[whichever::dispatch]
impl Gone {
    #[dispatch(*, call = forward(operands))]
    pub fn forward(&self, operands: &[f32], extra: f32) -> f32;
}
