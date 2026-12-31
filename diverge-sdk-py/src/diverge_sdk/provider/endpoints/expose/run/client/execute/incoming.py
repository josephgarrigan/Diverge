"""One request the provider forwarded, and its two halves."""

from __future__ import annotations

from collections.abc import AsyncIterator
from typing import Literal

from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.frontend import input as frontend_input
from diverge_sdk.shared.containers.frontend import output
from diverge_sdk.shared.containers.frontend.request import Head
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.credit import Receiver
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from ...server import channel_request as announced
from .. import channel_request

__all__ = ["Piece", "Body", "Answer", "Incoming"]

Piece = bytes | Literal["end"]
"""One piece of a forwarded request's body: a piece of the request's
body (or, after a `101`, of what the caller sends) as bytes; or `"end"`,
the body whole, nothing following it but the channel's finish."""


class Body:
    """The body of a forwarded request: the connector's half, read.
    Letting go of it sends nothing: the half has no cancel of its own,
    and the provider ends it at the request's end, which the `Answer`'s
    finish is."""

    __slots__ = ("_receiver", "_over")

    def __init__(self, receiver: Receiver[bytes]) -> None:
        self._receiver = receiver
        self._over = False

    async def next(self) -> Piece | None:
        """The next piece, or `None` at the half's finish. A finish that
        no `"end"` precedes is the caller gone."""
        if self._over:
            return None
        while True:
            data = await self._receiver.recv()
            if data is None:
                break
            try:
                frame = server_frame.decode(data)
            except FrameError:
                break
            if not isinstance(frame, server_frame.ChannelResponse):
                break
            try:
                piece = frontend_input.decode(frame.payload)
            except Exception:
                # A piece missing is no body: it ends here, and no `end`
                # precedes that.
                break
            # A provider sends no cancel, and a frame that is none of the
            # three is not read as one of them.
            if piece == "end":
                return "end"
            if isinstance(piece, frontend_input.Body):
                return piece.body
        self._over = True
        return None

    def __aiter__(self) -> AsyncIterator[Piece]:
        return self._iterate()

    async def _iterate(self) -> AsyncIterator[Piece]:
        while True:
            piece = await self.next()
            if piece is None:
                return
            yield piece


class Answer:
    """The response to a forwarded request: the provider's half,
    answered. One `head`, then any number of `body`; or one `error`
    alone; then `finish`. A finish that no head precedes declines the
    request.

    Python has no drop: an answer let go of without its finish leaves
    the request waiting until the scope ends, so every path through a
    holder ends in `finish`; `async with` finishes it on the way out."""

    __slots__ = ("_handle", "_scope", "_channel", "_finished")

    def __init__(self, handle: Handle, scope: int, channel: int) -> None:
        self._handle = handle
        self._scope = scope
        self._channel = channel
        self._finished = False

    async def head(self, head: output.Head) -> None:
        """The response's head: its status and its headers. First, and
        once."""
        await self._send(output.HeadVariant(head=head))

    async def body(self, data: bytes) -> None:
        """A piece of the response's body, or, after a `101`, of what goes
        to the caller."""
        await self._send(output.Body(body=data))

    async def error(self, error: shared_error.Error) -> None:
        """No response, and why; or, after a head, the body broken off.
        Last before the finish."""
        await self._send(output.ErrorVariant(error=error))

    async def over(self) -> None:
        """Returns once the answer is over before its own finish: the
        scope finished or was cancelled, or the connection ended. What an
        answer that follows a source of its own waits on beside that
        source."""
        await self._handle.answer_over(self._scope, self._channel)

    @property
    def finished(self) -> bool:
        """Whether `finish` has been called."""
        return self._finished

    async def finish(self) -> None:
        """End the answer: the response is whole, or, with no head sent,
        the request is declined. Finishing twice is nothing."""
        if self._finished:
            return
        self._finished = True
        await self._handle.send_channel_response_finish(self._scope, self._channel)

    async def __aenter__(self) -> Answer:
        return self

    async def __aexit__(self, *exc: object) -> None:
        try:
            await self.finish()
        except Exception:
            pass

    async def _send(self, frame: output.Frame) -> None:
        await self._handle.send_channel_response(self._scope, self._channel, output.encode(frame))


class Incoming:
    """One HTTP request the provider forwarded on an exposure the
    connector serves: its head, and what answers it. It is answered one
    of three ways:

    1. `take`: the connector's half is opened, quoting the id, and what
       comes back is the request's `Body` and the `Answer` to give the
       response on.
    2. `answer`: the `Answer` alone. The connector opens no half, and the
       request's body is read by nobody.
    3. `decline`: the provider's half is finished with no response.

    Let go of with none of the three, the request waits until the scope
    ends: the Rust declines it on drop, Python has no drop."""

    __slots__ = ("request_id", "head", "_handle", "_scope", "_answer")

    request_id: int
    """The request's id: what the connector's half quotes."""
    head: Head
    """The request's head. Its path is what follows the exposure's path
    in the URL, query included."""

    def __init__(self, handle: Handle, scope: int, channel: int, frame: announced.Frame) -> None:
        self.request_id = frame.request_id
        self.head = frame.head
        self._handle = handle
        self._scope = scope
        self._answer = Answer(handle, scope, channel)

    async def take(self) -> tuple[Body, Answer]:
        """Take the request: open the connector's half, and hand back the
        body and the answer. A half that cannot open (the scope over, or
        the connection) is the handle's `SendError`, and the request is
        declined."""
        try:
            half = await self._handle.send_channel_request(
                self._scope, channel_request.encode(channel_request.Request(request=self.request_id))
            )
        except Exception:
            try:
                await self._answer.finish()
            except Exception:
                # The connection is gone; there is nobody to decline to.
                pass
            raise
        return Body(half.response_receiver), self._answer

    def answer(self) -> Answer:
        """The answer alone, with no half opened: the request's body is
        read by nobody."""
        return self._answer

    async def decline(self) -> None:
        """Decline the request: the provider's half finished with no
        response."""
        try:
            await self._answer.finish()
        except Exception:
            return
