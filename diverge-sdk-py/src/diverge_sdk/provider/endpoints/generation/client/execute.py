"""Stating a generation."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.wire.client.handle import Handle

from ... import _one_shot
from ..server import response
from . import request

__all__ = ["ExecuteError", "Kinds", "execute"]

Kinds = Literal["stale"]
"""The refusal this exchange is raised as, beside the absence of an
answer (`send`, `request`, `closed`, `frame`, `unanswered`, `misrouted`,
`response`): the generation stated is less than that of another
connection of the identity."""

ExecuteError = _one_shot.ExecuteError
"""A generation that was not taken: the absence of an answer, or
`stale`: the generation stated is less than that of another connection
of the identity, which `refusal` is, a `Generation`. The provider ends
the connection."""


def _settle(frame: response.Frame) -> _one_shot.Settled[None] | _one_shot.Refused:
    if isinstance(frame, response.StaleVariant):
        return _one_shot.Refused("stale", frame.stale.generation)
    return _one_shot.Settled(None)


async def execute(handle: Handle, frame: request.Frame) -> None:
    """State the generation the connection of `handle` is in, and wait
    for the provider to take it: returning is the provider's `current`.

    A stale one is an error: the `stale` `ExecuteError` is the
    provider's `stale`. Another connection of the identity is in a
    greater generation, which the error carries as its `refusal`, and
    the provider ends this connection. A caller that still means to be
    served states a greater one on its next.

    It reads one frame and leaves, as `info` does: one request, one
    answer, no channel, and the finish that follows the answer is never
    read. There is no timeout: a provider that never answers is waited
    on until the connection ends, which is `closed`. A provider that
    finishes the scope without answering does not know the request, or
    the connection is one it is ending: either is `unanswered`."""
    return await _one_shot.execute(handle, frame, request.encode, response.decode, _settle)
