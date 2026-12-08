//! What a receiver is: its spelling, how a forwarding gets at the enum,
//! and how a target is handed to the payload's method.

use super::axes::Receiver;
use super::target::SharedPointer;

/// How a `match` binds the variant's fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    /// By shared reference: the binding is `&T`.
    Shared,
    /// By exclusive reference: the binding is `&mut T`.
    Exclusive,
    /// By value: the binding is `T`.
    Owned,
}

/// How the forwarding gets at the enum before it matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unwrap {
    /// The scrutinee, written in terms of `self`.
    pub scrutinee: &'static str,
    /// How the `match` binds.
    pub binding: Binding,
}

/// How the target's place is handed to the payload's method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handover {
    /// `&place`.
    Borrow,
    /// `&mut place`.
    BorrowMutably,
    /// `place`, moved.
    Move,
    /// The `Box` the place is the target of, moved.
    MoveBox,
    /// `Pin::new(&place)`.
    Pin,
    /// `Pin::new(&mut place)`.
    PinMutably,
    /// A clone of the pointer the place is the target of, `Clone::clone`
    /// handed the binding: "the arm hands the payload's own pointer over,
    /// cloned: `<Service as Trait>::spawn(Clone::clone(inner))`"
    /// (a-shared-pointer-is-cloned-where-its-holder-says-so.md).
    ClonePointer,
}

/// What a receiver can lend to a reference in the return type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lends {
    /// Nothing: the receiver holds no lifetime.
    Nothing,
    /// A shared reference.
    Shared,
    /// A shared or an exclusive reference.
    Exclusive,
}

/// A receiver's description, which the renderers interpret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReceiverDescriptor {
    /// The receiver as the trait spells it.
    pub spelling: &'static str,
    /// The receiver spelled with the lifetime `#[async_trait]` names a
    /// borrowing receiver's by, `'life0`; `None` for one that borrows
    /// nothing.
    pub lifetime: Option<&'static str>,
    /// How the forwarding unwraps the enum; `None` for a receiver that is
    /// not forwarded.
    pub unwrap: Option<Unwrap>,
    /// How a target is handed over.
    pub handover: Handover,
    /// What the receiver can lend.
    pub lends: Lends,
    /// How a payload's method reaches its own fields: `self` reaches them
    /// through `Deref`, a pinned reference through `Pin::get_ref` or
    /// `Pin::get_mut`.
    pub this: &'static str,
    /// Whether the method changes the payload's state.
    pub mutates: bool,
    /// How the law hands a value `{}` as this receiver.
    pub call: &'static str,
    /// Whether the call consumes the value.
    pub consumes: bool,
    /// How a payload's method counts the owners of the pointer it is
    /// handed, which its answer shows: "the callee counts two owners, its
    /// own and the holder's" (a-shared-pointer-is-cloned-where-its-holder-
    /// says-so.md, Evidence); `None` for a receiver that shares nothing.
    pub owners: Option<&'static str>,
}

impl Receiver {
    /// Returns the pointer the receiver shares the subject in, `self:
    /// Rc<Self>` or `self: Arc<Self>`, whose forwarding hands a clone of the
    /// target's own over.
    pub fn shared_pointer(self) -> Option<SharedPointer> {
        match self {
            Receiver::Rc => Some(SharedPointer::Rc),
            Receiver::Arc => Some(SharedPointer::Arc),
            Receiver::Shared
            | Receiver::Exclusive
            | Receiver::Owned
            | Receiver::Boxed
            | Receiver::PinShared
            | Receiver::PinExclusive
            | Receiver::PinBoxed => None,
        }
    }

