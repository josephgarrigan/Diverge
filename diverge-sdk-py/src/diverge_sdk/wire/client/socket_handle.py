"""The write half over a real connection: minting and sending."""

from __future__ import annotations

from ..cancel import Protocol
from ..connection import Connection
from ..credit import Kind, Receiver
from ..frame import client as client_frame
from .channel import Channel
from .handle import SendError
from .registration import Registration, Registry
from .router import Router
from .scope import Scope
from .traffic import Traffic

__all__ = ["SocketHandle"]

_MAX = 0xFFFF_FFFF


class SocketHandle:
    """The `Handle` that speaks the wire itself: the Rust's `Handle`.
    Scopes are minted from one upward, each number skipped while a scope
    of that number is still open, and so are this end's channels inside
    each scope; minting a number, registering it, and writing the frame
    that spends it are one act, with no await between, so nothing that
    answers can arrive before its receiver exists. Scope and channel `0`
    are never minted: channel `0` is the scope's own answer, and scope
    `0` is the auth frame's.

    Cancels (see `wire.cancel`), by `protocol`, the table of what the
    connection's requests say of them:

    1. A scope's answer is armed with the request's cancel, where it has
       one, and a channel's with the channel's own, where it has one:
       closed before its finish, the reader sends it.
    2. A channel request that is one of the scope's cancels waits for no
       room and spends none.
    3. A scope's cancel, sent by a caller or by a reader let go of, is
       sent once: it marks the scope, and ends every window under it;
       every later send in the scope is the `scope` error.
    4. A cancel whose scope or channel is no longer the one it was made
       for (finished, or its number opened again) is not sent.
    5. A cancel's own channel is answered by its finish alone, read by
       nobody.

    Beside the sends: what the connection has carried, how many scopes
    are open on it, and its close (`traffic`, `open_scopes` and
    `close`). None of the three waits on anything, a write that is slow
    to leave least of all: that is exactly when a connection is asked
    what it carries, and told to close.

    The Rust's `WeakHandle` has no counterpart: a Python reference keeps
    nothing open, and the connection ends at `close` or at its peer's."""

    def __init__(self, connection: Connection, registry: Registry, protocol: Protocol) -> None:
        self._connection = connection
        self._registry = registry
        self._protocol = protocol
        self._scope_counter = 0
        self._channel_counters: dict[int, int] = {}

    @staticmethod
    def open(connection: Connection, protocol: Protocol) -> tuple[SocketHandle, Router]:
        """Split a connection whose handshake is done into its two
        halves: the handle, with `protocol` as the table of its requests'
        cancels, and the router, whose `run` the caller runs and whose
        end is the connection's end. What `dial` does after the
        handshake, and what a client that was dialled into does after
        `handshake.accept`.

        Every frame this end sends goes out through the handle, the
        credits its readers owe among them, so each is counted where it
        passes (see `traffic.Traffic`)."""

        def post(scope: int, channel: int, kind: Kind) -> None:
            # A credit lost to a connection that is closing is nothing:
            # the connection is over for every stream it would have paced.
            try:
                handle._write(client_frame.Credit(scope, channel, int(kind)))
            except SendError:
                return

        registry = Registry(post)
        handle = SocketHandle(connection, registry, protocol)
        return handle, Router(connection, registry)

    def traffic(self) -> Traffic:
        """What the connection has carried since it was opened: see
        `traffic.Traffic`. Read as it stands: a write that is slow to
        leave does not hold this up."""
        return self._registry.meter.traffic()

    def open_scopes(self) -> int:
        """How many scopes this end has open on the connection: each
        counted from the request that opens it until its finish is read.
        None is a connection nothing is being answered on: one that may
        be closed and lose nothing. Read as it stands."""
        return self._registry.meter.scopes()

    def _mint_scope(self) -> int:
        while True:
            self._scope_counter = 1 if self._scope_counter >= _MAX else self._scope_counter + 1
            if not self._registry.has(self._scope_counter):
                return self._scope_counter

    def _mint_channel(self, scope: int, live: dict[int, Receiver[bytes]]) -> int:
        counter = self._channel_counters.get(scope, 0)
        while True:
            counter = 1 if counter >= _MAX else counter + 1
            if counter not in live:
                self._channel_counters[scope] = counter
                return counter

    def _write(self, frame: client_frame.ClientFrame) -> None:
        """One frame out: where every frame this end sends passes, and
        where it is counted, once the connection has taken it."""
        # A connection that was closed takes nothing: refused as one that
        # ended refuses a frame.
        if self._registry.closing:
            raise SendError("connection")
        try:
            data = client_frame.encode(frame)
            self._connection.send(data)
        except Exception as cause:
            raise SendError("connection") from cause
        self._registry.meter.wrote(len(data))

    async def send_request(self, payload: bytes) -> Scope:
        SendError.sendable(payload)
        scope = self._mint_scope()
        entry = self._registry.open(scope, self._protocol(payload))
        self._registry.meter.opened()
        # Rule 1.
        cancel = entry.cancels.of_scope()
        if cancel is not None:
            entry.response_receiver.arm(lambda: self._send_cancel(scope, entry, None, cancel))
        try:
            self._write(client_frame.Request(scope, payload))
        except SendError:
            self._registry.close_scope(scope)
            self._registry.meter.closed()
            raise
        return Scope(scope, entry.response_receiver, entry.request_receiver)

    async def send_channel_request(self, scope: int, payload: bytes) -> Channel:
        SendError.sendable(payload)
        opened = self._registry.get(scope)
        if opened is None or opened.cancelled:
            raise SendError("scope")
        cancelled = opened.cancels.recognize(payload)
        # Rule 2; otherwise the room first (see `wire.credit`).
        if cancelled is None:
            ended = await opened.asked.take()
            if ended is not None:
                raise SendError.ended(ended)
        entry = self._registry.get(scope)
        if entry is None or entry is not opened or entry.cancelled:
            raise SendError("scope")
        # Rule 3.
        if cancelled == "scope":
            self._registry.cancel_scope(entry)
        channel = self._mint_channel(scope, entry.channels)
        response_receiver = self._registry.open_channel(scope, channel)
        if response_receiver is None:
            raise SendError("scope")
        # Rule 1, for a channel that is no cancel itself.
        if cancelled is None:
            cancel = entry.cancels.of_channel(payload, channel)
            if cancel is not None:
                held = response_receiver
                response_receiver.arm(lambda: self._send_cancel(scope, entry, (channel, held), cancel))
        try:
            self._write(client_frame.ChannelRequest(scope, channel, payload))
        except SendError:
            self._registry.close_channel(scope, channel)
            raise
        return Channel(channel, response_receiver)

    def _send_cancel(
        self,
        scope: int,
        made: Registration,
        channel: tuple[int, Receiver[bytes]] | None,
        payload: bytes,
    ) -> None:
        """Send the cancel a reader carried when it was let go of: rules
        3, 4 and 5. It needs no room, so it is written at once, and a send
        that fails is the connection gone, which ends what it would have
        stopped anyway."""
        entry = self._registry.get(scope)
        # Rule 4, for the scope; rule 3.
        if entry is None or entry is not made or entry.cancelled:
            return
        if channel is None:
            self._registry.cancel_scope(entry)
        elif entry.channels.get(channel[0]) is not channel[1]:
            # Rule 4, for the channel.
            return
        number = self._mint_channel(scope, entry.channels)
        # Rule 5: registered, so its finish has somewhere to land, and let
        # go of at once.
        opened = self._registry.open_channel(scope, number)
        if opened is not None:
            opened.close()
        try:
            self._write(client_frame.ChannelRequest(scope, number, payload))
        except SendError:
            self._registry.close_channel(scope, number)

    def _holds(self, scope: int) -> bool:
        """Whether this end still has `scope` open, and has not cancelled
        it."""
        entry = self._registry.get(scope)
        return entry is not None and not entry.cancelled

    async def send_channel_response(self, scope: int, channel: int, payload: bytes) -> None:
        """Answer a channel the server opened. A scope that is not open,
        or that this end cancelled, or a channel the server never opened
        in it, is the `scope` error: nothing the server would read."""
        entry = self._registry.get(scope)
        window = None if entry is None or entry.cancelled else entry.answers.get(channel)
        if window is None:
            raise SendError("scope")
        # The room first (see `wire.credit`).
        ended = await window.take()
        if ended is not None:
            raise SendError.ended(ended)
        if not self._holds(scope):
            raise SendError("scope")
        self._write(client_frame.ChannelResponse(scope, channel, payload))

    async def send_channel_response_finish(self, scope: int, channel: int) -> None:
        """End an answer on a channel the server opened. A scope that is
        not open, or that this end cancelled, is the `scope` error, and
        nothing is sent: the scope is over, and so is every answer in it."""
        entry = self._registry.get(scope)
        if entry is None or entry.cancelled:
            raise SendError("scope")
        entry.answers.pop(channel, None)
        self._write(client_frame.ChannelResponseFinish(scope, channel))

    async def answer_over(self, scope: int, channel: int) -> None:
        """Returns once this end's answer on the server's channel
        `channel` in `scope` is over before its own finish: the scope
        finished, this end cancelled it, or the connection ended; or at
        once for a channel this end does not hold. What an answer that
        follows a source of its own waits on beside that source, so that
        it ends with its scope however quiet the source is."""
        entry = self._registry.get(scope)
        window = None if entry is None or entry.cancelled else entry.answers.get(channel)
        if window is not None:
            await window.over()

    def close(self) -> None:
        """Close the connection, whoever else holds this handle. The
        rules:

        1. **It waits on nothing.** The word is said at once: the router
           reads nothing more and returns, and every send from then on
           is refused as a connection that ended refuses one.
        2. **The socket goes behind what was sent.** Every frame the
           connection had taken leaves first, and the transport closes
           after the last of them, as `Connection.close` says; nothing
           here waits for that.
        3. **Whatever was open on it ends as on a connection lost**, at
           once: every receiver ends and every window ends. Nothing is
           finished or cancelled first: a caller that means to end what
           it opened does so before it closes.
        4. **Once.** A second close changes nothing."""
        # Rule 4.
        if self._registry.closing:
            return
        # Rule 1.
        self._registry.closing = True
        # Rule 3.
        self._registry.close_all()
        # Rule 2.
        self._connection.close()


