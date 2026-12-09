//! A trait that invokes a macro among its items may declare any method
//! there, so a mark or an entry of `forward(..)` naming a method the trait
//! does not write out is passed over: the trait's macro is the one
//! sentence of each block, and no block says the trait has no such method.
macro_rules! more {
    () => {
        fn more(&self) -> u32 {
            0
        }
    };
}

#[whichever::dispatchable]
pub trait Shape {
    more!();
    fn area(&self) -> u32;
}

pub struct Circle(pub u32);

impl Shape for Circle {
    fn area(&self) -> u32 {
        self.0
    }
}

#[whichever::dispatch]
pub enum Any {
    Circle(Circle),
}

#[whichever::dispatch]
impl Shape for Any {
    #[dispatch(default)]
    fn more(&self) -> u32;
}

#[whichever::dispatch]
pub struct Retrying {
    inner: Circle,
}

#[whichever::dispatch(forward(area, more))]
impl Shape for Retrying {}

fn main() {}
