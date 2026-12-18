//! The 32 payload types every enum is built from.
//!
//! All payloads have the same layout, two `u64`s, so an enum is 24 bytes at
//! every variant count and the only thing that changes between `Any2` and
//! `Any32` is the number of arms. Each payload's methods have a body of their
//! own, a couple of integer operations, so no two payloads compile to the
//! same code; the bodies are in the list in `macros.rs`.
//!
//! The `wider` enums use the same payloads as operations, through an
//! inherent `forward`, and add two source types of their own, [`Leaf`] and
//! [`Slot`].

macro_rules! payload_structs {
    ($($P:ident : $k:literal => $name:tt => $area:tt),* $(,)?) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            pub struct $P {
                pub a: u64,
                pub b: u64,
            }

            impl $P {
                /// This payload's position in the list plus one.
                pub const K: u64 = $k;

                #[inline]
                pub const fn new(a: u64, b: u64) -> Self {
                    Self { a, b }
                }
            }
        )*
    };
}

with_payloads!(payload_structs! {});

/// The operation each payload performs in the [`wider`](crate::Node) enums:
/// an inherent method that takes the operands alone, with the payload's own
/// `area` body over its fields and the operands, so no two operations
/// compile to the same code.
macro_rules! payload_operations {
    ($($P:ident : $k:literal => $name:tt => { |$a:ident, $b:ident| $area:expr }),* $(,)?) => {
        $(
            impl $P {
                /// Combines the payload with the operands.
                #[inline]
                pub fn forward(&self, operands: &[u64; 2]) -> u64 {
                    let $a = self.a.wrapping_add(operands[0]);
                    let $b = self.b.wrapping_add(operands[1]);
                    $area
                }
            }
        )*
    };
}

with_payloads!(payload_operations! {});

/// A source that holds its own value: answered by the enum, not forwarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leaf {
    pub value: u64,
}

/// A source that names a slot of a table the enum's method is handed:
/// answered by the enum, not forwarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub index: usize,
}

impl Slot {
    /// A slot in a table of [`SLOTS`](crate::SLOTS) values.
    #[inline]
    pub const fn new(value: u64) -> Self {
        Self {
            index: value as usize % crate::SLOTS,
        }
    }
}
