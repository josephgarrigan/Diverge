//! What the arguments may be: the image's own word.

use bytes::Bytes;

use super::{Answered, Refused};
use crate::wire::decode::Decode as _;
use crate::shared::containers::info;
use crate::shared::error::Error;

/// The image's `/.diverge/DIVERGE.md`, parsed, once — `None` when the image
/// ships none, which is a fact about the image and not a refusal —
/// or the provider's refusal: the file could not be read, is not a
/// document, or is larger than
/// [`MAX_BYTES`](info::MAX_BYTES), which is refused in this side's own
/// words, of kind `info`.
#[derive(Debug, Clone, Copy)]
pub struct Info;

impl Answered for Info {
    type Item = Option<info::Document>;
    type Error = info::response::FrameError;
    type Refusal = Error;

    fn decode(payload: Bytes) -> Result<Result<Option<info::Document>, Refused<Error>>, Self::Error> {
        Ok(match info::response::Frame::decode(&payload)? {
            info::response::Frame::Info(document) => Ok(Some(document)),
            info::response::Frame::Missing => Ok(None),
            info::response::Frame::Error(error) => Err(Refused::With(error)),
            info::response::Frame::TooLarge => Err(Refused::With(Error(serde_json::json!({
                "kind": "info",
                "error": format!("the image's document is larger than {} bytes", info::MAX_BYTES),
            })))),
        })
    }
}
