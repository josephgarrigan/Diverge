//! The connections to other civilizations, dialled by this civilization and kept
//! for whatever it does there.
//!
//! A remote civilization is a [record](crate::store::civilizations): its ID, the
//! remote's identity, our account there, and the address it is dialled
//! at. For every record with an address the civilization has a [`Remote`]:
//! a [pool](crate::pool) of connections to it, each dialled at the
//! address by [`Reaching`], the
//! [`handshake`](diverge_sdk::wire::handshake) made as our account
//! there, the remote admitted only as the civilization the record names. No
//! provider is asked, and none carries it. What a connection is FOR is
//! acting as this civilization on that one as that account, and each such
//! act is a scope on a connection [`pick`]ed for it: a relayed
//! request, put on it whole; an image looked for there. The connection is shared
//! with whatever else is open on it, and outlives every use: a use
//! ends by ending its scope. [`start_all`] begins every remote at the
//! civilization's start, [`stop_all`] ends them at its stop, and
//! [`reconcile`] is how a record added, edited or deleted takes effect
//! on its connections. The other direction — a civilization reaching this
//! one — is a socket this civilization accepts, as any account's is.
//! [`Fail`] is why no connection could be picked.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod dial;
mod fail;
mod reach;

pub use dial::*;
pub use fail::*;
pub use reach::*;
