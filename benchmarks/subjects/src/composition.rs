//! `whichever` as a method wider than its payloads' had to be written
//! before `call` could name the arguments: `forward` written without a mark,
//! answering the sources and calling a marked `compute` for the operations.
//! Both methods say `#[inline]`, so the optimiser may merge the two
//! `match`es into one dispatch; the same composition with `compute` left
//! out of line is [`crate::composition_out_of_line`].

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
