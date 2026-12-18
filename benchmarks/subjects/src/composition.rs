//! `whichever` as a method wider than its payloads' had to be written
//! before `call` could name the arguments: `forward` written without a mark,
//! answering the sources and calling a marked `compute` for the operations.
//! Two `match`es a call where the hand writes one; the `wider` benchmark
//! times what the second one costs.

pub mod wider {
    use crate::payloads::*;

    wider_family! {
        subject: "composition",
        forward: composition_forward,
        enums [CompositionWider8, CompositionWider32] {
            #[::whichever::dispatch]
        }
    }
}
