"""Opening the scope, its answer, and the way in."""

from __future__ import annotations

from diverge_sdk import CHUNK_SIZE
from diverge_sdk.civilization.client import one_shot, stream
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import channel_request, request

__all__ = ["ExecuteStream", "OpenError", "Frontend", "execute"]

ExecuteStream = stream.ExecuteStream[response.Frame]
"""The civilization's answers, in order, until the finish."""


class Frontend:
    """The way into an open frontend request: each call one channel request on
    the scope. A connection gone, or a scope already finished, is the
    `SendError` it is."""

    __slots__ = ("_handle", "_scope")

    def __init__(self, handle: Handle, scope: int) -> None:
        self._handle = handle
        self._scope = scope

    @property
    def scope(self) -> int:
        """The scope's number, for a caller that keeps its own books."""
        return self._scope

    async def body(self, data: bytes) -> None:
        """Send a piece of the body; resolves once the civilization has taken
        it. The next is sent once this resolves, which keeps them in
        order."""
        # Pieces of the size of one, in order.
        for at in range(0, len(data), CHUNK_SIZE):
            await self._send(channel_request.Body(body=data[at : at + CHUNK_SIZE]), True)

    async def end(self) -> None:
        """End the body; resolves once the civilization has taken it."""
        await self._send("end", True)

    async def cancel(self) -> None:
        """Drop the request. Returns once the request is written; the
        scope's finish, which is the civilization's answer to it, arrives on
        the answer."""
        await self._send("cancel", False)

    async def _send(self, frame: channel_request.Frame, wait: bool) -> None:
        """One channel request; with `wait`, read to its finish. The
        cancel's own channel is answered by a bare finish, read by
        nobody."""
        channel = await self._handle.send_channel_request(self._scope, channel_request.encode(frame))
        if wait:
            while await channel.response_receiver.recv() is not None:
                pass
        else:
            channel.response_receiver.close()


async def execute(handle: Handle, frame: request.Frame) -> tuple[ExecuteStream, Frontend]:
    """Send the request: its answer, and the `Frontend` that writes its
    body and cancels it. Closing the stream before its finish sends the
    cancel, which drops the request too. A scope that did not open is
    the `OpenError`."""
    scope = await one_shot.open(handle, frame, request.encode)
    return stream.ExecuteStream(scope, response.decode), Frontend(handle, scope.scope)
