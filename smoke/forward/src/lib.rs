//! Decorators over `Ledger`, a trait of `smoke-traits` that gains a
//! provided method, `audit`, under that crate's feature `audit`. Each block
//! lists what it forwards as it is with `forward(..)`, and so accounts for
//! every method of the trait. A block that lists `audit` or marks it builds
//! with the feature on and off; the block under this crate's own feature
//! `unaccounted` does neither, and with `audit` on it fails to build with
//! one sentence naming `audit`, which `check.py` asserts.
use smoke_traits::{Book, Ledger};
use whichever::dispatch;

/// A decorator that forwards `audit` as it is, listed before the trait had
/// it: where the trait has no `audit` the entry is passed over.
#[dispatch]
pub struct Listed {
    inner: Book,
}

#[dispatch(forward(close, audit))]
impl Ledger for Listed {
    fn balance(&self) -> u32 {
        self.inner.balance() + 100
    }
}

/// A decorator that leaves `audit` to the trait's default.
#[dispatch]
pub struct Marked {
    inner: Book,
}

#[dispatch(forward(close))]
impl Ledger for Marked {
    fn balance(&self) -> u32 {
        self.inner.balance() + 200
    }

    #[dispatch(default)]
    fn audit(&self) -> u32;
}

/// A decorator written before the trait gained `audit`, which it neither
/// lists, writes nor marks.
#[cfg(feature = "unaccounted")]
#[dispatch]
pub struct Unaccounted {
    inner: Book,
}

#[cfg(feature = "unaccounted")]
#[dispatch(forward(close))]
impl Ledger for Unaccounted {
    fn balance(&self) -> u32 {
        self.inner.balance() + 300
    }
}

/// A decorator over `Account` from a plain partial impl block, which
/// forwards every method it does not write, `settle` among them.
#[cfg(feature = "settled")]
#[dispatch]
pub struct Settled {
    inner: Book,
}

#[cfg(feature = "settled")]
#[dispatch]
impl smoke_traits::Account for Settled {}

/// A decorator over `Account` that lists `settle` in `forward(..)`.
#[cfg(feature = "settled-listed")]
#[dispatch]
pub struct SettledListed {
    inner: Book,
}

#[cfg(feature = "settled-listed")]
#[dispatch(forward(balance, settle))]
impl smoke_traits::Account for SettledListed {}

/// A decorator over `Merge`, whose required `merge` no arm is written for.
#[cfg(feature = "merged")]
#[dispatch]
pub struct Merged {
    inner: Book,
}

#[cfg(feature = "merged")]
#[dispatch]
impl smoke_traits::Merge for Merged {}

#[cfg(test)]
mod tests {
    use smoke_traits::{audited, AUDIT};

    use super::*;

    #[test]
    fn a_listed_method_is_forwarded_where_the_trait_has_it() {
        let listed = Listed { inner: Book(1) };
        assert_eq!((listed.balance(), listed.close()), (101, 1));
        assert_eq!(audited(&listed), AUDIT.then_some(2));
    }

    #[test]
    fn a_marked_method_is_left_to_the_default_where_the_trait_has_it() {
        let marked = Marked { inner: Book(1) };
        assert_eq!((marked.balance(), marked.close()), (201, 1));
        assert_eq!(audited(&marked), AUDIT.then_some(0));
    }

    #[cfg(feature = "unaccounted")]
    #[test]
    fn a_block_of_the_older_trait_accounts_for_every_method_of_it() {
        let unaccounted = Unaccounted { inner: Book(1) };
        assert_eq!((unaccounted.balance(), unaccounted.close()), (301, 1));
    }
}
