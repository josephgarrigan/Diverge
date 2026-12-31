//! The other end of the read loop: what a caller actually holds.

use std::collections::HashMap;
use std::fmt;
use std::pin::pin;
use std::sync::{Arc, Weak};

use bytes::Bytes;
use futures_util::SinkExt as _;
use futures_util::StreamExt as _;
use futures_util::future::{self, Either};
use futures_util::stream::SplitSink;
use tokio::sync::{Mutex, MutexGuard, watch};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use super::channel::Channel;
use super::registration::Registration;
use super::router::Router;
use super::scope::Scope;
use super::traffic::{Meter, Traffic};
use crate::wire::connection::{self, Connection};
use crate::wire::cancel::{Cancelled, Cancels, Protocol};
use crate::wire::credit::{Cancel, Credit, Ended, Post, Receiver, Window};
use crate::wire::encode::{Encode, Writer};
use crate::wire::frame::client::ClientFrame;

/// One connection's outbound half, and the way to be heard by the
/// inbound one.
///
/// Cheap to clone and shared by every clone — there is one socket
/// under here, so there is one of these however many exist.
///
/// # Why the lock is inside
///
/// What is inside is private and there is no way to get at it
/// unlocked. Which is the point: a caller that could hold the parts
/// without the lock could write half a frame and then wait, and the
/// next writer's bytes would land inside the first one's message. A
/// WebSocket forbids exactly that, and forbidding it in the type is
/// cheaper than documenting it.
///
/// The lock is [`tokio`]'s, because the guard is held across the
/// `await` that writes a frame and a [`std`] guard is not [`Send`]
/// across one.
///
/// # What it costs
///
/// One lock for the whole connection, so a caller waiting to write
/// waits behind a caller reading closures, and vice versa. Locking the
/// two fields separately would not, and it is not worth it: a closure
/// read is a queue pop, and the frame writes it would be interleaved
/// with are the thing that has to be exclusive anyway.
///
/// What must not happen is a guard held across a stream of frames. One
/// frame is the wire's unit of exclusion, and a caller holding the lock
/// for a stream of chunks is a caller who has taken the connection away
/// from everybody else until it finishes.
///
/// # What is beside the lock
///
/// What the connection has carried, how many scopes are open on it,
/// and the word that it is being closed. None of the three waits on
/// the lock: a writer stuck on a socket that takes no more holds the
/// lock for as long as it is stuck, and that is exactly when a
/// connection is asked what it carries, and told to close. See
/// [`traffic`](Self::traffic), [`open_scopes`](Self::open_scopes) and
/// [`close`](Self::close).
#[derive(Clone, Debug)]
pub struct Handle(Arc<Shared>);

/// What every clone of a [`Handle`] shares.
#[derive(Debug)]
struct Shared {
    /// The write half and its bookkeeping, behind the connection's
    /// one lock.
    inner: Mutex<HandleInner>,
    /// The connection's counters: see [`Meter`].
    meter: Arc<Meter>,
    /// `true` once the connection is being closed: what the router
    /// and every write in progress stop at.
    closing: watch::Sender<bool>,
}

impl Shared {
    /// The connection's lock.
    async fn lock(&self) -> MutexGuard<'_, HandleInner> {
        self.inner.lock().await
    }
}

impl Handle {
    /// Split a connection that has done its handshake into the handle
    /// that writes it and the [`Router`] that reads it.
    ///
    /// The router is the caller's to run, on a task of its own, for as
    /// long as the connection lasts: nothing arrives anywhere until it
    /// does, and its end is the connection's.
    ///
    /// `protocol` is the table of the requests this connection carries:
    /// what each says of cancels — see [`cancel`](crate::wire::cancel).
    /// It is what arms every reader this handle gives back with the
    /// cancel it sends when it is let go of, and what lets a cancel out
    /// without room.
    pub fn open(connection: Connection, protocol: Protocol) -> (Handle, Router) {
        let (sink, stream) = connection.split();
        let (registration_sender, registration_receiver) = mpsc::unbounded_channel();
        let (closed_sender, closed_receiver) = mpsc::unbounded_channel();
        let (windows_sender, windows_receiver) = mpsc::unbounded_channel();
        let (outbox, outbox_receiver) = mpsc::unbounded_channel();
        let meter = Arc::new(Meter::default());
        let (closing, closed) = watch::channel(false);
        let inner = HandleInner::new(sink, registration_sender, closed_receiver, windows_receiver, outbox, protocol, Arc::clone(&meter), closed.clone());
        let handle = Handle(Arc::new(Shared { inner: Mutex::new(inner), meter: Arc::clone(&meter), closing }));
        let router = Router::new(stream, registration_receiver, closed_sender, windows_sender, outbox_receiver, handle.downgrade(), meter, closed);
        (handle, router)
    }

    /// What the connection has carried since it was opened: see
    /// [`Traffic`]. Read without the connection's lock, so a write
    /// that is stuck does not hold this up.
    pub fn traffic(&self) -> Traffic {
        self.0.meter.traffic()
    }

    /// How many scopes this end has open on the connection: each
    /// counted from the request that opens it until its finish is
    /// read. None is a connection nothing is being answered on: one
    /// that may be closed and lose nothing. Read without the
    /// connection's lock.
    pub fn open_scopes(&self) -> usize {
        self.0.meter.scopes()
    }

