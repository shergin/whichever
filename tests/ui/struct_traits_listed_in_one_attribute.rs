//! A struct's attribute names one trait too; a trait listed after it is
//! told to take an attribute of its own, and goes to the field that names
//! it, so the sentence stands alone.
#[whichever::dispatchable]
trait Sorts {
    fn sort(&self) -> u32;
}

#[whichever::dispatchable]
trait Catalog {
    fn size(&self) -> u32;
}

struct Syntax;

impl Sorts for Syntax {
    fn sort(&self) -> u32 {
        1
    }
}

struct Books;

impl Catalog for Books {
    fn size(&self) -> u32 {
        2
    }
}

#[whichever::dispatch(Sorts, Catalog)]
struct Env {
    #[dispatch(Sorts)]
    syntax: Syntax,
    #[dispatch(Catalog)]
    books: Books,
}

fn used(env: &Env) -> u32 {
    env.sort() + env.size()
}

fn main() {}
