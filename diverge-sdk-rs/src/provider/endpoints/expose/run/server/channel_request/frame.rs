//! What a server's channel request frame carries on an expose run
//! scope.

use serde::{Deserialize, Serialize};

use crate::shared::containers::frontend::request::Head;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// A request arrived at the exposure: the provider's half of it.
///
/// One JSON object: the `request_id`, then the head's own members —
/// `method`, `path`, `headers` — as [`Head`] states them.
///
/// ```json
/// {"request_id":7,"method":"GET","path":"/items?page=2","headers":[["accept","*/*"]]}
/// ```
///
/// What arrives on the channel is the connector's answer — the
/// response, as [`frontend::output`](crate::shared::containers::frontend::output)
/// frames — and the connector finishing the channel is the response
/// whole; a finish that no `Head` precedes is the connector declining.
/// The connector's own half is a channel it opens, quoting the id this
/// carries. See [`run`](super::super::super).
///
/// # A struct, and no tag
///
/// One thing to ask is a struct; an enum of one variant would be a
/// discriminant with nothing to discriminate — and a tag byte is that
/// discriminant written on the wire, so it goes for the same reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frame {
    /// The request, by an id unique among the requests of the scope
    /// that are not over: what the connector's half quotes.
    pub request_id: u32,
    /// The request's head. Its `path` is what follows the exposure's
    /// path in the URL, query included: it begins with `/`, and is `/`
    /// alone where nothing follows. No header of it is named
    /// [`diverge.network`](crate::shared::mcp::KEY).
    #[serde(flatten)]
    pub head: Head,
}

impl Encode for Frame {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        serde_json::to_writer(out, self)
    }
}

impl Decode<'_> for Frame {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        crate::wire::decode::json(bytes)
    }
}
