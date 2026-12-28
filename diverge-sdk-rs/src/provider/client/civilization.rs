//! The civilization a container's program connects to, one connection at a
//! time.

use std::future::Future;

use futures_util::Stream;

use crate::shared::containers::civilization;

/// What takes a civilization connection a container's program opened: the
/// civilization's session for that connection, which the caller holds for
/// the connection's life.
///
/// Every time a program in the container dials its proxy's `/civilization`,
/// the provider announces the connection under an id and this is asked
/// for it. Taking it means handing back the stream of server frames the
/// civilization sends on it; declining means handing back [`None`], which
/// finishes the provider's half with nothing and closes the program's
/// socket. See [`civilization`](crate::shared::containers::civilization) for the
/// pair of channels a connection is.
///
/// # Both directions
///
/// `from_program` carries every client frame the program sends, in
/// order, and ends when the program's socket ends; the stream carries
/// every server frame the civilization sends, in order, and its end closes
/// the program's socket. Neither side is read by anything between: the
/// program mints the scopes and the channels, as a client of the civilization
/// does, and the numbers mean nothing outside the connection.
///
/// # The permissions are the container's
///
/// Nothing here carries a credential, and the connection presents
/// none: the session is served under the permissions the container's
/// program declared at its registration, which the caller holds from
/// the run's [`Registrar`](super::Registrar) ask.
/// Two connections of one container are two sessions, with scopes of
/// their own. An agent container's and a tool container's alike:
/// either run scope carries the connection.
pub trait Civilization: Send + Sync {
    /// The server frames the civilization sends on one connection, in order,
    /// then the end.
    type Frames: Stream<Item = civilization::server::Owned> + Send + 'static;

    /// Take the connection, or decline it.
    ///
    /// [`None`] declines: the provider finishes its half with nothing,
    /// and the program's socket is closed. Nothing is retried.
    fn connect(
        &self,
        connection_id: u32,
        from_program: tokio::sync::mpsc::Receiver<civilization::client::Owned>,
    ) -> impl Future<Output = Option<Self::Frames>> + Send;
}
