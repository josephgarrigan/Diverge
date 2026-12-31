//! A frame, as the bytes a payload carries.

use diverge_sdk::wire::decode::over;
use diverge_sdk::wire::encode::{Encode, Writer};

/// One frame's bytes; `None` is a frame that would not serialize,
/// which a JSON value never is.
pub fn encoded<F: Encode>(frame: &F) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    frame.encode(&mut Writer::new(&mut out)).ok()?;
    Some(out)
}

/// `frame`'s bytes, or `too_large`'s where what `frame` carries past its
/// tag is over [`MAX_VALUE_SIZE`](diverge_sdk::MAX_VALUE_SIZE). Every
/// frame that carries what the program inside produced is made here: the
/// proxy sends nothing over the limit.
pub fn fitting<F: Encode>(frame: &F, too_large: &F) -> Option<Vec<u8>> {
    let bytes = encoded(frame)?;
    match over(bytes.get(1..).unwrap_or_default()) {
        true => encoded(too_large),
        false => Some(bytes),
    }
}
