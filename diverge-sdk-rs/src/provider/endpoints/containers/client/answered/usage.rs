//! How much a container is using.

use std::convert::Infallible;

use bytes::Bytes;

use super::{Answered, Refused};
use crate::wire::decode::Decode as _;
use crate::shared::containers::usage;

/// The provider's one answer to a container's memory or disk asked
/// for, whole — the count, unsupported, or why it could not be taken.
/// The frame is the answer, `Unsupported` and `Error` included:
/// nothing refuses the ask apart from what it says.
#[derive(Debug, Clone, Copy)]
pub struct Usage;

impl Answered for Usage {
    type Item = usage::response::Frame;
    type Error = usage::response::FrameError;
    type Refusal = Infallible;

    fn decode(payload: Bytes) -> Result<Result<Self::Item, Refused<Infallible>>, Self::Error> {
        usage::response::Frame::decode(&payload).map(Ok)
    }
}