    /// Close the connection, whoever else holds a clone of this
    /// handle. The rules:
    ///
    /// 1. **It waits on nothing.** The word is said at once: the
    ///    router stops reading and returns, a write in progress
    ///    stops where it is, and every send from then on is refused
    ///    as a connection that ended refuses one.
    /// 2. **The socket goes when the write half does**, which is as
    ///    soon as the connection's lock is free: taken out and
    ///    dropped on a task of its own, so a clone held somewhere
    ///    keeps no socket open.
    /// 3. **Whatever was open on it ends as on a connection lost.**
    ///    Nothing is finished or cancelled first: a caller that
    ///    means to end what it opened does so before it closes.
    /// 4. **Once.** A second close changes nothing.
    pub fn close(&self) {
        if self.0.closing.send_replace(true) {
            return;
        }
        let shared = Arc::clone(&self.0);
        tokio::spawn(async move { drop(shared.lock().await.sink.take()) });
    }

    /// A handle that does not keep the connection: what the router's
    /// credit pump holds, so that the handles callers hold are what
    /// keep it open.
    pub(super) fn downgrade(&self) -> WeakHandle {
        WeakHandle(Arc::downgrade(&self.0))
    }

    /// Send one credit (see [`credit`](crate::wire::credit)).
    pub(super) async fn send_credit(&self, credit: Credit) -> Result<(), SendError> {
        self.0
            .lock()
            .await
            .send_frame(ClientFrame::Credit { scope: credit.scope, channel: credit.channel, kind: credit.kind as u8 })
            .await
    }

    /// Send the cancel a reader posted on being let go of, if what it
    /// cancels is still open — see [`HandleInner::send_cancel`].
    pub(super) async fn send_cancel(&self, cancel: Cancel) -> Result<(), SendError> {
        self.0.lock().await.send_cancel(cancel).await
    }

    /// Open a scope, and send the request that opens it.
    ///
    /// Comes back with the scope's number and the two receivers its
    /// frames will arrive on. See [`Scope`].
    ///
    /// The payload is written as given, tag and all. This layer does
    /// not know what a request says and does not need to — see
    /// [`ClientRequest`](crate::provider::endpoints::ClientRequest) for what
    /// it could be, and [`endpoints`](crate::provider::endpoints) for what each
    /// one means.
    ///
    /// Holds the lock for the whole call, which is what makes it safe
    /// to call from anywhere: minting a number, claiming it, and
    /// writing the frame that spends it are one indivisible act. Two
    /// callers racing here would otherwise be two callers with the same
    /// scope.
    ///
    /// # [`AHEAD`](crate::AHEAD) frames ahead
    ///
    /// The two receivers it comes back with hold at most
    /// [`AHEAD`](crate::AHEAD) frames ahead of their reader, and the
    /// server sends another only into the room taking one made (see
    /// [`credit`](crate::wire::credit)). A caller that stops reading
    /// stalls that stream and nothing else.
    ///
    /// # Letting go
    ///
    /// Where the request has a cancel, the [`Scope`]'s
    /// [`response_receiver`](Scope::response_receiver) is armed with it:
    /// dropped before the scope's finish, it sends the cancel, and the
    /// server ends the scope. See [`cancel`](crate::wire::cancel).
    pub async fn send_request(
        &self,
        payload: &[u8],
    ) -> Result<Scope, SendError> {
        sendable(payload)?;
        self.0.lock().await.send_request(payload).await
    }

    /// Open a channel inside a scope, and send the request that opens
    /// it.
    ///
    /// `None` if that scope is not open. Which is a race a caller
    /// cannot always avoid — a scope ends when its finish frame
    /// arrives, and that can happen between reading the last response
    /// and asking for a channel — so it is an answer rather than a
    /// panic. Nothing was sent when it comes back, and it arrives as
    /// [`SendError::Scope`] rather than as a failure of the
    /// connection — the socket is fine and other scopes on it are
    /// unaffected.
    ///
    /// The payload is written as given, tag and all. This layer does
    /// not know what a channel request says; see
    /// [`endpoints`](crate::provider::endpoints) for who does.
    ///
    /// # One receiver, not two
    ///
    /// A channel this end opened has one thing coming back on it, so
    /// [`Channel`] carries one receiver where [`Scope`] carries two.
    /// There is no nesting: what the server opens arrives on the
    /// scope's own [`request_receiver`](Scope::request_receiver),
    /// whichever channel of this end's it was prompted by.
    ///
    /// # Room, and cancels
    ///
    /// The rules:
    ///
    /// 1. A channel request waits for the scope's room for one, and
    ///    spends it (see [`credit`](crate::wire::credit)).
    /// 2. A channel request that is one of the scope's cancels waits
    ///    for nothing and spends nothing.
    /// 3. A scope's cancel sent here ends this end's windows under the
    ///    scope: every later send in it returns [`SendError::Scope`],
    ///    and nothing is sent. The scope's finish follows from the
    ///    server.
    /// 4. Where the channel opened has a cancel of its own, the
    ///    [`Channel`]'s receiver is armed with it: dropped before the
    ///    channel's finish, it sends that cancel.
    /// 5. Room spent is a frame owed: from the moment the room is
    ///    taken, the request is written whether or not its caller
    ///    still waits. A caller let go of in between would
    ///    otherwise take the room with it, and every later channel
    ///    request in the scope would wait for room that never comes
    ///    back. A request written for a caller that is gone has its
    ///    [`Channel`] dropped, which sends its cancel by rule 4.
    pub async fn send_channel_request(
        &self,
        scope: u32,
        payload: &[u8],
    ) -> Result<Channel, SendError> {
        sendable(payload)?;
        // The room is waited for unlocked: one stream waiting must not
        // take the connection from every other.
        let (asked, cancel) = self.0.lock().await.asked(scope, payload)?;
        // Rule 2.
        if !cancel && let Err(ended) = asked.take().await {
            return Err(SendError::ended(ended));
        }
        // Rule 5.
        let (inner, payload) = (Arc::clone(&self.0), payload.to_vec());
        owed(tokio::spawn(async move { inner.lock().await.send_channel_request(scope, &payload).await })).await
    }

