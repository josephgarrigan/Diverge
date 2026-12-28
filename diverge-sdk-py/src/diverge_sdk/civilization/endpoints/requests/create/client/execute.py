"""Opening the scope."""

from __future__ import annotations

from typing import TypeAlias

from diverge_sdk.civilization.client import Cancel, stream
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["OpenError", "ExecuteStream", "execute"]

ExecuteStream: TypeAlias = stream.ExecuteStream[response.Frame]
"""The stream: one `response.Frame` per response, ended by the civilization's
finish."""


async def execute(handle: Handle, frame: request.Frame) -> tuple[ExecuteStream, Cancel]:
    """Make the request, and hand back the stream of what becomes of it —
    created, each delivery, then its answer — and the `Cancel` that takes
    it back. Nothing is read here."""
    return await stream.execute_cancellable(handle, frame, request.encode, response.decode)
