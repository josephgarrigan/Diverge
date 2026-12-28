"""Opening the scope and streaming the files out."""

from __future__ import annotations

from diverge_sdk.civilization.client import stream
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["ExecuteStream", "Item", "OpenError", "execute"]

Item = response.Frame
"""One response of the download, owned: the `response.Frame`, its chunk
with its body. The Rust copies the body out of the message it arrived
in so that the item outlives the message; here the frame owns its bytes
already, so the item is the frame. As JSON, as the frame is: a chunk by
its path and its size."""

ExecuteStream = stream.ExecuteStream[Item]
"""The stream: one `Item` per response, ended by the civilization's finish."""


async def execute(handle: Handle, frame: request.Frame) -> ExecuteStream:
    """Open the download and hand back its stream, without reading
    anything: the civilization's first frame is the stream's. A finish with
    nothing before it is a directory with no file. Leaving the stream
    before its finish, or `close()`, sends its cancel: the civilization stops
    it where the cancel arrives. A scope that did not open is the
    `OpenError`."""
    return await stream.execute(handle, frame, request.encode, response.decode)
