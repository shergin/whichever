//! A carrier macro written before carriers named the methods a build leaves
//! out cannot tell a method the trait has under a `#[cfg]` that does not
//! hold from a name the trait never had, so a mark on a name it does not
//! hold names the `#[cfg]` on the mark as the way around. The carrier here
//! is written by hand in the shape such a release wrote: `v2`, signatures
//! only, with no `absent` segment.
pub trait Size {
    fn size(&self) -> usize;
}

#[allow(unused_macros)]
macro_rules! __whichever_Size_before_absent {
    (@v1 $facade:ident $($rest:tt)*) => {
        ::$facade::__private::implement! {
            @v2 trait { pub trait Size { fn size(&self) -> usize; } } $($rest)*
        }
    };
}

#[allow(unused_imports)]
pub(crate) use __whichever_Size_before_absent as Size;

pub struct Fixed(pub usize);

impl Size for Fixed {
    fn size(&self) -> usize {
        self.0
    }
}

#[whichever::dispatch]
pub enum Any {
    Fixed(Fixed),
}

#[whichever::dispatch]
impl Size for Any {
    #[dispatch(*)]
    fn size(&self) -> usize;

    #[dispatch(default)]
    fn shrink(&self) -> usize;
}

fn main() {}
