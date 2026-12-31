//! Whether a request is authorized, answered.

use bytes::Bytes;

use super::{Answered, Refused};
use crate::shared::containers::authorizer::response;
use crate::shared::error::Error;
use crate::wire::decode::Decode as _;

/// The program's answer, once; or why it gave none.
#[derive(Debug, Clone, Copy)]
pub struct Authorizer;

impl Answered for Authorizer {
    type Item = response::Answer;
    type Error = response::FrameError;
    type Refusal = Error;

    fn decode(payload: Bytes) -> Result<Result<Self::Item, Refused<Error>>, Self::Error> {
        Ok(match response::Frame::decode(&payload)? {
            response::Frame::Answer(answer) => Ok(answer),
            response::Frame::Error(error) => Err(Refused::With(error)),
            response::Frame::TooLarge => Err(Refused::TooLarge),
        })
    }
}
