//! The limit of the typo sentence: a partial block's trait whose name is a
//! typo away from a trait the struct's attribute sends to the bare field,
//! `Decoder` beside `Encoder`, is taken for a typo of it. Written with a
//! path in front on the field and in the block's header, `self::Decoder`,
//! it is told apart (`tests/behaviour/per_trait_fields.rs`).
#[whichever::dispatchable]
trait Encoder {
    fn encode(&self) -> u32;
}

#[whichever::dispatchable]
trait Decoder {
    fn decode(&self) -> u32;
}

struct Codec;

impl Encoder for Codec {
    fn encode(&self) -> u32 {
        1
    }
}

impl Decoder for Codec {
    fn decode(&self) -> u32 {
        2
    }
}

#[whichever::dispatch(Encoder)]
struct Env {
    #[dispatch(Decoder)]
    reading: Codec,
    #[dispatch]
    writing: Codec,
}

#[whichever::dispatch]
impl Decoder for Env {}

fn used(env: &Env) -> u32 {
    env.encode() + env.decode()
}

fn main() {}
