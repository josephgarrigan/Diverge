"""Asking how much the caller may still use."""

from __future__ import annotations

from diverge_sdk.civilization.client import one_shot
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["execute"]


async def execute(handle: Handle) -> response.Frame:
    """Ask a provider how much the caller may still use: the five counts
    of bytes. It takes no request, as `info` takes none, reads one frame
    and leaves. A capacity answer has no failure variant, so every
    failure is the machinery underneath: the `OneShotError` of its
    kind."""
    return await one_shot.execute(handle, None, request.encode, response.decode)
