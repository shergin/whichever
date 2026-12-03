//! A public struct over a crate-private enum, and a public enum over a
//! crate-private payload, implementing a public trait with associated types.
//! Taken from the private type, an associated type is rustc's E0446
//! (`tests/ui/associated_type_from_a_private_type_in_a_public_impl.rs`), so
//! each impl here writes its types, with an override or in a partial impl
//! block. Nothing else the attribute writes names the private type where
//! the impl's public face would show it: the methods, the const and the
//! function without a receiver are forwarded as usual.

mod handles {
    #[whichever::dispatchable]
    pub trait Lend {
        type Item;
        type Window<'a>
        where
            Self: 'a;
        const WIDTH: usize;
        fn first(&self) -> Self::Item;
        fn window(&self) -> Self::Window<'_>;
        fn width() -> usize {
            Self::WIDTH
        }
    }

    pub(crate) struct Buffer(pub(crate) [u8; 4]);

    impl Lend for Buffer {
        type Item = u8;
        type Window<'a> = &'a [u8];
        const WIDTH: usize = 4;
        fn first(&self) -> u8 {
            self.0[0]
        }
        fn window(&self) -> &[u8] {
            &self.0[1..]
        }
    }

    #[whichever::dispatchable]
    pub trait Store {
        type Item;
        fn load(&self) -> Self::Item;
    }

    impl Store for Buffer {
        type Item = u32;
        fn load(&self) -> u32 {
            u32::from_le_bytes(self.0)
        }
    }

    #[whichever::dispatch]
    pub(crate) enum Inner {
        Buffer(Buffer),
    }

    #[whichever::dispatch]
    impl Lend for Inner {
        type Window<'a> = &'a [u8];
    }

    #[whichever::dispatch(Store)]
    pub(crate) enum Stored {
        Buffer(Buffer),
    }

    /// A public struct whose `Lend` impl writes both associated types in a
    /// partial impl block, the generic one included.
    #[whichever::dispatch]
    pub struct Handle {
        pub(crate) inner: Inner,
    }

    #[whichever::dispatch]
    impl Lend for Handle {
        type Item = u8;
        type Window<'a> = &'a [u8];
    }

    /// A public struct whose `Store` impl writes its type with an override.
    #[whichever::dispatch(Store, Item = u32)]
    pub struct Loader {
        pub(crate) stored: Stored,
    }

    /// A public enum over a crate-private payload, its type an override.
    #[allow(private_interfaces)]
    #[whichever::dispatch(Store, Item = u32)]
    pub enum AnyStore {
        Buffer(Buffer),
    }
}

use handles::{Buffer, Handle, Lend, Loader, Store};

#[test]
fn a_public_struct_over_a_private_enum_forwards_around_its_written_types() {
    let handle = Handle {
        inner: Buffer([7, 1, 2, 3]).into(),
    };
    assert_eq!(handle.first(), 7);
    assert_eq!(handle.window(), &[1, 2, 3]);
    assert_eq!(Handle::WIDTH, 4);
    assert_eq!(Handle::width(), 4);
}

#[test]
fn an_override_writes_the_type_of_a_public_struct_or_enum() {
    let loader = Loader {
        stored: Buffer([1, 0, 0, 0]).into(),
    };
    assert_eq!(loader.load(), 1);
    let any: handles::AnyStore = Buffer([2, 0, 0, 0]).into();
    assert_eq!(any.load(), 2);
}
