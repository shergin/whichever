//! The composition of [`composition`](crate::composition) with its second
//! method left without `#[inline]`, exactly as the 0.10 example writes it.
//! From another crate, `forward` is inlined and `compute` is a call with the
//! second `match` inside it: the case where the optimiser does not merge
//! the two `match`es, which the source does not show.

pub mod wider {
    use crate::payloads::*;

    wider_family! {
        subject: "composition_out_of_line",
        forward: composition_out_of_line_forward,
        enums [CompositionOutOfLineWider8, CompositionOutOfLineWider32] {
            #[::whichever::dispatch]
        }
    }
}
