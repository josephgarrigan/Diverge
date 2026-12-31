//! The blob answer, read.

use std::convert::Infallible;

use bytes::Bytes;

use crate::provider::endpoints::containers::client::{Answered, Refused};
use crate::shared::containers::oci::blob::response;
use crate::wire::decode::{Decode as _, TooLarge};

/// One frame of a blob channel: a piece of the blob, verbatim, a view
/// into the frame it arrived in. One over the size of a piece fails.
#[derive(Debug, Clone, Copy)]
pub struct OciBlob;

impl Answered for OciBlob {
    type Item = Bytes;
    type Error = TooLarge;
    type Refusal = Infallible;

    fn decode(payload: Bytes) -> Result<Result<Bytes, Refused<Infallible>>, TooLarge> {
        let frame = response::Frame::decode(&payload)?;
        Ok(Ok(payload.slice_ref(frame.body)))
    }
}
