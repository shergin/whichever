//! An attribute names one trait, and the options after it are that
//! trait's; a trait listed after it is told to take an attribute of its
//! own, and its impl is written all the same, so the sentence stands
//! alone: no error where the traits are used.
#[whichever::dispatchable]
trait Shape {
    fn area(&self) -> u32;
}

#[whichever::dispatchable]
trait Named {
    fn name(&self) -> &'static str;
}

#[whichever::dispatchable]
trait Drawn {
    fn draw(&self) -> u32;
}

struct Square;

impl Shape for Square {
    fn area(&self) -> u32 {
        1
    }
}

impl Named for Square {
    fn name(&self) -> &'static str {
        "square"
    }
}

impl Drawn for Square {
    fn draw(&self) -> u32 {
        2
    }
}

#[whichever::dispatch(Shape, Named, Drawn)]
enum AnyShape {
    Square(Square),
}

fn used(shape: &AnyShape) -> u32 {
    shape.area() + shape.name().len() as u32 + shape.draw()
}

fn main() {}
