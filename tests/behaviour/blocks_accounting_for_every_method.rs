//! A partial block with `forward(..)` accounts for every method of the
//! trait: each is written in the block, marked in it, or named in the list,
//! and the listed ones are forwarded as they are. An item under a `#[cfg]`
//! accounts for its method in every build, an entry for a method the trait
//! has only under a `#[cfg]` that is off is passed over, associated types
//! and consts need no entry, and a method without a receiver counts like
//! any other.

#[whichever::dispatchable]
pub trait Store {
    type Unit;
    const LIMIT: u32;
    fn name(&self) -> String;
    fn get(&self, key: &str) -> u32;
    fn rotate(&self) -> u32 {
        0
    }
    fn audit(&self) -> u32 {
        0
    }
    fn kinds() -> u32 {
        1
    }
    // An integration test is compiled with `cfg(test)` set, so `probe` is
    // in this build and `hidden` is not.
    #[cfg(test)]
    fn probe(&self) -> u32 {
        0
    }
    #[cfg(not(test))]
    fn hidden(&self) -> u32 {
        0
    }
}

pub struct Disk;

impl Store for Disk {
    type Unit = u8;
    const LIMIT: u32 = 4;
    fn name(&self) -> String {
        "disk".to_owned()
    }
    fn get(&self, key: &str) -> u32 {
        key.len() as u32
    }
    fn rotate(&self) -> u32 {
        2
    }
    fn audit(&self) -> u32 {
        5
    }
    fn kinds() -> u32 {
        7
    }
    #[cfg(test)]
    fn probe(&self) -> u32 {
        3
    }
}

pub struct Memory;

impl Store for Memory {
    type Unit = u8;
    const LIMIT: u32 = 4;
    fn name(&self) -> String {
        "memory".to_owned()
    }
    fn get(&self, _key: &str) -> u32 {
        40
    }
    fn audit(&self) -> u32 {
        6
    }
    #[cfg(test)]
    fn probe(&self) -> u32 {
        4
    }
}

#[whichever::dispatch]
pub struct Retrying {
    inner: Disk,
}

/// A decorator that wraps `get`, leaves `rotate` to the trait's default and
/// forwards the rest as it is, by name.
#[whichever::dispatch(forward(
    name,
    audit,
    // A method without a receiver, forwarded to the field's type.
    kinds,
    probe,
    // Not in this build, and passed over.
    hidden,
))]
impl Store for Retrying {
    fn get(&self, key: &str) -> u32 {
        self.inner.get(key) + 100
    }

    #[dispatch(default)]
    fn rotate(&self) -> u32;
}

#[test]
fn a_struct_forwards_what_it_lists_and_holds_the_rest() {
    let retrying = Retrying { inner: Disk };
    assert_eq!(retrying.name(), "disk");
    assert_eq!(retrying.get("key"), 103);
    assert_eq!(retrying.rotate(), 0, "left to the trait's default");
    assert_eq!(retrying.audit(), 5);
    assert_eq!(
        <Retrying as Store>::kinds(),
        7,
        "forwarded to the field's type"
    );
    assert_eq!(retrying.probe(), 3, "listed, and in this build");
    assert_eq!(<Retrying as Store>::LIMIT, 4);
    let unit: <Retrying as Store>::Unit = 1u8;
    assert_eq!(unit, 1);
}

#[whichever::dispatch]
pub struct Sealed {
    inner: Disk,
}

/// A block that writes or marks every method lists none. `audit` is written
/// under a `#[cfg]` that is off here, which accounts for it all the same;
/// unlisted, it is left to the trait's default here. `hidden` is written
/// under the `#[cfg]` the trait has it under.
#[whichever::dispatch(forward())]
impl Store for Sealed {
    fn name(&self) -> String {
        "sealed".to_owned()
    }

    #[dispatch(*)]
    fn get(&self, key: &str) -> u32;

    #[dispatch(default)]
    fn rotate(&self) -> u32;

    #[cfg(not(test))]
    fn audit(&self) -> u32 {
        99
    }

    #[dispatch(*)]
    fn kinds() -> u32;

    #[dispatch(default)]
    fn probe(&self) -> u32;

    #[cfg(not(test))]
    fn hidden(&self) -> u32 {
        99
    }
}

