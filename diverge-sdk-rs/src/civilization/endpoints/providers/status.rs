//! Where the civilization stands with a provider: no connection, at least
//! one it uses, or one it holds open and never uses.

use serde::{Deserialize, Serialize};

use crate::provider::endpoints::info::server::response::Frame as Info;

/// The civilization's standing with one provider, as a list or a get
/// reports it: no connection; at least one connection the civilization
/// uses, with what the provider answered the civilization's `info` ask;
/// or a connection the civilization holds open and never uses, the
/// provider having answered a version that is not the civilization's own.
/// The civilization keeps any number of connections to a provider, and
/// the standing is the provider's, whatever their number.
///
/// # The info is the whole of what the civilization knows
///
/// `info` is the provider's answer as it came — its version and its
/// capabilities, see
/// [`Frame`](crate::provider::endpoints::info::server::response::Frame)
/// — asked once per connection and cached for the connection's
/// life. A provider's capabilities may differ by the identity it is
/// asked as, and every connection is the one identity, so what is
/// cached is what this civilization, as this identity, is held out: every
/// connection of a provider answers the same, and the civilization uses
/// none that answers otherwise beside the rest. The civilization asks
/// a provider nothing its cached capabilities exclude, and a provider
/// counts as connected only once an answer is cached: a socket the
/// civilization is still asking on reads as `disconnected`.
///
/// # A different version is a socket kept and nothing more
///
/// A provider whose `version` is not the civilization's is used for
/// nothing — no container, no image, no civilization reached
/// through it — for as long as the versions differ; the civilization keeps
/// one socket so the provider is not dialled again and again, opens
/// no other meanwhile, and reports it so, with the answer that says
/// why.
///
/// # On the wire
///
/// An object tagged by `type`: `{"type":"disconnected"}`, with a
/// `reason` beside it where the civilization knows one,
/// `{"type":"connected","info":{…}}`,
/// `{"type":"different_version","info":{…}}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Status {
    /// The civilization holds no connection to the provider.
    Disconnected {
        /// Why not, in the civilization's words: why its last dial did not
        /// make a connection, or that its last connection ended.
        /// Absent for a provider no connection was yet made or tried
        /// with, and for one that is disabled. A provider the civilization
        /// dials is dialled again five seconds after a dial that
        /// failed, whatever it says.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// The civilization holds a connection it uses, and this is what the
    /// provider answered its `info` ask.
    Connected {
        /// The provider's version and capabilities, as answered.
        info: Info,
    },
    /// The civilization holds a connection it never uses: the provider's
    /// version is not the civilization's, and this is what it answered.
    DifferentVersion {
        /// The provider's version and capabilities, as answered.
        info: Info,
    },
}

impl Status {
    /// Whether the civilization uses the provider now: `Connected`, and
    /// nothing else — a different version is as good as no
    /// connection.
    pub fn connected(&self) -> bool {
        matches!(self, Status::Connected { .. })
    }
}
