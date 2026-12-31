//! A request served by another civilization: the member every request of
//! the civilization's wire may carry.

use serde::{Deserialize, Serialize};

use crate::civilization::endpoints::civilizations::CivilizationId;

/// Where a request is served: through other civilizations, by the IDs of this
/// civilization's [records](crate::civilization::endpoints::civilizations) of them, and of
/// each next civilization's records in turn. Every request of the civilization's
/// wire carries this as an optional member, `relay`, an array of IDs;
/// absent, or empty, the request is served by the civilization it was sent to.
/// The rules:
///
/// 1. **The first ID is this civilization's.** A civilization that reads
///    a request with `relay` does not serve it: it takes the first ID
///    off, finds its record of that ID, and has the caller's authorizer
///    authorize the whole of the request, `relay` included.
/// 2. **The rest is the next civilization's.** It puts the request on a
///    connection to that remote, one of those it keeps to the record,
///    as the account the record names, with the first ID taken off —
///    the rest as the request's `relay`, or no `relay` where none is
///    left. The remote judges the next ID, and then the request itself,
///    as that account's: nothing of the client the civilization read it from
///    goes with it.
/// 3. **In the order it was read.** The requests a civilization reads off
///    one connection for one remote are put there in the order it read
///    them, and read there in that order, so an agent at the end of a
///    route takes the messages one client sent it in the order sent.
/// 4. **A true conduit.** It carries every frame both ways until the
///    remote finishes — the responses, the channels either side opens,
///    their responses and their finishes, byte for byte, reading none of
///    it. The scope and channel numbers are the civilization's to remap, since
///    the client's numbering and the civilization-to-civilization numbering are two
///    relationships; the client sees its own. The remote's scope ends
///    with the request: when the remote finishes it, when the client
///    cancels it, and when the client is gone; the connection it rode
///    goes on carrying whatever else is on it.
/// 5. **Each hop is what the caller meant.** An ID is the hash of what
///    its record reaches and as whom — see [`CivilizationId`] — so no civilization
///    along the route can re-point a hop: it holds the record the ID
///    names, reaching exactly that remote as exactly that account, or
///    none, and refuses.
///
/// # What a refusal looks like
///
/// A relay the civilization will not make — no record of the first ID,
/// the caller's authorizer did not authorize it, the remote could not be
/// reached — is answered as the request's own `unauthorized`,
/// `unauthorized_with_message`, `unauthorized_with_error` or `error`, the one answer every endpoint
/// has, so a client reading the endpoint's own frames reads it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(transparent)]
pub struct Relay(pub Vec<CivilizationId>);