    /// Answer, on a channel the server opened.
    ///
    /// The scope and the channel are quoted from the request being
    /// answered — both are in the header of the frame that arrived on
    /// [`Scope::request_receiver`], and the channel is in the SERVER's
    /// numbering, which is why it has to be quoted rather than chosen.
    ///
    /// Any number of these, including none, and then exactly one
    /// [`send_channel_response_finish`](Self::send_channel_response_finish).
    /// Nothing else ends the answer but the end of its scope: a slow one
    /// is not a finished one.
    ///
    /// # Nothing comes back on the channel
    ///
    /// So there is nothing to register. This end did not open it, and a
    /// channel carries one side's answer to the other side's request —
    /// the request already arrived, and this is the answer going the
    /// other way.
    ///
    /// # What the answer here means
    ///
    /// Whether the frame went out, and if not, which of the three
    /// things went wrong — see [`SendError`]. Any of them says no later
    /// frame will go out either, which is the whole of its use: a
    /// caller streaming an answer stops rather than encoding the rest
    /// of it for a socket that is not listening.
    ///
    /// Two of the three are the ways an answer becomes pointless. The
    /// connection is gone — nothing more will reach anybody. Or the
    /// SCOPE is gone: a provider that finished it has already dropped
    /// everything under it, so a frame naming it would be discarded on
    /// arrival.
    ///
    /// The CHANNEL is not checked, and cannot be. Those numbers are the
    /// server's and this end tracks only the ones it mints, so a
    /// misquoted channel is a frame the server discards and this end
    /// never hears about. The scope is different: this end chose it, so
    /// it knows when it is over.
    pub async fn send_channel_response(
        &self,
        scope: u32,
        channel: u32,
        payload: &[u8],
    ) -> Result<(), SendError> {
        let window = self.0.lock().await.answer(scope, channel)?;
        if let Err(ended) = window.take().await {
            return Err(SendError::ended(ended));
        }
        // Room spent is a frame owed, as for a channel request.
        let (inner, payload) = (Arc::clone(&self.0), payload.to_vec());
        owed(tokio::spawn(async move { inner.lock().await.send_channel_response(scope, channel, &payload).await })).await
    }

    /// Resolves once this end's answer on the server's channel
    /// `channel` in `scope` is over before its own finish: the scope
    /// finished, this end cancelled it, or the connection ended — or
    /// at once for a channel this end does not hold. What an answer
    /// that follows a source of its own waits on beside that source,
    /// so that it ends with its scope however quiet the source is. No
    /// server cancels an answer (see [`cancel`](crate::wire::cancel)):
    /// while the scope is open, the answer is wanted.
    pub async fn answer_over(&self, scope: u32, channel: u32) {
        let window = self.0.lock().await.answer(scope, channel);
        if let Ok(window) = window {
            window.over().await;
        }
    }

    /// End an answer on a channel the server opened.
    ///
    /// One frame, no payload, and the channel is over. The far side
    /// learns the answer is complete here and nowhere else — the same
    /// rule this end relies on when it reads
    /// [`Scope::response_receiver`].
    ///
    /// Send it even for an answer that carried nothing. An empty answer
    /// and an answer still coming are the same thing until this arrives.
    ///
    /// Answers on the same terms as
    /// [`send_channel_response`](Self::send_channel_response) — though
    /// there is rarely anything to do about a failure here, since this
    /// is the last thing an answer had to say.
    pub async fn send_channel_response_finish(
        &self,
        scope: u32,
        channel: u32,
    ) -> Result<(), SendError> {
        self.0
            .lock()
            .await
            .send_channel_response_finish(scope, channel)
            .await
    }
}

/// What a [`Handle`] is a handle to.
///
/// What a stream's room was spent on, written on a task of its own,
/// the connection's lock and the write included: whether or not the
/// caller still waits, so that letting go of the caller cannot leave
/// the room spent and the frame unwritten. A task that did not finish
/// is the runtime ending, and the connection with it.
async fn owed<T>(write: tokio::task::JoinHandle<Result<T, SendError>>) -> Result<T, SendError> {
    write.await.unwrap_or(Err(SendError::Router))
}

