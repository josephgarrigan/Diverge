"""What a caller holds: the four sends."""

from __future__ import annotations

from typing import Literal, Protocol

from diverge_sdk import MAX_VALUE_SIZE

from ..credit import Ended
from ..decode import over
from .channel import Channel
from .scope import Scope
from .traffic import Traffic

__all__ = ["Handle", "SendError", "SendErrorKind"]

SendErrorKind = Literal["connection", "scope", "too_large"]
"""Why a frame could not be sent."""


class SendError(Exception):
    """A frame that could not be sent. `connection`: the write failed
    (the socket is closed or refused the message, and a socket that has
    failed is done, so this is a reason to stop rather than retry), or
    the reading half is gone with it, which is the same news from the
    other end; the Rust's `Connection` and `Router` both. `scope`: the
    scope a channel was asked on is not open; a scope ends when its
    finish arrives, or when this end sent its cancel, and that can happen
    between reading the last response and asking for a channel, so it is
    an answer rather than a bug. `too_large`: a request carries more than
    `MAX_VALUE_SIZE`, and nothing was sent."""

    kind: SendErrorKind
    """Which."""

    def __init__(self, kind: SendErrorKind) -> None:
        super().__init__(
            "the frame could not be written"
            if kind == "connection"
            else "the scope is not open"
            if kind == "scope"
            else f"the request is over {MAX_VALUE_SIZE} bytes, so nothing was sent"
        )
        self.kind = kind

    @staticmethod
    def ended(ended: Ended) -> SendError:
        """A window's ending, as a send's: the scope's, or the
        connection's."""
        return SendError("connection" if ended == "connection" else "scope")

    @staticmethod
    def sendable(payload: bytes) -> None:
        """Rejects a request that carries more than one value may be,
        past its tag."""
        if over(payload[1:]):
            raise SendError("too_large")


class Handle(Protocol):
    """The write half of a connection, as every endpoint's `execute`
    takes it. Four acts: open a scope with a request; open a channel
    inside one; answer, and finish answering, a channel the SERVER
    opened; and one wait, for an answer's end before its finish.
    `socket_handle.SocketHandle`, which `dial` makes, speaks the wire
    itself; anything else that can do the same is as good, and
    nothing above it can tell which it holds. Every payload is written as
    given, tag and all: this layer does not know what a request says.

    Beside the sends: what the connection has carried, how many scopes
    are open on it, and its close (`traffic`, `open_scopes` and
    `close`). None of the three waits on anything, a write that is slow
    to leave least of all: that is exactly when a connection is asked
    what it carries, and told to close."""

    def traffic(self) -> Traffic:
        """What the connection has carried since it was opened: see
        `traffic.Traffic`. Read as it stands: a write that is slow to
        leave does not hold this up."""
        ...

    def open_scopes(self) -> int:
        """How many scopes this end has open on the connection: each
        counted from the request that opens it until its finish is read.
        None is a connection nothing is being answered on: one that may
        be closed and lose nothing. Read as it stands."""
        ...

    def close(self) -> None:
        """Close the connection, whoever else holds this handle. The
        rules:

        1. **It waits on nothing.** The word is said at once: the
           reading half reads nothing more and returns, and every send
           from then on is refused as a connection that ended refuses
           one.
        2. **The socket goes behind what was sent.** What the connection
           had taken leaves first, and the transport closes after it;
           nothing here waits for that.
        3. **Whatever was open on it ends as on a connection lost.**
           Nothing is finished or cancelled first: a caller that means
           to end what it opened does so before it closes.
        4. **Once.** A second close changes nothing."""
        ...

    async def send_request(self, payload: bytes) -> Scope:
        """Open a scope: mint a number, register for what answers it, and
        write the request. The scope's receivers are live before the
        frame leaves, so nothing that answers can arrive unregistered."""
        ...

    async def send_channel_request(self, scope: int, payload: bytes) -> Channel:
        """Open a channel inside `scope`: a number in THIS end's
        numbering, and the one receiver its answer comes back on. Waits
        for the scope's room for one channel request (see
        `wire.credit`), unless the payload is one of the scope's
        cancels. A scope not open is the `scope` send error."""
        ...

    async def send_channel_response(self, scope: int, channel: int, payload: bytes) -> None:
        """Answer a channel the server opened: `scope` and `channel` are
        quoted from its request, the channel in the SERVER's numbering.
        Any number of these, including none; each waits for room."""
        ...

    async def send_channel_response_finish(self, scope: int, channel: int) -> None:
        """End an answer to a channel the server opened. Exactly one, even
        for an answer that carried nothing: an empty answer and an answer
        still coming are the same thing until this arrives."""
        ...

    async def answer_over(self, scope: int, channel: int) -> None:
        """Returns once this end's answer on the server's channel
        `channel` in `scope` is over before its own finish: the scope
        finished, this end cancelled it, or the connection ended; or at
        once for a channel this end does not hold. What an answer that
        follows a source of its own waits on beside that source, so that
        it ends with its scope however quiet the source is. No server
        cancels an answer (see `wire.cancel`): while the scope is open,
        the answer is wanted."""
        ...
