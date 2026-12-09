//! A projection through a trait parameter with two bounds in the type of
//! an associated const: the sentence names the const, since the
//! projection's tokens may be another crate's.
trait Format {
    type Value;
}

#[derive(Clone)]
struct Json;

impl Format for Json {
    type Value = u32;
}

#[whichever::dispatchable]
trait Encoder<F: Format + Clone> {
    const EMPTY: Option<F::Value>;
    fn size(&self) -> usize;
}

struct Compact;

impl Encoder<Json> for Compact {
    const EMPTY: Option<u32> = None;
    fn size(&self) -> usize {
        0
    }
}

#[whichever::dispatch(Encoder<Json>)]
enum Kind {
    Compact(Compact),
}

fn main() {}
