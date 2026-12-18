//! `value` calls no method, with or without the call's list.
pub struct Circle(pub u32);

impl Circle {
    pub fn scaled(&self, by: u32) -> u32 {
        self.0 * by
    }
}

#[whichever::dispatch]
pub enum Kind {
    Circle(Circle),
}

#[whichever::dispatch]
impl Kind {
    #[dispatch(*, value, call = scaled(by))]
    pub fn circle(&self, by: u32) -> &Circle;
}

fn main() {}
