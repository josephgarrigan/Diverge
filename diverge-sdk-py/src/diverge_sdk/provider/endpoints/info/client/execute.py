"""Asking what a provider is."""

from __future__ import annotations

from diverge_sdk.civilization.client import one_shot
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["execute"]


async def execute(handle: Handle) -> response.Frame:
    """Ask a provider what it is: its version and its capabilities.

    It takes no request: an info request carries nothing, so there
    would be nothing to hand over. It reads one frame and leaves; the
    finish that follows the answer is never read. There is no timeout: a
    provider that never answers is waited on until the connection dies.

    It fails five ways and none of them is a refusal: an info answer has
    no failure variant, because a provider that could not say what it
    is could not have received the question. Every failure is the
    machinery underneath, the `OneShotError` of its kind: the request
    not sent, the connection ending, the scope finished without an
    answer, a frame that will not read, or an answer that will not
    parse."""
    return await one_shot.execute(handle, None, request.encode, response.decode)
