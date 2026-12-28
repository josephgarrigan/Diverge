//! One channel a provider opened inside a scope, and what comes back.

use tokio::sync::mpsc::UnboundedSender;

use super::notice::Notice;
use crate::wire::credit::Receiver;

/// A channel this end opened inside a scope, and what comes back on it.
///
/// What
/// [`ScopeHandle::send_channel_request`](super::scope_handle::ScopeHandle::send_channel_request)
/// gives back. The request has gone out, and the session is holding the
/// other end of [`response_receiver`](Self::response_receiver).
///
/// The number is this end's. The client counts its own channels
/// separately and from zero, so a client's channel `1` and this one are
/// unrelated — which is why they never share a stream.
///
/// # Read it or drop it
///
/// [`response_receiver`](Self::response_receiver) holds at most
/// [`AHEAD`](crate::AHEAD) frames ahead of its reader, and the client
/// sends another only into the room this end made by taking one (see
/// [`credit`](crate::wire::credit)). Dropping this
/// sends the client nothing — no server cancels what its client
/// answers, see [`cancel`](crate::wire::cancel) — and what the client
/// still sends on the channel is discarded where it lands.
#[derive(Debug)]
pub struct Channel {
    /// The channel's number, chosen by this end.
    ///
    /// Meaningful only inside the scope it was opened in.
    pub channel: u32,
    /// The client's answer, frame by frame.
    ///
    /// Whole frames, headers included. Ends at the finish frame; the
    /// channel closing without one means the connection went first, or
    /// the scope did.
    pub response_receiver: Receiver,
    /// The scope it belongs to, for the notice at the end.
    ///
    /// Not public, because it is not this type's to tell — a caller
    /// that wants the scope's number has the
    /// [`ScopeHandle`](super::scope_handle::ScopeHandle) it came from.
    pub(super) scope: u32,
    /// Where to say this channel is over.
    pub(super) notice_sender: UnboundedSender<Notice>,
}

impl Channel {
    /// Take every answer still to come and keep none of it, to the
    /// channel's finish.
    ///
    /// What this end does with an answer it has no more use for. The
    /// rules:
    ///
    /// 1. This end sends its client no cancel, and an answer it stopped
    ///    reading would leave the client without room, waiting. So it
    ///    goes on taking: every frame is taken as it comes, which gives
    ///    its room back, and dropped.
    /// 2. It ends where the answer does: at the channel's finish, or at
    ///    the scope's or the connection's end.
    /// 3. The client stops of its own accord, at the outcome it is
    ///    given: the answer to what it was sending for, the finish of
    ///    the other half of a pair, or the end of the scope.
    pub async fn discard(mut self) {
        while let Some(bytes) = self.response_receiver.recv().await {
            if matches!(super::answer::answer(&bytes), Some(super::answer::Answer::Finish)) {
                break;
            }
        }
    }
}

/// Tell the session the channel is over.
///
/// The same shape as
/// [`ScopeHandle`](super::scope_handle::ScopeHandle)'s, one level down
/// and for the same reason: close first, then say so, so that the
/// session's check reads as closed the moment the notice is visible.
///
/// A channel whose answer finished has already been forgotten — the
/// session drops the entry when it forwards the finish frame — so this
/// is for the other case, a caller that walked away mid-answer.
impl Drop for Channel {
    fn drop(&mut self) {
        self.response_receiver.close();
        let _ = self
            .notice_sender
            .send(Notice::Closed(self.scope, Some(self.channel)));
    }
}