/// A [`Router`](super::router::Router) is a task that runs; this is
/// what the callers share. Between them they own one socket, split down
/// the middle: the router reads and this writes, and the two channels
/// here are how the writing side arranges to be told what the reading
/// side found.
///
/// # Why the pair is not one type
///
/// Because a [`Sink`](futures_util::Sink) needs `&mut`, and a read loop
/// needs to run forever. One type holding both would have to be locked
/// for the duration of the loop, and nothing could write while it ran —
/// see [`connection`](crate::wire::connection) for why that `&mut` is a wire
/// requirement and not an implementation detail.
///
/// Splitting is what makes both possible at once, and splitting is what
/// makes the channels necessary: the halves cannot see each other's
/// state, so anything one needs from the other travels as a message.
///
/// # Why it is behind a lock and not an [`Arc`] alone
///
/// Two of the three fields need `&mut` to be used at all: writing to a
/// [`Sink`](futures_util::Sink) needs one, and so does receiving on an
/// [`UnboundedReceiver`]. A shared reference gives neither, so sharing
/// without a lock would be sharing something nobody can use.
///
/// # What it knows that the router does not
///
/// Which numbers are taken. The router has a map of the same scopes and
/// it is not the same map: the router's says where frames GO, and this
/// one says which numbers are SPOKEN FOR. Only this side can keep the
/// second, because only this side mints them — the client chooses every
/// scope and every channel it opens, which is what makes one minter
/// enough and collisions this end's fault when they happen.
#[derive(Debug)]
struct HandleInner {
    /// The write half of the connection.
    ///
    /// Every frame this end sends goes out here, in order, one at a
    /// time. Which is not a queue discipline anybody chose: a WebSocket
    /// forbids interleaving the fragments of two messages, so one
    /// writer at a time is the wire's rule.
    ///
    /// Which is what sets the granularity of the lock around all of
    /// this: exclusive for one frame, never for a stream of them. A
    /// caller holding it across a stream of chunks would be the
    /// connection's only user until it finished.
    ///
    /// `None` once the connection was closed: see
    /// [`Handle::close`].
    sink: Option<SplitSink<Connection, Bytes>>,
    /// The connection's counters: see [`Meter`].
    meter: Arc<Meter>,
    /// `true` once the connection is being closed.
    closing: watch::Receiver<bool>,
    /// Where to say that frames are coming, before sending the request
    /// that causes them.
    ///
    /// The order matters and it is this way round. A registration that
    /// went out after its request would be racing the answer, and the
    /// router would have nowhere to put a frame that beat it — see
    /// [`Registration`].
    ///
    /// Unbounded, so that arranging never blocks. A registration that
    /// waited behind a full queue would be a request whose answers
    /// arrive before anywhere exists to put them.
    registration_sender: UnboundedSender<Registration>,
    /// Where the router says an entry is gone.
    ///
    /// `(scope, channel)`, `None` for a whole scope. It arrives after
    /// the finish frame it followed, and it is not that frame's
    /// duplicate: the finish tells whoever was reading that stream that
    /// the stream is over, and this tells whoever is minting numbers
    /// that the number is free.
    closed_receiver: UnboundedReceiver<(u32, Option<u32>)>,
    /// Where the router hands over the window of each channel the
    /// server opens, before the request is filed.
    windows_receiver: UnboundedReceiver<(u32, u32, Window)>,
    /// Where this end's readers post the credits they owe, and the
    /// cancels they send on being let go of.
    outbox: UnboundedSender<Post>,
    /// What each request says of cancels, by its payload.
    protocol: Protocol,
    /// Where the next opening's epoch comes from: one per scope and per
    /// channel opened, never repeated, so that a cancel made for one
    /// opening of a number is not sent for a later one.
    epochs: u64,
    /// Where the next scope number comes from.
    ///
    /// Nobody else mints one, on this connection or anywhere: a scope
    /// belongs to the client that opened it, and the numbers are only
    /// ever compared with the ones in [`scopes`](Self::scopes).
    ///
    /// What happens at the top is not decided. A `u32` that wraps
    /// arrives back at numbers that may still be open, and the counter
    /// alone cannot tell — the map beside it can.
    scope_counter: u32,
    /// The scopes this end has open, by number.
    ///
    /// Not the router's map, though it holds the same numbers. That one
    /// says where a frame goes; this one says what has been handed out
    /// and not yet taken back, which is the question a minter asks and
    /// a router never does.
    ///
    /// An entry leaves when the router says its scope closed — that
    /// message exists for this map.
    ///
    /// `(channel_counter, channels)`: where the next channel number in
    /// that scope comes from, and which ones are open. The counter is
    /// per scope because a channel number is only ever read alongside
    /// the scope in the same frame header — two scopes both using
    /// channel `1` are two different channels, and neither has to know
    /// about the other.
    ///
    /// A set for the channels, because there is nothing to store
    /// against them. What arrives on one goes to a receiver the router
    /// holds, so the only fact this side keeps is that the number is in
    /// use.
    scopes: HashMap<u32, Open>,
    /// Where a frame is built, before it is handed to the socket.
    ///
    /// One buffer for the whole connection, which the lock is what
    /// makes possible: a frame is encoded and copied out before the
    /// guard is released, so no two builders ever overlap in it. It
    /// grows to the largest frame this connection has sent and stops.
    ///
    /// The copy at the end is not avoidable. A
    /// [`Sink`](futures_util::Sink) of [`Bytes`] takes ownership of
    /// what it sends, and this buffer is not giving up ownership — that
    /// is the whole point of it.
    ///
    /// What it saves is the growth. A fresh [`Vec`] per frame
    /// reallocates its way up from nothing every time, copying at each
    /// step; this reallocates once ever and pays one exact-size copy
    /// per frame.
    buffer: Vec<u8>,
}

