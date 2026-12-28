//! [`AHEAD`](crate::AHEAD) frames ahead: how a reader keeps its sender
//! from outrunning it.
//!
//! Every stream on a connection — a scope's responses, a scope's
//! channel requests, a channel's responses, in either direction — is
//! paced by its reader. The rules:
//!
//! 1. Every stream opens with room for exactly [`AHEAD`](crate::AHEAD)
//!    frames.
//! 2. A sender sends a response, a channel request or a channel
//!    response only while it has room, and sending spends it. Without
//!    room the send waits ([`Window::take`]); only that stream waits, and
//!    the connection carries every other one meanwhile.
//! 3. A finish needs no room and never waits: a reader's queue holds at
//!    most [`AHEAD`](crate::AHEAD) frames and the finish behind them
//!    ([`DEPTH`]).
//! 4. The reader gives room back ([`Kind::Responses`],
//!    [`Kind::Requests`]) when its consumer TAKES a frame off the queue,
//!    not when the frame is filed, one credit for each frame taken. One
//!    frame is being worked on while up to [`AHEAD`](crate::AHEAD) more
//!    wait; that is the whole of "ahead". A credit says that and nothing
//!    else.
//! 5. A reader that reads no more sends nothing for it: its stream
//!    stays open, and its sender holds no room. What stops a sender is
//!    a cancel — see [`cancel`](crate::wire::cancel) — which is a frame
//!    of the thing it stops, and which a reader that is let go of sends
//!    of its own accord where its stream has one ([`Receiver::arm`]).
//! 6. A cancel needs no room and never waits, as a finish does not: it
//!    is not filed in a reader's queue, and is acted on where it
//!    arrives.
//! 7. A frame that arrives on a stream whose queue is full broke rule 2,
//!    and ends the connection. A credit for a stream the sender does not
//!    know — one that already ended — is nothing.
//! 8. A scope that finishes or is cancelled, a channel that is
//!    cancelled, or a connection that ends, ends every window under it,
//!    and a send waiting on one returns ([`Ended`]).
//! 9. Opening a scope is not paced: a server pulls requests by polling
//!    its session.
//! 10. A sender may wait for all its room to come back without spending
//!     any ([`Window::ready`]): all of it back, [`AHEAD`](crate::AHEAD)
//!     again, is every frame it sent on the stream taken by the reader's
//!     consumer (rule 4) — the receipt.
//!
//! Which bounds memory, everywhere: what can sit in a queue is
//! [`AHEAD`](crate::AHEAD) frames and one finish per stream, beside the
//! one its consumer is working on, and a frame of content is at most
//! [`CHUNK_SIZE`](crate::CHUNK_SIZE) and its header.

use std::sync::Arc;
use std::task::{Context, Poll};

use bytes::Bytes;
use tokio::sync::mpsc::{self, UnboundedSender, error::TryRecvError};
use tokio::sync::watch;

/// How many frames a reader's queue holds: [`AHEAD`](crate::AHEAD)
/// frames, and the finish (rule 3).
pub const DEPTH: usize = crate::AHEAD as usize + 1;

/// What a credit says, as the one byte of its payload: room for one
/// more frame, on one of the two kinds of stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Room for one more frame on the response stream the header names:
    /// channel `0` for the scope's own responses, `N` for channel `N`'s.
    Responses = 0,
    /// Room for one more channel request in the scope.
    Requests = 1,
}

impl Kind {
    /// The kind a byte names; `None` for one this revision does not.
    pub fn of(byte: u8) -> Option<Kind> {
        match byte {
            0 => Some(Kind::Responses),
            1 => Some(Kind::Requests),
            _ => None,
        }
    }
}

/// One credit to send: the stream it is for, and what it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Credit {
    /// The scope.
    pub scope: u32,
    /// The channel, in the numbering of the end sending the stream; `0`
    /// for the scope's own responses and for its channel requests.
    pub channel: u32,
    /// What it says.
    pub kind: Kind,
}

/// A cancel a reader sends when it is let go of before its stream's
/// finish (rule 5): the cancel of the scope it reads the answer of, or
/// of the one channel it reads the answer on.
///
/// The epochs are what make a late one nothing. A scope's or a
/// channel's number may be minted again once it has ended, and a cancel
/// posted from a destructor is sent whenever the connection's pump gets
/// to it; it is sent only while the scope, and the channel, are still
/// the ones it was made for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cancel {
    /// The scope the cancel is sent in.
    pub scope: u32,
    /// Which opening of that scope's number it was made for.
    pub epoch: u64,
    /// The channel it cancels, and which opening of that number it was
    /// made for; `None` for the scope's own cancel.
    pub channel: Option<(u32, u64)>,
    /// The channel request's payload that is the cancel.
    pub payload: Bytes,
}

