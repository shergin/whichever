//! A field names a trait as a partial block's header spells it; a name a
//! typo away from the block's, where no field names the block's trait, is
//! asked about on the field, and the impl is written for the field that
//! was meant, so the sentence stands alone.
#[whichever::dispatchable]
trait Catalog {
    fn size(&self) -> u32;
}

struct Books;

impl Catalog for Books {
    fn size(&self) -> u32 {
        1
    }
}

struct Label;

#[whichever::dispatch]
struct Env<C, N> {
    #[dispatch(Catalg)]
    catalog: C,
    #[dispatch]
    named: N,
}

#[whichever::dispatch]
impl<C: Catalog, N> Catalog for Env<C, N> {}

fn size(env: &Env<Books, Label>) -> u32 {
    env.size()
}

fn main() {}