impl HandleInner {
    /// The same three parts, in the same order.
    ///
    /// Matching [`Handle::new`] because it is the one caller: the
    /// wrapper decides what a `Handle` is made of, and this decides
    /// nothing — there is no argument it could take that the public one
    /// does not already have to be given.
    ///
    /// The bookkeeping is not among them. A connection starts with no
    /// scopes open and its first at `0`, and there is no other answer a
    /// caller could give: a number already handed out is a number this
    /// end handed out, and this end is what is being made.
    fn new(
        sink: SplitSink<Connection, Bytes>,
        registration_sender: UnboundedSender<Registration>,
        closed_receiver: UnboundedReceiver<(u32, Option<u32>)>,
        windows_receiver: UnboundedReceiver<(u32, u32, Window)>,
        outbox: UnboundedSender<Post>,
        protocol: Protocol,
        meter: Arc<Meter>,
        closing: watch::Receiver<bool>,
    ) -> Self {
        HandleInner {
            sink: Some(sink),
            meter,
            closing,
            registration_sender,
            closed_receiver,
            windows_receiver,
            outbox,
            protocol,
            epochs: 0,
            scope_counter: 0,
            scopes: HashMap::new(),
            buffer: Vec::new(),
        }
    }

    /// Open a scope, and send the request that opens it.
    ///
    /// In order: take back what has closed, mint a number nothing else
    /// is using, say where its frames go, and send the frame. The
    /// middle two are the ones that cannot be reordered — a request
    /// that went out before its registration would be a request whose
    /// answer has nowhere to land.
    ///
    /// # What a failed send does
    ///
    /// Says so, and hands back no [`Scope`] at all. A scope whose
    /// request never went out is one nothing will ever answer, and
    /// returning one anyway would have left a caller waiting on
    /// receivers that close only when the read half notices the same
    /// thing — which on a half-open connection is not soon.
    ///
    /// The number is minted and the registration is made before the
    /// write, since the order cannot be reversed without a request
    /// whose answers have nowhere to land. A failed write takes both
    /// back: the number is freed here, and the router is told to forget
    /// the registration — a transport that refused one message may go on
    /// carrying others.
    ///
    /// There is no failed encode. A frame is a header and a payload
    /// this crate never looks at, so encoding one is
    /// [`Infallible`](std::convert::Infallible) and says so in the
    /// type.
    async fn send_request(
        &mut self,
        payload: &[u8],
    ) -> Result<Scope, SendError> {
        self.take_back();
        let cancels = (self.protocol)(payload);
        let (scope, epoch) = self.mint_scope(cancels);
        let (response_filer, mut response_receiver) = Receiver::new(self.outbox.clone(), scope, 0, false);
        if let Some(payload) = cancels.of_scope() {
            response_receiver.arm(Cancel { scope, epoch, channel: None, payload });
        }
        let (request_filer, request_receiver) = Receiver::new(self.outbox.clone(), scope, 0, true);
        let asked = self.scopes.get(&scope).map(|open| open.asked.clone()).unwrap_or_default();
        self.registration_sender
            .send(Registration::Scope {
                scope,
                response_filer,
                request_filer,
                asked,
            })
            .map_err(|_| SendError::Router)?;
        if let Err(error) = self.send_frame(ClientFrame::Request { scope, payload }).await {
            self.scopes.remove(&scope);
            self.meter.closed();
            let _ = self.registration_sender.send(Registration::Forget { scope, channel: None });
            return Err(error);
        }
        Ok(Scope {
            scope,
            response_receiver,
            request_receiver,
        })
    }

    /// Open a channel inside a scope, and send the request that opens
    /// it.
    ///
    /// The same order as [`send_request`](Self::send_request) and for
    /// the same reasons: take back what has closed, mint, register,
    /// send. What differs is that the scope is given rather than minted
    /// — so it can be missing, which is the one failure this can report
    /// before touching the wire.
    ///
    /// It is the only failure. Encoding a frame cannot fail — a header
    /// and a payload nobody reads — so a scope that is open is a
    /// request that goes out.
    async fn send_channel_request(
        &mut self,
        scope: u32,
        payload: &[u8],
    ) -> Result<Channel, SendError> {
        self.take_back();
        self.epochs += 1;
        let epoch = self.epochs;
        let open = self.scopes.get_mut(&scope).ok_or(SendError::Scope)?;
        if open.cancelled {
            return Err(SendError::Scope);
        }
        let channel = mint_channel(open, epoch);
        let (response_filer, mut response_receiver) = Receiver::new(self.outbox.clone(), scope, channel, false);
        match open.cancels.recognize(payload) {
            // Rule 3 of `Handle::send_channel_request`.
            Some(Cancelled::Scope) => open.cancel(),
            Some(Cancelled::Channel(_)) => {}
            // Rule 4.
            None => {
                if let Some(payload) = open.cancels.of_channel(payload, channel) {
                    response_receiver.arm(Cancel { scope, epoch: open.epoch, channel: Some((channel, epoch)), payload });
                }
            }
        }
        self.registration_sender
            .send(Registration::Channel {
                scope,
                channel,
                response_filer,
            })
            .map_err(|_| SendError::Router)?;
        let sent = self
            .send_frame(ClientFrame::ChannelRequest {
                scope,
                channel,
                payload,
            })
            .await;
        if let Err(error) = sent {
            if let Some(open) = self.scopes.get_mut(&scope) {
                open.channels.remove(&channel);
            }
            let _ = self.registration_sender.send(Registration::Forget { scope, channel: Some(channel) });
            return Err(error);
        }
        Ok(Channel { channel, response_receiver })
    }

