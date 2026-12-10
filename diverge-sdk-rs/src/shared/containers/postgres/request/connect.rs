//! Opening a connection: which one, and which scope it is for.

use std::error::Error;
use std::fmt;

use crate::container_proxy::inside::Scope;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// The half that opens a connection: its id, as
/// [`Postgres`](super::Postgres) carries it, and the scope the
/// container's driver dialled, by the listener it dialled — see
/// [`Scope`].
///
/// The proxy opens its half carrying this on the begin scope, and the
/// provider opens its own on the run scope carrying the same scope
/// under an id of its own. The other half of each pair quotes the id
/// alone: the scope is said once, by whoever opens the connection.
///
/// # Why the scope is here and not in the bytes
///
/// The driver names a database in its startup message too, but that
/// is pgwire, which nothing on the way reads. The proxy knows which
/// listener the socket arrived on and nothing else of it, so it says
/// so here, and the caller takes the scope from this request,
/// never from the bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Connect {
    /// What this connection is called, chosen by whoever opens it: see
    /// [`Postgres`](super::Postgres).
    pub connection_id: u32,
    /// Which of the container's scopes it is for.
    pub scope: Scope,
}

/// The bytes a connect occupies: the id's four, and the scope's one.
const CONNECT_LEN: usize = 5;

/// Exactly five bytes: the id, big-endian, then the scope as one
/// byte. No serialization, because a fixed-width integer and three
/// values do not need one.
///
/// | byte | scope |
/// |------|----------|
/// | `0` | [`Instance`](Scope::Instance) |
/// | `1` | [`Template`](Scope::Template) |
/// | `2` | [`Image`](Scope::Image) |
impl Encode for Connect {
    /// [`Infallible`](std::convert::Infallible): five known bytes.
    type Error = std::convert::Infallible;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        out.extend_from_slice(&self.connection_id.to_be_bytes());
        out.extend_from_slice(&[scope_byte(self.scope)]);
        Ok(())
    }
}

impl Decode<'_> for Connect {
    /// Two ways to fail: the wrong number of bytes, or a byte that is
    /// no scope.
    type Error = ConnectError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let bytes = <[u8; CONNECT_LEN]>::try_from(bytes).map_err(|_| ConnectError::Length(bytes.len()))?;
        let [a, b, c, d, scope] = bytes;
        Ok(Connect {
            connection_id: u32::from_be_bytes([a, b, c, d]),
            scope: byte_scope(scope).ok_or(ConnectError::Scope(scope))?,
        })
    }
}

/// The scope's byte, by the table on [`Connect`]'s encoding.
const fn scope_byte(scope: Scope) -> u8 {
    match scope {
        Scope::Instance => 0,
        Scope::Template => 1,
        Scope::Image => 2,
    }
}

/// The scope a byte is, or `None` for a byte that is none.
const fn byte_scope(byte: u8) -> Option<Scope> {
    match byte {
        0 => Some(Scope::Instance),
        1 => Some(Scope::Template),
        2 => Some(Scope::Image),
        _ => None,
    }
}

/// A Postgres connect channel request that could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConnectError {
    /// A payload that was not five bytes, carrying however many there
    /// were.
    Length(usize),
    /// A scope byte that is none of the three, carrying it.
    Scope(u8),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectError::Length(len) => {
                write!(f, "postgres connect request is {len} bytes, not 5")
            }
            ConnectError::Scope(byte) => {
                write!(f, "postgres connect request names scope {byte}, which is none of 0, 1 and 2")
            }
        }
    }
}

impl Error for ConnectError {}
