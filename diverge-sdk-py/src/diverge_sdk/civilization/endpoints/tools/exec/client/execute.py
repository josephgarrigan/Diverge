"""Opening the scope, and its stream."""

from __future__ import annotations

from diverge_sdk.civilization.client import stream
from diverge_sdk.civilization.client.cancel import Cancel
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["ExecuteStream", "OpenError", "execute"]

ExecuteStream = stream.ExecuteStream[response.Frame]
"""The civilization's answers, in order, until the finish."""


async def execute(handle: Handle, frame: request.Frame) -> tuple[ExecuteStream, Cancel]:
    """Run the command: its stream, and the cancel that kills it. Closing
    the stream before its finish sends the cancel, which kills the
    command too. A scope that did not open is the `OpenError`."""
    return await stream.execute_cancellable(handle, frame, request.encode, response.decode)
