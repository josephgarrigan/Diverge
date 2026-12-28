"""Opening the scope, what the database says, and the way in."""

from __future__ import annotations

from typing import TypeAlias

from diverge_sdk.civilization.client import one_shot, stream
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import channel_request, request

__all__ = ["OpenError", "ExecuteStream", "Connection", "execute"]

ExecuteStream: TypeAlias = stream.ExecuteStream[response.Frame]
"""The civilization's answers, in order, until the finish."""


class Connection:
    """The way into an open connection: each call one channel request on
    the scope. A failure to send is the handle's `SendError`."""

    __slots__ = ("_handle", "_scope")

    def __init__(self, handle: Handle, scope: int) -> None:
        self._handle = handle
        self._scope = scope

    @property
    def scope(self) -> int:
        """The scope's number, for a caller that keeps its own books."""
        return self._scope

    async def send(self, data: bytes) -> None:
        """Send `data`, bytes of the frontend protocol, toward the
        database; returns once the civilization has taken them, the channel's
        finish. The next is sent once this returns, which keeps them in
        order."""
        await self._request(channel_request.Bytes(data), True)

    async def close(self) -> None:
        """End the session. Returns once the request is written; the
        scope's finish, which is the civilization's answer to it, arrives on
        the stream."""
        await self._request("close", False)

    async def _request(self, frame: channel_request.Frame, wait: bool) -> None:
        channel = await self._handle.send_channel_request(self._scope, channel_request.encode(frame))
        if wait:
            while await channel.response_receiver.recv() is not None:
                pass
        else:
            # The close's own channel is answered by its bare finish, read
            # by nobody.
            channel.response_receiver.close()


async def execute(handle: Handle, frame: request.Frame) -> tuple[ExecuteStream, Connection]:
    """Open the connection: the stream of what the database says, and the
    `Connection` that writes to it and closes it. Closing the stream
    before its finish sends the scope's cancel, which ends the session
    too. A scope that did not open is the `OpenError`."""
    scope = await one_shot.open(handle, frame, request.encode)
    return stream.ExecuteStream(scope, response.decode), Connection(handle, scope.scope)
