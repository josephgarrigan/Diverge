//! Where identities are kept.

use std::any::Any;
use std::fmt;

use futures_util::future::BoxFuture;

use super::{Error, Key, Name, Record};

/// What a program holds while it has an identity to itself: letting go
/// is dropping it, and nothing else reads it.
pub type Turn = Box<dyn Any + Send + Sync>;

/// One identity whole: what it is and holds, and the key its tokens are
/// bound to. Its `Debug` prints neither a token nor the key.
#[derive(Debug, Clone)]
pub struct Credential {
    /// Who it is, how it refreshes, and its tokens.
    pub record: Record,
    /// Its key; none where the storage holds none for it, or one of a
    /// former kind — see [`Key`], rule 4.
    pub key: Option<Key>,
}

/// Where identities are kept: the files of a root — see
/// [`Files`](super::Files) — or a store of a program's own. The
/// [`Identities`](super::Identities) over it speak to the issuers, and
/// ask it for these alone. The rules:
///
/// 1. **Whole.** A write is the credential it was given or nothing: no
///    reader ever finds a part of one.
/// 2. **Kept when answered.** A write that answered is one a crash does
///    not take back: the refresh token it replaced is spent already.
/// 3. **Turns.** An identity is refreshed by one at a time. Whoever
///    refreshes takes its [`turn`](Self::turn) first, reads the
///    credential again under it, and lets it go once the write has
///    answered.
/// 4. **One login at a time** for an identity, by its
///    [`login`](Self::login). Whether that keeps the identity's
///    refreshes waiting as well is the storage's to say.
/// 5. **[`Error::Storage`]** is a failure of a storage that is no file.
pub trait Storage: fmt::Debug + Send + Sync {
    /// Whether a [`read`](Self::read) with no turn taken is a
    /// credential whole, its key its record's own. Where it is, a token
    /// still good is answered with no turn taken at all.
    fn reads_whole(&self) -> bool;

    /// The identity's turn, waiting while another has it; `None` where
    /// the storage can tell there is no such identity without one.
    fn turn<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Turn>, Error>>;

    /// The one login of the identity there may be at once, held for the
    /// login's life: waiting for another's end where `wait`, and else
    /// `None` at once.
    fn login<'a>(&'a self, name: &'a Name, wait: bool) -> BoxFuture<'a, Result<Option<Turn>, Error>>;

    /// The identity, or `None` where there is none.
    fn read<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Credential>, Error>>;

    /// The identity's key alone, whatever its record is: what a login
    /// goes on using, a record it is to replace being perhaps none that
    /// can be read.
    fn key<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<Option<Key>, Error>>;

    /// `record` and `key` kept as the identity refreshed. The caller has
    /// its [`turn`](Self::turn).
    fn refreshed<'a>(&'a self, record: &'a Record, key: &'a Key) -> BoxFuture<'a, Result<(), Error>>;

    /// `record` and `key` kept as the identity signed in, replacing one
    /// already there. The caller has its [`login`](Self::login), and no
    /// turn: one this storage needs besides, it takes itself.
    fn signed_in<'a>(&'a self, record: &'a Record, key: &'a Key) -> BoxFuture<'a, Result<(), Error>>;

    /// The identity gone, its key with it: whether there was one. It
    /// takes the turn it needs itself.
    fn remove<'a>(&'a self, name: &'a Name) -> BoxFuture<'a, Result<bool, Error>>;

    /// Every identity's name, by issuer and then subject.
    fn list(&self) -> BoxFuture<'_, Result<Vec<Name>, Error>>;
}