/// What a reader posts to its connection: a credit it owes, or the
/// cancel it sends on being let go of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Post {
    /// Rule 4.
    Credit(Credit),
    /// Rule 5.
    Cancel(Cancel),
}

/// Why a send will not happen (rule 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// The scope finished; or, of one channel's window, its answer
    /// did.
    Scope,
    /// The connection ended.
    Connection,
    /// The stream's reader cancelled it: the scope, or the one channel.
    Cancelled,
}

#[derive(Debug)]
struct State {
    room: u32,
    ended: Option<Ended>,
}

/// One outgoing stream's room, shared by whoever sends on it and
/// whoever routes its credits. Cheap to clone.
#[derive(Debug, Clone)]
pub struct Window(Arc<watch::Sender<State>>);

impl Default for Window {
    fn default() -> Self {
        Window::new()
    }
}

impl Window {
    /// A stream's window as it opens: room for
    /// [`AHEAD`](crate::AHEAD) frames (rule 1).
    pub fn new() -> Self {
        Window(Arc::new(watch::Sender::new(State { room: crate::AHEAD, ended: None })))
    }

    /// Wait for room, and spend it (rule 2); or learn there is no
    /// stream (rule 8). Cancel-safe: dropped while waiting, nothing was
    /// spent.
    pub async fn take(&self) -> Result<(), Ended> {
        let mut changes = self.0.subscribe();
        loop {
            let mut verdict = None;
            self.0.send_if_modified(|state| {
                if let Some(ended) = state.ended {
                    verdict = Some(Err(ended));
                    false
                } else if state.room > 0 {
                    state.room -= 1;
                    verdict = Some(Ok(()));
                    true
                } else {
                    false
                }
            });
            if let Some(verdict) = verdict {
                return verdict;
            }
            if changes.changed().await.is_err() {
                return Err(Ended::Connection);
            }
        }
    }

    /// Wait for all the room to come back without spending any (rule
    /// 10): `true` once the stream has [`AHEAD`](crate::AHEAD) again —
    /// every frame sent on it taken — and `false` once the stream ended
    /// (rule 8), which outranks room as it does in
    /// [`take`](Self::take). Cancel-safe: nothing is spent either way.
    pub async fn ready(&self) -> bool {
        let mut changes = self.0.subscribe();
        match changes.wait_for(|state| state.room >= crate::AHEAD || state.ended.is_some()).await {
            Ok(state) => state.ended.is_none(),
            Err(_) => false,
        }
    }

    /// Why the stream ended, once it has (rule 8); `None` while it is
    /// open.
    pub fn ended(&self) -> Option<Ended> {
        self.0.borrow().ended
    }

    /// Resolves once the stream has ended (rule 8), with why: what a
    /// sender whose work has a cost of its own, a running command,
    /// waits on beside that work to stop it.
    pub async fn over(&self) -> Ended {
        let mut changes = self.0.subscribe();
        match changes.wait_for(|state| state.ended.is_some()).await {
            Ok(state) => state.ended.unwrap_or(Ended::Connection),
            Err(_) => Ended::Connection,
        }
    }

    /// A credit arrived: room for one more.
    pub fn apply(&self, _: Kind) {
        self.0.send_modify(|state| state.room += 1);
    }

    /// Rule 8. The first ending stands, and `true` is this call having
    /// been it: what lets two ends of one stream — a handler finishing
    /// it, a cancel arriving for it — settle between them which sends
    /// its finish, so that exactly one does.
    pub fn end(&self, why: Ended) -> bool {
        self.0.send_if_modified(|state| {
            let first = state.ended.is_none();
            state.ended.get_or_insert(why);
            first
        })
    }
}

/// Where a reader's credits go: the connection's outbox, and the
/// stream they name.
#[derive(Debug)]
struct Grant {
    outbox: UnboundedSender<Post>,
    scope: u32,
    channel: u32,
    requests: bool,
}

impl Grant {
    fn post(&self) {
        let kind = if self.requests { Kind::Requests } else { Kind::Responses };
        let _ = self.outbox.send(Post::Credit(Credit { scope: self.scope, channel: self.channel, kind }));
    }
}

