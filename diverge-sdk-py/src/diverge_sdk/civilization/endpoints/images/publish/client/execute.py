"""Opening the scope."""

from __future__ import annotations

from typing import TypeAlias

from diverge_sdk.civilization.client import stream
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["OpenError", "ExecuteStream", "execute"]

ExecuteStream: TypeAlias = stream.ExecuteStream[response.Frame]
"""The stream of a publish: one `response.Frame` per response, ended by
the civilization's finish."""


async def execute(handle: Handle, frame: request.Frame) -> ExecuteStream:
    """Ask the civilization to publish, and hand back the stream of what it
    answers, without reading anything: what happened as it happened,
    then the one answer that ends it (see `response.Frame`), then the
    civilization's finish. The civilization opens no channel on the scope. The
    stream closed before that finish sends the request's `cancel` by
    itself, and the civilization stops where it arrives (see `wire.cancel`)."""
    return await stream.execute(handle, frame, request.encode, response.decode)