    /// Returns the receiver's description.
    pub fn descriptor(self) -> ReceiverDescriptor {
        let shared = Unwrap {
            scrutinee: "self",
            binding: Binding::Shared,
        };
        match self {
            Receiver::Shared => ReceiverDescriptor {
                spelling: "&self",
                lifetime: Some("&'life0 self"),
                unwrap: Some(shared),
                handover: Handover::Borrow,
                lends: Lends::Shared,
                this: "self",
                mutates: false,
                call: "&{}",
                consumes: false,
                owners: None,
            },
            Receiver::Exclusive => ReceiverDescriptor {
                spelling: "&mut self",
                lifetime: Some("&'life0 mut self"),
                unwrap: Some(Unwrap {
                    scrutinee: "self",
                    binding: Binding::Exclusive,
                }),
                handover: Handover::BorrowMutably,
                lends: Lends::Exclusive,
                this: "self",
                mutates: true,
                call: "&mut {}",
                consumes: false,
                owners: None,
            },
            Receiver::Owned => ReceiverDescriptor {
                spelling: "self",
                lifetime: None,
                unwrap: Some(Unwrap {
                    scrutinee: "self",
                    binding: Binding::Owned,
                }),
                handover: Handover::Move,
                lends: Lends::Nothing,
                this: "self",
                mutates: false,
                call: "{}",
                consumes: true,
                owners: None,
            },
            Receiver::Boxed => ReceiverDescriptor {
                spelling: "self: Box<Self>",
                lifetime: None,
                unwrap: Some(Unwrap {
                    scrutinee: "*self",
                    binding: Binding::Owned,
                }),
                handover: Handover::MoveBox,
                lends: Lends::Nothing,
                this: "self",
                mutates: false,
                call: "Box::new({})",
                consumes: true,
                owners: None,
            },
            Receiver::PinShared => ReceiverDescriptor {
                spelling: "self: Pin<&Self>",
                lifetime: Some("self: Pin<&'life0 Self>"),
                unwrap: Some(Unwrap {
                    scrutinee: "Pin::get_ref(self)",
                    binding: Binding::Shared,
                }),
                handover: Handover::Pin,
                lends: Lends::Shared,
                this: "Pin::get_ref(self)",
                mutates: false,
                call: "Pin::new(&{})",
                consumes: false,
                owners: None,
            },
            Receiver::PinExclusive => ReceiverDescriptor {
                spelling: "self: Pin<&mut Self>",
                lifetime: Some("self: Pin<&'life0 mut Self>"),
                unwrap: Some(Unwrap {
                    scrutinee: "Pin::get_mut(self)",
                    binding: Binding::Exclusive,
                }),
                handover: Handover::PinMutably,
                lends: Lends::Exclusive,
                this: "Pin::get_mut(self)",
                mutates: true,
                call: "Pin::new(&mut {})",
                consumes: false,
                owners: None,
            },
            // The subject is matched through its pointer, which lends it
            // shared; the call the law makes holds the pointer twice, as the
            // subject's arm does, its variant's own and the clone, so the
            // count a payload sees is the same.
            Receiver::Rc => ReceiverDescriptor {
                spelling: "self: Rc<Self>",
                lifetime: None,
                unwrap: Some(Unwrap {
                    scrutinee: "&*self",
                    binding: Binding::Shared,
                }),
                handover: Handover::ClonePointer,
                lends: Lends::Nothing,
                this: "self",
                mutates: false,
                call: "Rc::clone(&Rc::new({}))",
                consumes: true,
                owners: Some("Rc::strong_count(&self)"),
            },
            Receiver::Arc => ReceiverDescriptor {
                spelling: "self: Arc<Self>",
                lifetime: None,
                unwrap: Some(Unwrap {
                    scrutinee: "&*self",
                    binding: Binding::Shared,
                }),
                handover: Handover::ClonePointer,
                lends: Lends::Nothing,
                this: "self",
                mutates: false,
                call: "Arc::clone(&Arc::new({}))",
                consumes: true,
                owners: Some("Arc::strong_count(&self)"),
            },
            Receiver::PinBoxed => ReceiverDescriptor {
                spelling: "self: Pin<Box<Self>>",
                lifetime: None,
                unwrap: None,
                handover: Handover::Move,
                lends: Lends::Nothing,
                this: "self",
                mutates: false,
                call: "Box::pin({})",
                consumes: true,
                owners: None,
            },
        }
    }
}
