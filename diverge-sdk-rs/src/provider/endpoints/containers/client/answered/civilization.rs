//! What the proxy answers the provider's half of a civilization connection
//! with.

use std::convert::Infallible;

use bytes::Bytes;

use super::{Answered, Refused};
use crate::wire::decode::Decode as _;
use crate::shared::containers::civilization;

/// One client frame the program sent on the connection, owned: what
/// the provider's half of the pair carries, in the order the program
/// sent them.
#[derive(Debug, Clone, Copy)]
pub struct Civilization;

impl Answered for Civilization {
    type Item = civilization::client::Owned;
    type Error = civilization::client::FrameError;
    type Refusal = Infallible;

    fn decode(payload: Bytes) -> Result<Result<civilization::client::Owned, Refused<Infallible>>, civilization::client::FrameError> {
        let frame = civilization::client::Frame::decode(&payload)?;
        Ok(Ok(civilization::client::Owned::from(frame)))
    }
}