    /// Answer, on a channel the server opened.
    ///
    /// One frame and nothing else — no minting, no registration, no
    /// bookkeeping. A channel this end did not open leaves nothing here
    /// to keep, and the numbers are the server's; see
    /// [`Handle::send_channel_response`] for why neither is checked.
    async fn send_channel_response(
        &mut self,
        scope: u32,
        channel: u32,
        payload: &[u8],
    ) -> Result<(), SendError> {
        if !self.holds(scope) {
            return Err(SendError::Scope);
        }
        self.send_frame(ClientFrame::ChannelResponse {
            scope,
            channel,
            payload,
        })
        .await
    }

    /// End an answer on a channel the server opened.
    ///
    /// As above, with no payload. What makes it the last frame is the
    /// type, which the far side reads off the header.
    async fn send_channel_response_finish(
        &mut self,
        scope: u32,
        channel: u32,
    ) -> Result<(), SendError> {
        if !self.holds(scope) {
            return Err(SendError::Scope);
        }
        if let Some(open) = self.scopes.get_mut(&scope) {
            open.answers.remove(&channel);
        }
        let _ = self.registration_sender.send(Registration::Answered { scope, channel });
        self.send_frame(ClientFrame::ChannelResponseFinish { scope, channel })
            .await
    }

    /// The scope's room for channel requests; [`SendError::Scope`] if it
    /// is not open.
    fn asked(&mut self, scope: u32, payload: &[u8]) -> Result<(Window, bool), SendError> {
        self.take_back();
        let open = self.scopes.get(&scope).filter(|open| !open.cancelled).ok_or(SendError::Scope)?;
        Ok((open.asked.clone(), open.cancels.recognize(payload).is_some()))
    }

    /// Send the cancel a reader posted when it was let go of before
    /// its stream's finish.
    ///
    /// The rules:
    ///
    /// 1. A cancel whose scope is no longer the one it was made for —
    ///    finished, or its number opened again — is not sent.
    /// 2. A scope's cancel is sent once: one already sent, by a caller
    ///    or by another reader, is not sent again.
    /// 3. A channel's cancel whose channel is no longer the one it was
    ///    made for — finished, or its number opened again — is not
    ///    sent.
    /// 4. Otherwise it is sent as a channel request of its own, without
    ///    room. Nobody reads its answer, which is its finish alone.
    async fn send_cancel(&mut self, cancel: Cancel) -> Result<(), SendError> {
        self.take_back();
        self.epochs += 1;
        let epoch = self.epochs;
        // Rules 1 and 2.
        let Some(open) = self.scopes.get_mut(&cancel.scope).filter(|open| open.epoch == cancel.epoch && !open.cancelled) else {
            return Ok(());
        };
        match cancel.channel {
            // Rule 3.
            Some((channel, opened)) => {
                if open.channels.get(&channel) != Some(&opened) {
                    return Ok(());
                }
            }
            None => open.cancel(),
        }
        // Rule 4.
        let channel = mint_channel(open, epoch);
        let (response_filer, _) = Receiver::new(self.outbox.clone(), cancel.scope, channel, false);
        self.registration_sender.send(Registration::Channel { scope: cancel.scope, channel, response_filer }).map_err(|_| SendError::Router)?;
        self.send_frame(ClientFrame::ChannelRequest { scope: cancel.scope, channel, payload: &cancel.payload }).await
    }

    /// The room on a channel the server opened. A scope that is not
    /// open, or a channel the server never opened in it, is
    /// [`SendError::Scope`]: nothing the server would read.
    fn answer(&mut self, scope: u32, channel: u32) -> Result<Window, SendError> {
        self.take_back();
        self.scopes.get(&scope).filter(|open| !open.cancelled).and_then(|open| open.answers.get(&channel).cloned()).ok_or(SendError::Scope)
    }

    /// Whether this end still has that scope.
    ///
    /// Takes back what the router has closed first, so the answer is as
    /// current as anything here can be — a scope the router finished
    /// between one frame and the next is gone by the time this is
    /// asked.
    ///
    /// It is not a guarantee, and cannot be. A finish may be in flight
    /// while this returns `true`, and the frame that follows will be
    /// discarded on arrival. What it does is stop the case that
    /// matters: an answer that goes on being written long after the
    /// thing it was answering ended.
    fn holds(&mut self, scope: u32) -> bool {
        self.take_back();
        self.scopes.get(&scope).is_some_and(|open| !open.cancelled)
    }

    /// Build one frame and write it.
    ///
    /// Every frame this end sends goes through here, which is what
    /// keeps the buffer's protocol in one place: clear, encode, copy
    /// out, write. Cleared and not merely reused because a
    /// [`Writer`] appends from wherever the buffer already ends, so an
    /// uncleared one would send the last frame with this one glued to
    /// its back.
    ///
    /// Answers with what the socket said rather than discarding it.
    /// The old reasoning — that a failure means the connection is gone
    /// and every receiver on it is about to close anyway — was true of
    /// the common case and wrong twice over. A caller writing a STREAM
    /// of frames would go on encoding into a socket that stopped taking
    /// them, and a transport that refuses one MESSAGE is not the same
    /// news as one that has died, though both arrive here.
    async fn send_frame(
        &mut self,
        frame: ClientFrame<'_>,
    ) -> Result<(), SendError> {
        self.buffer.clear();
        frame
            .encode(&mut Writer::new(&mut self.buffer))
            .unwrap_or_else(|error| match error {});
        let bytes = Bytes::copy_from_slice(&self.buffer);
        let written = bytes.len();
        // A connection that was closed takes nothing: refused as one
        // whose router is gone, which it is.
        let (Some(sink), false) = (self.sink.as_mut(), *self.closing.borrow()) else {
            return Err(SendError::Router);
        };
        let mut closing = self.closing.clone();
        let told = pin!(async move {
            let _ = closing.wait_for(|closed| *closed).await;
        });
        match future::select(pin!(sink.send(bytes)), told).await {
            Either::Left((sent, _)) => {
                sent.map_err(SendError::Connection)?;
                self.meter.wrote(written);
                Ok(())
            }
            // The close does not wait for a write that is stuck.
            Either::Right(_) => Err(SendError::Router),
        }
    }

