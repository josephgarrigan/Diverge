"""Asking and reading the answer, in one call."""

from __future__ import annotations

from diverge_sdk.civilization.client import one_shot
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["execute"]


async def execute(handle: Handle, frame: request.Frame) -> response.Frame:
    """Send the request and hand back the civilization's one answer, whichever
    it is: see `response.Frame`, and `civilization.client.one_shot` for the
    exchange. The task awaiting it cancelled lets go of the scope, which
    sends the transfer's cancel. The absence of an answer is
    `one_shot`'s error."""
    return await one_shot.execute(handle, frame, request.encode, response.decode)