#[test]
fn an_empty_list_is_a_block_that_writes_or_marks_every_method() {
    let sealed = Sealed { inner: Disk };
    assert_eq!(sealed.name(), "sealed");
    assert_eq!(sealed.get("key"), 3);
    assert_eq!(sealed.rotate(), 0);
    assert_eq!(
        sealed.audit(),
        0,
        "written under a `#[cfg]` that is off and unlisted, so the default"
    );
    assert_eq!(<Sealed as Store>::kinds(), 7);
    assert_eq!(sealed.probe(), 0);
}

#[whichever::dispatch]
pub enum AnyStore {
    Disk(Disk),
    Memory(Memory),
}

/// The same over an enum. A provided method without a receiver, listed, is
/// left to the trait's default: there is no variant to forward it to.
#[whichever::dispatch(forward(name, audit, kinds, probe, hidden,))]
impl Store for AnyStore {
    #[dispatch(Disk)]
    fn get(&self, key: &str) -> u32 {
        key.len() as u32 + 1000
    }

    fn rotate(&self) -> u32 {
        8
    }
}

#[test]
fn an_enum_forwards_what_it_lists_and_holds_the_rest() {
    let disk = AnyStore::Disk(Disk);
    let memory = AnyStore::Memory(Memory);
    assert_eq!(
        (disk.name(), memory.name()),
        ("disk".into(), "memory".into())
    );
    assert_eq!((disk.get("key"), memory.get("key")), (3, 1003));
    assert_eq!((disk.rotate(), memory.rotate()), (8, 8));
    assert_eq!((disk.audit(), memory.audit()), (5, 6));
    assert_eq!(<AnyStore as Store>::kinds(), 1);
    assert_eq!((disk.probe(), memory.probe()), (3, 4));
    assert_eq!(<AnyStore as Store>::LIMIT, 4);
}

/// Over a restatement the trait is the list the restatement gives: a
/// method it does not list is left to the trait's default and needs no
/// entry.
mod over_a_restatement {
    pub mod real {
        pub trait Thing {
            fn first(&self) -> u32;
            fn second(&self) -> u32 {
                0
            }
        }
    }

    #[whichever::dispatchable(remote = real::Thing)]
    trait Thing {
        fn first(&self) -> u32;
    }

    pub struct One;

    impl real::Thing for One {
        fn first(&self) -> u32 {
            1
        }
        fn second(&self) -> u32 {
            2
        }
    }

    #[whichever::dispatch]
    pub enum Any {
        One(One),
    }

    #[whichever::dispatch(forward(first))]
    impl Thing for Any {}

    #[test]
    fn the_list_is_the_restatements() {
        use real::Thing;
        let any = Any::One(One);
        assert_eq!((any.first(), any.second()), (1, 0));
    }
}

/// `#[async_trait]` above or below the block's attribute: above, the block
/// reaches `whichever` with its `async fn` rewritten; below, `whichever`
/// writes the impl and `#[async_trait]` rewrites the method the block
/// wrote. Either way the list accounts for the rest.
mod under_async_trait {
    use async_trait::async_trait;

    #[async_trait]
    #[whichever::dispatchable]
    pub trait Fetch {
        async fn fetch(&self) -> u32;
        async fn fetch_all(&self) -> u32 {
            0
        }
        fn label(&self) -> &'static str {
            "fetch"
        }
    }

    pub struct Remote;

    #[async_trait]
    impl Fetch for Remote {
        async fn fetch(&self) -> u32 {
            1
        }
        async fn fetch_all(&self) -> u32 {
            2
        }
        fn label(&self) -> &'static str {
            "remote"
        }
    }

    #[whichever::dispatch]
    pub struct Above {
        inner: Remote,
    }

    #[async_trait]
    #[whichever::dispatch(forward(fetch_all, label))]
    impl Fetch for Above {
        async fn fetch(&self) -> u32 {
            self.inner.fetch().await + 10
        }
    }

    #[whichever::dispatch]
    pub struct Below {
        inner: Remote,
    }

    #[whichever::dispatch(forward(fetch_all, label))]
    #[async_trait]
    impl Fetch for Below {
        async fn fetch(&self) -> u32 {
            self.inner.fetch().await + 20
        }
    }

    #[test]
    fn the_listed_methods_are_forwarded_and_the_written_one_is_the_blocks() {
        let above = Above { inner: Remote };
        assert_eq!(pollster::block_on(above.fetch()), 11);
        assert_eq!(pollster::block_on(above.fetch_all()), 2);
        assert_eq!(above.label(), "remote");
        let below = Below { inner: Remote };
        assert_eq!(pollster::block_on(below.fetch()), 21);
        assert_eq!(pollster::block_on(below.fetch_all()), 2);
        assert_eq!(below.label(), "remote");
    }
}