    /// Drop every scope and channel the router says is finished.
    ///
    /// The queue is emptied rather than sampled, and it is emptied
    /// before minting, because what it holds is exactly the numbers
    /// that are free again. A mint that ran first would skip over them
    /// and hand out a larger number for no reason.
    ///
    /// A closure for a scope that is already gone, or a channel inside
    /// one, is nothing to do. Both mean the same thing, which is that
    /// the number is not in use.
    fn take_back(&mut self) {
        while let Ok((scope, channel, window)) = self.windows_receiver.try_recv() {
            if let Some(open) = self.scopes.get_mut(&scope) {
                open.answers.insert(channel, window);
            }
        }
        while let Ok((scope, channel)) = self.closed_receiver.try_recv() {
            match channel {
                None => {
                    self.scopes.remove(&scope);
                }
                Some(channel) => {
                    if let Some(open) = self.scopes.get_mut(&scope) {
                        open.channels.remove(&channel);
                    }
                }
            }
        }
    }

    /// Take the next free scope number, and claim it.
    ///
    /// Counts up and steps over anything open, wrapping at the top
    /// rather than stopping there. Which is why the counter is not
    /// enough on its own: after a wrap the numbers below it may still
    /// be in use, and only the map knows.
    ///
    /// It claims as it returns, because a number that was minted and
    /// not recorded is a number the next call will mint again.
    ///
    /// Never returns if all four billion are open. That is not a case
    /// worth handling — it is a client holding four billion scopes,
    /// which the map itself could not fit in memory.
    fn mint_scope(&mut self, cancels: Cancels) -> (u32, u64) {
        self.epochs += 1;
        let epoch = self.epochs;
        loop {
            self.scope_counter = self.scope_counter.wrapping_add(1);
            let scope = self.scope_counter;
            if !self.scopes.contains_key(&scope) {
                self.scopes.insert(scope, Open { counter: 0, channels: HashMap::new(), asked: Window::new(), answers: HashMap::new(), cancels, epoch, cancelled: false });
                self.meter.opened();
                return (scope, epoch);
            }
        }
    }
}

/// Take the next free channel number in one scope, and claim it.
///
/// [`mint_scope`](HandleInner::mint_scope) one level down, with the
/// same wrap for the same reason. Each is claimed with the epoch of
/// its opening.
///
/// A free function because a scope's state is a
/// `(counter, channels)` pair rather than a type — two numbers with
/// nothing to hold them together but the entry they live in.
fn mint_channel(open: &mut Open, epoch: u64) -> u32 {
    loop {
        open.counter = open.counter.wrapping_add(1);
        if !open.channels.contains_key(&open.counter) {
            open.channels.insert(open.counter, epoch);
            return open.counter;
        }
    }
}

/// One scope this end has open: where its next channel number comes
/// from, which are open and the epoch each was opened at, its room for
/// channel requests, its room on each channel the server opened in it,
/// what its request says of cancels, the epoch it was opened at, and
/// whether this end has sent its cancel.
#[derive(Debug)]
struct Open {
    counter: u32,
    channels: HashMap<u32, u64>,
    asked: Window,
    answers: HashMap<u32, Window>,
    cancels: Cancels,
    epoch: u64,
    cancelled: bool,
}

impl Open {
    /// This end sent the scope's cancel: nothing more is sent in it,
    /// and whatever waited to send returns.
    fn cancel(&mut self) {
        self.cancelled = true;
        self.asked.end(Ended::Cancelled);
        for window in self.answers.values() {
            window.end(Ended::Cancelled);
        }
    }
}

/// A [`Handle`] that does not keep its connection open.
#[derive(Debug, Clone)]
pub struct WeakHandle(Weak<Shared>);

impl WeakHandle {
    /// The handle, while any other is held.
    pub fn upgrade(&self) -> Option<Handle> {
        self.0.upgrade().map(Handle)
    }
}

