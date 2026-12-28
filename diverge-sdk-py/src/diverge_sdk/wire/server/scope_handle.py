"""One scope, and everything a server does inside it."""

from __future__ import annotations

from types import TracebackType

from ..credit import Ended, Receiver, Window, receiver
from ..frame import server as server_frame
from .channel import Channel
from .notice import Minter, Notice
from .verdict import Hook, Response, Verdict

__all__ = ["ScopeHandle"]


class ScopeHandle:
    """A scope a client opened, and the means to answer it: what a
    `Session` yields, beside the request that opened it. The scope is
    open from the moment this exists: the request has arrived, and the
    session already knows where to put what follows it.

    This is the half that writes. A session reads a connection and hands
    out scopes; everything a server SAYS is said through one of these.
    Every method may be called from several tasks at once: a
    two-directional endpoint relays responses while it answers the
    channels the client opens, on one handle.

    **Letting go of it ends the scope.** `close` is the Rust's drop, and
    every handler calls it (or uses `async with`), or
    `send_response_finish`, before it lets go: it closes the inbox,
    tells the session, and for a scope not yet finished sends the scope's
    finish, since a stream ends at its finish frame and nowhere else. A
    handle let go of without either keeps its scope open for the
    connection's life, as nothing in this language runs on its own when
    an object is dropped.

    **A scope the client cancelled**, rules 3 to 7 of `wire.cancel` as a
    handler meets them:

    3. No room. A cancel is not one of the channel requests
       `recv_channel_request` yields, and is acted on however many of
       those are unread.
    4. Acted on where it arrives. The session ends the scope's windows,
       or the one channel's, and sends the finish of what was cancelled.
       From then on: `over` returns, or `cancelled` does for the channel;
       `recv_channel_request` yields `None`; every send on what was
       cancelled returns at once and sends nothing, one that was waiting
       for room included; a channel request opens a channel that ends at
       once.
    5. Nothing for what is over. The handler's own
       `send_response_finish`, a responder's
       `send_channel_response_finish` and `close` each send nothing for
       what was cancelled: one finish is sent, by whichever of the two
       ended it first.
    6. Sent on letting go. Not from this end; see rule 7.
    7. One way. A `Channel` this end opened has no cancel: letting go of
       one sends nothing.

    Made by a `Session` and by nothing else: a scope exists because a
    client asked for one."""

    def __init__(
        self,
        scope: int,
        requests: Receiver[bytes],
        responses: Window,
        asked: Window,
        answers: dict[int, Window],
        minter: Minter,
        notice: Notice,
    ) -> None:
        self.scope = scope
        """The scope's number, chosen by the CLIENT."""
        self._requests = requests
        self._responses = responses
        self._asked = asked
        self._answers = answers
        self._minter = minter
        self._notice = notice
        self._verdict: Hook | None = None
        self._finished = False
        self._closed = False

    def _tell(self, verdict: Verdict) -> None:
        """The hook, taken out to be told: whoever comes first tells it."""
        hook, self._verdict = self._verdict, None
        if hook is not None:
            hook(verdict)

    def on_verdict(self, hook: Hook) -> None:
        """Have `hook` told this scope's verdict: whichever comes first of
        `allowed`, the first response, and the scope ending with none. A
        second hook replaces the first, untold."""
        self._verdict = hook

    def allowed(self) -> None:
        """Say the request was let through, before any answer: for a
        scope whose first response is long in coming."""
        self._tell("allowed")

    async def recv_channel_request(self) -> bytes | None:
        """Take the next channel the client opened inside this scope:
        whole frames, header included, since the channel number in it is
        the CLIENT's and is what an answer has to quote. `None` when the
        client will open no more (the scope was cancelled, finished, or
        its connection is gone) whatever is still queued. A cancel itself
        is never among what this yields."""
        if self._responses.ended() is not None:
            return None
        return await self._requests.recv()

    async def over(self) -> Ended:
        """Returns once the scope is over, with why: the client cancelled
        it, it finished, or its connection ended. From then on every send
        on the scope returns at once and sends nothing."""
        return await self._responses.over()

    def ended(self) -> Ended | None:
        """Why the scope is over, once it is; `None` while it is open."""
        return self._responses.ended()

    async def cancelled(self, channel: int) -> None:
        """Returns once this end's answer on the client's channel
        `channel` is over before its own finish: the client cancelled
        that channel, or the scope is over. A channel the client never
        opened, or one already answered, returns at once."""
        window = self._answers.get(channel)
        if window is not None:
            await window.over()

    async def send_response(self, payload: bytes) -> None:
        """Answer, on the scope's own stream. Any number of these, then
        exactly one `send_response_finish`. Without room this waits (see
        `wire.credit`); with no scope, it is nothing. The payload is
        written as given, tag and all."""
        self._tell(Response(payload))
        if await self._responses.take() is not None:
            return
        self._send(server_frame.Response(self.scope, payload))

    async def send_response_finish(self) -> None:
        """End the scope: one frame, and everything belonging to it is
        over, the answer and every channel either side opened inside it.
        Once, and last. The inbox closes first, so the number reads as
        free from the moment the client could act on the finish and reuse
        it. A scope the client cancelled was finished where the cancel
        arrived, by the session, and nothing is sent."""
        self._tell("nothing")
        self._requests.end()
        self._finished = True
        # Ending the responses here settles, with a cancel arriving at
        # this moment, which of the two sends the finish.
        if not self._responses.end("scope") and self._responses.ended() == "cancelled":
            self._answers.clear()
            return
        self._asked.end("scope")
        self._answers.clear()
        self._notice.closed()
        self._send(server_frame.ResponseFinish(self.scope))

    async def send_channel_request(self, payload: bytes) -> Channel:
        """Open a channel inside this scope, and send the request that
        opens it: comes back with the number and the receiver the
        client's answer arrives on. It waits for the scope's room for one
        channel request; a scope that is over answers nothing, with a
        channel that ends at once. The registration goes first, so it is
        in place before the client could answer."""
        if await self._asked.take() is not None:
            ended = receiver(self._notice.outbox, self.scope, 0, False)
            ended.end()
            return Channel(0, ended)
        channel = self._minter.mint()
        response_receiver = receiver(self._notice.outbox, self.scope, channel, False)
        self._notice.register(channel, response_receiver)
        self._send(server_frame.ChannelRequest(self.scope, channel, payload))
        return Channel(channel, response_receiver)

    async def send_channel_response(self, channel: int, payload: bytes) -> None:
        """Answer, on a channel the client opened: any number of these,
        including none, then exactly one `send_channel_response_finish`.
        The channel is quoted from the client's request, in the CLIENT's
        numbering. One the client never opened, already answered, or
        cancelled is nothing."""
        window = self._answers.get(channel)
        if window is None or await window.take() is not None:
            return
        self._send(server_frame.ChannelResponse(self.scope, channel, payload))

    async def send_channel_response_finish(self, channel: int) -> None:
        """End an answer on a channel the client opened: one frame, and
        the channel is over. Send it even for an answer that carried
        nothing. A channel the client cancelled, and every channel of a
        scope it cancelled, was finished where the cancel arrived: this
        sends nothing for it."""
        window = self._answers.pop(channel, None)
        # Ending the window here settles, with a cancel arriving at this
        # moment, which of the two sends the channel's finish.
        if self._responses.ended() == "cancelled" or (
            window is not None and not window.end("scope") and window.ended() == "cancelled"
        ):
            return
        self._notice.answered(channel)
        self._send(server_frame.ChannelResponseFinish(self.scope, channel))

    async def response_taken(self) -> bool:
        """Whether the client took every response sent on the scope:
        `True` once the response stream has all its room again, `False` once the
        scope is over (`Window.ready`)."""
        return await self._responses.ready()

    def close(self) -> None:
        """Let go of the scope, the Rust's drop. The hook is told
        `"nothing"` if it was told nothing yet; the inbox closes and the
        session is told; and a scope not finished is finished here, since
        the client would otherwise keep it, and wait on it, for the
        connection's life, unless the client cancelled it, which the
        session finished. A second call is nothing."""
        if self._closed:
            return
        self._closed = True
        self._tell("nothing")
        self._requests.end()
        finish = not self._finished and (self._responses.end("scope") or self._responses.ended() != "cancelled")
        self._notice.closed()
        if finish:
            self._notice.write(server_frame.encode(server_frame.ResponseFinish(self.scope)))

    async def __aenter__(self) -> ScopeHandle:
        return self

    async def __aexit__(
        self, kind: type[BaseException] | None, error: BaseException | None, traceback: TracebackType | None
    ) -> None:
        self.close()

    def _send(self, frame: server_frame.ServerFrame) -> None:
        """One frame out; a frame of a scope the client cancelled is not
        written, since the session has finished it."""
        if self._responses.ended() == "cancelled":
            return
        self._notice.write(server_frame.encode(frame))