/// Whether a whole frame is a finish: type `3` or `6`, the only two
/// that end a stream, in either direction.
fn finishes(frame: &Bytes) -> bool {
    matches!(frame.first(), Some(3 | 6))
}

/// The router's end of a reader's queue.
pub type Filer = mpsc::Sender<Bytes>;

/// A reader of one stream: whole frames, header included, in the order
/// they arrived, with its credits sent as rule 4 says.
///
/// Read with [`recv`](Self::recv), [`poll_recv`](Self::poll_recv) or
/// [`try_recv`](Self::try_recv), as a tokio receiver is. `None` is the
/// end: after the finish, or with the connection.
///
/// # Letting go of it
///
/// A reader dropped, or [`close`](Self::close)d, before its stream's
/// finish sends the cancel it was armed with ([`arm`](Self::arm)), once
/// (rule 5). One that was armed with none sends nothing: its stream
/// stays open, and its sender holds no room.
#[derive(Debug)]
pub struct Receiver {
    queue: mpsc::Receiver<Bytes>,
    grant: Grant,
    done: bool,
    cancel: Option<Cancel>,
}

impl Receiver {
    /// A reader and the router's end of it, for the stream `(scope,
    /// channel)` — its channel requests if `requests` — posting through
    /// `outbox`. Armed with no cancel.
    pub fn new(outbox: UnboundedSender<Post>, scope: u32, channel: u32, requests: bool) -> (Filer, Receiver) {
        let (filer, queue) = mpsc::channel(DEPTH);
        (filer, Receiver { queue, grant: Grant { outbox, scope, channel, requests }, done: false, cancel: None })
    }

    /// Give the reader the cancel it sends when it is let go of before
    /// its stream's finish (rule 5): the one the stream's own protocol
    /// defines for it.
    pub fn arm(&mut self, cancel: Cancel) {
        self.cancel = Some(cancel);
    }

    /// Rule 4 for a frame taken, and the end noted.
    fn took(&mut self, taken: &Option<Bytes>) {
        if self.done {
            return;
        }
        match taken {
            Some(frame) if finishes(frame) => self.done = true,
            Some(_) => self.grant.post(),
            None => self.done = true,
        }
    }

    /// Rule 5: the cancel, where there is one and the stream is not
    /// over, once.
    fn let_go(&mut self) {
        if !self.done {
            self.done = true;
            if let Some(cancel) = self.cancel.take() {
                let _ = self.grant.outbox.send(Post::Cancel(cancel));
            }
        }
    }

    /// The next frame, waiting for it.
    pub async fn recv(&mut self) -> Option<Bytes> {
        let taken = self.queue.recv().await;
        self.took(&taken);
        taken
    }

    /// The next frame, as a poll.
    pub fn poll_recv(&mut self, cx: &mut Context<'_>) -> Poll<Option<Bytes>> {
        let polled = self.queue.poll_recv(cx);
        if let Poll::Ready(taken) = &polled {
            self.took(taken);
        }
        polled
    }

    /// The next frame if one is waiting.
    pub fn try_recv(&mut self) -> Result<Bytes, TryRecvError> {
        let tried = self.queue.try_recv();
        match &tried {
            Ok(frame) => self.took(&Some(frame.clone())),
            Err(TryRecvError::Disconnected) => self.done = true,
            Err(TryRecvError::Empty) => {}
        }
        tried
    }

    /// Read nothing more: what is already queued may still be read, and
    /// nothing more is filed. Rule 5, as a drop is.
    pub fn close(&mut self) {
        self.queue.close();
        self.let_go();
    }

    /// The reader has what it came for, and lets go of the stream
    /// without stopping it: from here on a drop sends nothing. For a
    /// scope answered by one frame, whose finish follows that frame
    /// and is not waited for.
    pub fn disarm(&mut self) {
        self.cancel = None;
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        self.let_go();
    }
}

/// File a frame into a reader's queue (rule 7): `Err` if the queue was
/// full, which ends the connection; a reader that is gone takes
/// nothing, which is fine.
pub fn file(filer: &Filer, frame: Bytes) -> Result<(), Overrun> {
    match filer.try_send(frame) {
        Ok(()) | Err(mpsc::error::TrySendError::Closed(_)) => Ok(()),
        Err(mpsc::error::TrySendError::Full(_)) => Err(Overrun),
    }
}

/// A frame arrived with no room for it (rule 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overrun;

impl std::fmt::Display for Overrun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a frame arrived on a stream with no room for it")
    }
}

impl std::error::Error for Overrun {}