/// Why a frame did not go out.
///
/// Nothing in [`Handle`] discards a send. Every one of them answers,
/// and there are exactly three things the answer can be — which is the
/// point of a type rather than a bool: what a caller does about them
/// differs.
///
/// # Two are the connection and one is not
///
/// [`Connection`](Self::Connection) and [`Router`](Self::Router) both
/// mean this socket is finished, from the two ends of it. Everything on
/// it is over, and a caller that has other scopes open will hear the
/// same about those.
///
/// [`Scope`](Self::Scope) is one scope and says nothing about the rest.
/// A provider finished it, or it was never opened here; either way the
/// connection is fine and other work on it carries on.
#[derive(Debug)]
pub enum SendError {
    /// The write failed.
    ///
    /// Carries what the socket said, because the two are not all alike.
    /// A connection that closed and a message the transport refuses to
    /// carry — one over its configured maximum, say — arrive here
    /// together, and only one of them is worth retrying differently.
    ///
    /// Neither is worth retrying the same way. A WebSocket that has
    /// errored is done, so this is a reason to stop rather than a
    /// reason to try again.
    Connection(connection::Error),
    /// The reading half is gone.
    ///
    /// A registration had nowhere to go, which means the
    /// [`Router`] has been dropped and nothing
    /// arranged here would be routed anywhere. The frame is not sent:
    /// a request whose answers have nowhere to land is worse than one
    /// that was never made.
    ///
    /// In practice this and [`Connection`](Self::Connection) arrive
    /// together, from opposite ends — the router stops when the socket
    /// does. They are separate because they are detected separately,
    /// and because a router dropped deliberately is a thing a caller
    /// can do.
    Router,
    /// This end has no such scope open.
    ///
    /// Either it never did, or a provider finished it and the router
    /// has said so, or this end sent its cancel. Nothing was sent, and
    /// nothing about the connection is wrong — other scopes on it are
    /// unaffected.
    ///
    /// It is the answer worth acting on rather than logging: a caller
    /// still writing an answer into a scope that ended should stop
    /// writing it, and can carry on doing everything else.
    Scope,
    /// The request is over [`MAX_VALUE_SIZE`](crate::MAX_VALUE_SIZE).
    ///
    /// Nothing was sent, and nothing about the connection or the scope is
    /// wrong: the far end would have refused it, and is spared the bytes.
    TooLarge,
}

/// Whether a request's payload may go out: its tag, and then at most one
/// value of [`MAX_VALUE_SIZE`](crate::MAX_VALUE_SIZE).
fn sendable(payload: &[u8]) -> Result<(), SendError> {
    match payload.get(1..) {
        Some(value) if crate::wire::decode::over(value) => Err(SendError::TooLarge),
        _ => Ok(()),
    }
}

impl SendError {
    /// A window's ending, as a send's: the scope's, or the connection's
    /// seen from the router's end.
    fn ended(ended: Ended) -> Self {
        match ended {
            Ended::Scope | Ended::Cancelled => SendError::Scope,
            Ended::Connection => SendError::Router,
        }
    }
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SendError::Connection(error) => {
                write!(f, "frame did not go out: {error}")
            }
            SendError::Router => {
                f.write_str("the reading half is gone, so nothing was sent")
            }
            SendError::Scope => f.write_str("that scope is not open"),
            SendError::TooLarge => write!(f, "the request is over {} bytes, so nothing was sent", crate::MAX_VALUE_SIZE),
        }
    }
}

impl std::error::Error for SendError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SendError::Connection(error) => Some(error),
            SendError::Router | SendError::Scope | SendError::TooLarge => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::wire::credit::Kind;
    use crate::wire::frame::server::ServerFrame;

    /// A credit for the scope's channel requests, as the server sends it.
    fn credit(scope: u32) -> Bytes {
        let mut payload = Vec::new();
        let _ = ServerFrame::Credit { scope, channel: 0, kind: Kind::Requests as u8 }.encode(&mut Writer::new(&mut payload));
        Bytes::from(payload)
    }

    /// A channel request let go of after it took its scope's room, and
    /// before its frame was written, is written all the same, so the
    /// scope's room comes back when the server takes it: the next
    /// channel request in the scope is sent.
    #[tokio::test]
    async fn a_channel_request_let_go_of_gives_its_room_back() {
        let (peer, incoming) = mpsc::unbounded_channel::<Bytes>();
        let (outgoing, mut sent) = mpsc::unbounded_channel::<Bytes>();
        let (handle, router) = Handle::open(Connection::Local { incoming, outgoing }, crate::wire::cancel::none);
        tokio::spawn(router.run());
        let scope = handle.send_request(b"open").await.expect("a scope").scope;
        assert!(sent.recv().await.is_some(), "the scope's request");
        // The scope's room spent, by requests the server has not taken
        // yet.
        for _ in 0..crate::AHEAD {
            handle.send_channel_request(scope, b"zero").await.expect("a channel request with room");
            assert!(sent.recv().await.is_some(), "a channel request with room");
        }
        // The next waits for room.
        let first = tokio::spawn({
            let handle = handle.clone();
            async move { handle.send_channel_request(scope, b"first").await.map(|_| ()) }
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        // Another writer holds the connection, and the server takes the
        // first: the waiting request takes the room, and waits for its
        // turn to write.
        let writing = handle.0.lock().await;
        peer.send(credit(scope)).expect("the router");
        tokio::time::sleep(Duration::from_millis(50)).await;
        first.abort();
        let _ = first.await;
        drop(writing);
        // The request let go of is written all the same: the room it
        // spent is the server's to give back, once it takes it.
        let written = tokio::time::timeout(Duration::from_secs(2), sent.recv()).await;
        assert!(matches!(written, Ok(Some(_))), "the request let go of was never written, and the room it spent is lost: no channel request is sent in the scope again");
        peer.send(credit(scope)).expect("the router");
        let second = tokio::time::timeout(Duration::from_secs(2), handle.send_channel_request(scope, b"second")).await;
        assert!(second.is_ok(), "the next channel request in the scope is sent");
    }
}
