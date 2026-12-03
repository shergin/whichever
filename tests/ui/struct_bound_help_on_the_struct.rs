//! A trait whose supertrait goes to another field needs a bound the
//! automatic one does not write. rustc's help for it is written against
//! the struct's declaration, which the impl copies, so following it is the
//! fix; a `where` clause the impl wrote itself would hold the help, at the
//! trait's attribute.
#[whichever::dispatchable]
pub trait Sorts {
    fn sort(&self) -> u32;
}

#[whichever::dispatchable]
pub trait Catalog: Sorts {
    fn size(&self) -> u32;
}

#[whichever::dispatch(Sorts)]
#[whichever::dispatch(Catalog)]
pub struct Env<Syntax, Books> {
    #[dispatch(Sorts)]
    syntax: Syntax,
    #[dispatch(Catalog)]
    books: Books,
}

fn main() {}
