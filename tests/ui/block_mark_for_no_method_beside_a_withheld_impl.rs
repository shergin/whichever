//! A block whose impl is withheld by another item still reports a mark on
//! a name the trait does not have, beside the item's own sentence.
#[whichever::dispatchable]
trait Handler {
    type Value;
    fn value(&self) -> Self::Value;
}

struct Text;

impl Handler for Text {
    type Value = u32;
    fn value(&self) -> u32 {
        1
    }
}

#[whichever::dispatch]
enum AnyHandler {
    Text(Text),
}

#[whichever::dispatch]
impl Handler for AnyHandler {
    #[cfg(feature = "wide")]
    type Value = u64;

    #[dispatch(*)]
    fn reset(&self) -> u32;
}

fn main() {}
