//! How a provider's connection was made.

use std::net::IpAddr;

/// How a provider's connection was made, and the IP at its other end:
/// kept beside the connection — in its [`Link`](super::Link), or with
/// the one of another version held — to its end. What an edit of an
/// incoming record's `ips` judges each live connection by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The provider dialled the civilization, from this IP: the one its
    /// record's `ips` admitted at the handshake.
    Accepted(IpAddr),
    /// The civilization dialled the provider, and reached it at this IP. No
    /// record's `ips` speak of it.
    Dialled(IpAddr),
}
