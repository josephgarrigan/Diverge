"""Opening the scope, its output, and the way in."""

from __future__ import annotations

from diverge_sdk import CHUNK_SIZE
from diverge_sdk.civilization.client import one_shot, stream
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.shared.containers.terminal.open import Open
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import channel_request, request

__all__ = ["ExecuteStream", "OpenError", "Terminal", "execute"]

ExecuteStream = stream.ExecuteStream[response.Frame]
"""The civilization's answers, in order, until the finish."""


class Terminal:
    """The way into an open terminal: each call one channel request on
    the scope, resolving once the civilization has finished it. A connection
    gone, or a scope already finished, is the `SendError` it is."""

    __slots__ = ("_handle", "_scope")

    def __init__(self, handle: Handle, scope: int) -> None:
        self._handle = handle
        self._scope = scope

    @property
    def scope(self) -> int:
        """The scope's number, for a caller that keeps its own books."""
        return self._scope

    async def stdin(self, data: bytes) -> None:
        """Write `data` to the shell's stdin; resolves once written. The
        next is sent once this resolves, which keeps them in order."""
        # Pieces of the size of one, in order.
        for at in range(0, len(data), CHUNK_SIZE):
            await self._send(channel_request.Stdin(stdin=data[at : at + CHUNK_SIZE]), True)

    async def resize(self, size: Open) -> None:
        """Set the terminal's size; resolves once set."""
        await self._send(channel_request.Resize(resize=size), True)

    async def close(self) -> None:
        """Kill the shell. Returns once the request is written; the
        scope's finish, which is the civilization's answer to it, arrives on
        the output."""
        await self._send("close", False)

    async def _send(self, frame: channel_request.Frame, wait: bool) -> None:
        """One channel request; with `wait`, read to its finish. The
        close's own channel is answered by a bare finish, read by
        nobody."""
        channel = await self._handle.send_channel_request(self._scope, channel_request.encode(frame))
        if wait:
            while await channel.response_receiver.recv() is not None:
                pass
        else:
            channel.response_receiver.close()


async def execute(handle: Handle, frame: request.Frame) -> tuple[ExecuteStream, Terminal]:
    """Open the terminal: its output, and the `Terminal` that writes its
    stdin, resizes it and closes it. Closing the stream before its
    finish sends the close, which kills the shell too. A scope that did
    not open is the `OpenError`."""
    scope = await one_shot.open(handle, frame, request.encode)
    return stream.ExecuteStream(scope, response.decode), Terminal(handle, scope.scope)
