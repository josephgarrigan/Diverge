//! One scope a caller opened, and the frames that arrive in it.

use crate::wire::credit::Receiver;

/// A scope that has been opened, and the frames that will arrive in it.
///
/// What [`Handle::send_request`](super::handle::Handle::send_request)
/// gives back. The scope is open from the moment this exists — the
/// request has gone out, and the router already knows where to put what
/// comes back.
///
/// # Two streams, and why they are not one
///
/// [`response_receiver`](Self::response_receiver) is the answer to the
/// request. It ends at a finish frame and there is exactly one per
/// scope.
///
/// [`request_receiver`](Self::request_receiver) is the server asking
/// for something inside this scope — serving an image, running a civilization
/// frame, proxying Postgres. There may be none, and there may be more
/// of them than answers.
///
/// They are separate because a channel number belongs to whoever opened
/// it: the server numbers its own from zero and so does this end, so
/// the two cannot share a stream without the numbers colliding.
///
/// # Reading paces the server
///
/// Each receiver holds at most [`AHEAD`](crate::AHEAD) frames ahead of
/// its reader: the server sends another only into the room this end
/// made by taking one (see [`credit`](crate::wire::credit)). A caller
/// that stops reading stalls that stream alone.
///
/// # Letting go
///
/// The rules, which are [`cancel`](crate::wire::cancel)'s:
///
/// 1. [`response_receiver`](Self::response_receiver) dropped before the
///    scope's finish sends the request's cancel, where the request has
///    one; the server ends the scope where the cancel arrives.
/// 2. Where the request has no cancel — it answers once — nothing is
///    sent: the answer, if it still comes, is dropped where it lands.
/// 3. [`request_receiver`](Self::request_receiver) dropped sends
///    nothing. What the server asks in the scope from then on is
///    dropped where it lands, and stays unanswered until the scope
///    ends.
#[derive(Debug)]
pub struct Scope {
    /// The scope's number, chosen by this end.
    ///
    /// It is in the header of every frame belonging to this scope, in
    /// both directions. Free for reuse once the scope closes, which is
    /// the [`Handle`](super::handle::Handle)'s business rather than a
    /// caller's.
    pub scope: u32,
    /// The answer to the request, frame by frame.
    ///
    /// Whole frames, headers included, exactly as they came off the
    /// socket. Ends at the finish frame; the channel closing without
    /// one means the connection went first.
    pub response_receiver: Receiver,
    /// The requests the server makes inside this scope.
    ///
    /// Whole frames again, and the channel number in each header is the
    /// SERVER's — it is what an answer has to quote to be understood.
    pub request_receiver: Receiver,
}