/// What a block does in the builds an item of it under a `#[cfg]` leaves.
/// With `forward(..)` the method is forwarded there when the list names it
/// and left to the trait's default when it does not; under a `#[cfg]` that
/// holds the block's item wins. Without the option the method is forwarded
/// there, as it always was.
mod items_under_a_cfg {
    #[whichever::dispatchable]
    pub trait Tally {
        fn get(&self) -> u32;
        fn rotate(&self) -> u32 {
            0
        }
        fn audit(&self) -> u32 {
            0
        }
    }

    pub struct Inner;

    impl Tally for Inner {
        fn get(&self) -> u32 {
            1
        }
        fn rotate(&self) -> u32 {
            2
        }
        fn audit(&self) -> u32 {
            3
        }
    }

    #[whichever::dispatch]
    pub struct WrittenOff {
        inner: Inner,
    }

    #[whichever::dispatch(forward(get, rotate))]
    impl Tally for WrittenOff {
        #[cfg(not(test))]
        fn audit(&self) -> u32 {
            99
        }
    }

    #[whichever::dispatch]
    pub struct WrittenOffListed {
        inner: Inner,
    }

    #[whichever::dispatch(forward(get, rotate, audit))]
    impl Tally for WrittenOffListed {
        #[cfg(not(test))]
        fn audit(&self) -> u32 {
            99
        }
    }

    #[whichever::dispatch]
    pub struct MarkedOff {
        inner: Inner,
    }

    #[whichever::dispatch(forward(get, audit))]
    impl Tally for MarkedOff {
        #[cfg(not(test))]
        #[dispatch(*)]
        fn rotate(&self) -> u32;
    }

    #[whichever::dispatch]
    pub struct MarkedOffListed {
        inner: Inner,
    }

    #[whichever::dispatch(forward(get, rotate, audit))]
    impl Tally for MarkedOffListed {
        #[cfg(not(test))]
        #[dispatch(*)]
        fn rotate(&self) -> u32;
    }

    /// A required method under a `#[cfg]` that is off needs the list to
    /// have a body here.
    #[whichever::dispatch]
    pub struct RequiredOffListed {
        inner: Inner,
    }

    #[whichever::dispatch(forward(get, rotate, audit))]
    impl Tally for RequiredOffListed {
        #[cfg(not(test))]
        fn get(&self) -> u32 {
            99
        }
    }

    #[whichever::dispatch]
    pub struct WrittenOn {
        inner: Inner,
    }

    #[whichever::dispatch(forward(get, rotate, audit))]
    impl Tally for WrittenOn {
        #[cfg(test)]
        fn audit(&self) -> u32 {
            99
        }
    }

    #[whichever::dispatch]
    pub struct WithoutTheList {
        inner: Inner,
    }

    #[whichever::dispatch]
    impl Tally for WithoutTheList {
        #[cfg(not(test))]
        fn audit(&self) -> u32 {
            99
        }

        #[cfg(not(test))]
        #[dispatch(default)]
        fn rotate(&self) -> u32;
    }

    #[test]
    fn with_the_list_the_builds_an_item_leaves_forward_only_what_it_names() {
        assert_eq!(WrittenOff { inner: Inner }.audit(), 0);
        assert_eq!(WrittenOffListed { inner: Inner }.audit(), 3);
        assert_eq!(MarkedOff { inner: Inner }.rotate(), 0);
        assert_eq!(MarkedOffListed { inner: Inner }.rotate(), 2);
        assert_eq!(RequiredOffListed { inner: Inner }.get(), 1);
    }

    #[test]
    fn under_a_cfg_that_holds_the_blocks_item_wins() {
        assert_eq!(WrittenOn { inner: Inner }.audit(), 99);
    }

    #[test]
    fn without_the_list_the_builds_an_item_leaves_forward_as_before() {
        let plain = WithoutTheList { inner: Inner };
        assert_eq!((plain.audit(), plain.rotate()), (3, 2));
    }
}
