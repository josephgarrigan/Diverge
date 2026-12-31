//! Where a message's answers go.

use diverge_sdk::civilization::endpoints::agents::message::client::channel_request;
use diverge_sdk::civilization::endpoints::agents::message::server::response::Frame;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use crate::serve::logs::list::cancel;
use crate::serve::reply;

/// Where the answers to one message go, and how the asker says it
/// wants no more of them: the message's own scope, whose responses are
/// the answers and whose cancel is the asker's.
pub struct Sink<'a>(pub &'a ScopeHandle);

impl Sink<'_> {
    /// One answer.
    pub async fn send(&self, frame: &Frame) {
        reply::reply(self.0, frame).await;
    }

    /// Resolves once the answer is wanted no more: the asker
    /// cancelled, or its connection is gone. What a watch waits on
    /// beside the log.
    pub async fn cancelled(&self) {
        cancel(self.0, is_cancel).await;
    }
}

/// Whether a channel request's payload is a message's cancel.
fn is_cancel(payload: &[u8]) -> bool {
    matches!(channel_request::Frame::decode(payload), Ok(channel_request::Frame::Cancel))
}
