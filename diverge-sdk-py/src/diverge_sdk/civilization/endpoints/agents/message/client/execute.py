"""Sending the message and reading its fate, in one call; or opening the
scope and reading what the agent's log takes of it."""

from __future__ import annotations

from diverge_sdk.civilization.client import one_shot, stream
from diverge_sdk.civilization.client.cancel import Cancel
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["ExecuteStream", "OpenError", "execute", "watch"]

ExecuteStream = stream.ExecuteStream[response.Frame]
"""The stream of a watched message: one `response.Frame` per response,
ended by the civilization's finish."""


async def execute(handle: Handle, frame: request.Frame) -> response.Frame:
    """Send a request that does not watch and hand back the civilization's one
    answer, whenever its fate is known: delivered, unauthorized, the
    civilization's error, or the refusal the agent's image's document makes of
    it. See `response.Frame`, and `civilization.client.one_shot` for the
    exchange. A request that watches is `watch`'s: here only its first
    answer would be read."""
    return await one_shot.execute(handle, frame, request.encode, response.decode)


async def watch(handle: Handle, frame: request.Frame) -> tuple[ExecuteStream, Cancel]:
    """Open the scope and hand back its stream and its `Cancel`, without
    reading anything: the civilization's first frame is the stream's. For a
    request that watches, the stream is the items of the agent's log
    that are the request's, or the one answer that it has none; for one
    that does not, the one answer. The stream ends at the civilization's
    finish, which a cancel provokes; the cancel is of the watch, never
    of the message. A scope that did not open is the `OpenError`."""
    return await stream.execute_cancellable(handle, frame, request.encode, response.decode)
