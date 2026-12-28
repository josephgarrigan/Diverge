//! What a client's response frame carries on a civilization channel.

/// One server frame the civilization sent on the connection, on its way to
/// the program. See
/// [`civilization::server::Frame`](crate::shared::containers::civilization::server::Frame).
///
/// An alias rather than a re-export because this module is real: the
/// path says this scope's answer lives here, and it does, rather than
/// naming somewhere else and hoping a reader follows. What the alias
/// points at is right there in the signature.
pub type Frame<'a> = crate::shared::containers::civilization::server::Frame<'a>;
