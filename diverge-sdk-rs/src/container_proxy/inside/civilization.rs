//! The civilization, reached through the proxy.


use crate::container_proxy::inside::{Client, Error, INSIDE_PORT};
use crate::wire::client::handle::Handle;
use crate::wire::connection::Connection;

/// The path the proxy serves the civilization protocol on.
const CIVILIZATION: &str = "/civilization";

/// Where the program dials the civilization: the proxy, on the loopback.
pub fn civilization_url() -> String {
    format!("ws://127.0.0.1:{INSIDE_PORT}{CIVILIZATION}")
}

impl Client {
    /// Dial the civilization through the proxy, and hold the connection.
    ///
    /// What comes back is a [`Handle`] of the civilization protocol's own
    /// wire, on which every endpoint's `client::execute` under
    /// [`civilization::endpoints`](crate::civilization::endpoints) runs as it
    /// would for any client: the program mints scopes and channels,
    /// the civilization answers, and the proxy carries every frame between
    /// them. No credential is presented and none is asked for — the
    /// connection is served under the permissions the container's program
    /// declared in its [`register`](crate::container_proxy::inside::register) answer,
    /// and the proxy is the trust boundary — so the first frame on the socket is the
    /// first request. The router that reads the socket runs on a task
    /// of its own until the socket closes; the handle outlives nothing
    /// but it. Either kind of container dials it: an agent
    /// container's program and a tool container's alike.
    ///
    /// A program may dial more than once; each connection is its own,
    /// with scopes of its own.
    pub async fn civilization(&self) -> Result<Handle, Error> {
        let (socket, _) = tokio_tungstenite::connect_async(civilization_url())
            .await
            .map_err(Error::CivilizationDial)?;
        let (handle, router) = Handle::open(Connection::Outgoing(socket), crate::civilization::endpoints::cancels);
        tokio::spawn(async move {
            let _ = router.run().await;
        });
        Ok(handle)
    }
}
