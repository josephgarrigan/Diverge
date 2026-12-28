"""Opening the scope and reading it until the cancel, or the end."""

from __future__ import annotations

from diverge_sdk.civilization.client import stream
from diverge_sdk.civilization.client.cancel import Cancel
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["ExecuteStream", "OpenError", "execute"]

ExecuteStream = stream.ExecuteStream[response.Frame]
"""The stream: one `response.Frame` per response, ended by the civilization's
finish."""


async def execute(handle: Handle, frame: request.Frame) -> tuple[ExecuteStream, Cancel]:
    """Open the scope and hand back its stream and its `Cancel`, without
    reading anything: the civilization's first frame is the stream's. The
    stream ends at the civilization's finish, which a cancel provokes; a client
    that wants the list once reads to `listed` and cancels. A scope that
    did not open is the `OpenError`."""
    return await stream.execute_cancellable(handle, frame, request.encode, response.decode)
