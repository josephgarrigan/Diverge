"""One request, one answer."""

from __future__ import annotations

import asyncio
from typing import TypeVar

from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.client.scope import Scope
from diverge_sdk.wire.decode import Decode
from diverge_sdk.wire.encode import Encode
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .error import OneShotError, OpenError

__all__ = ["Error", "open", "answer", "execute"]

Q = TypeVar("Q")
A = TypeVar("A")

Error = OneShotError
"""A one-answer exchange that produced no answer: see `OneShotError`."""


async def open(handle: Handle, request: Q, encode: Encode[Q]) -> Scope:
    """Encode `request` and open a scope with it. The two ways this fails
    are the request not encoding and the frame not sending: the
    `OpenError` of that kind, the cause beneath it."""
    try:
        payload = encode(request)
    except Exception as cause:
        raise OpenError("request") from cause
    try:
        return await handle.send_request(payload)
    except Exception as cause:
        raise OpenError("send") from cause


def read(data: bytes, decode: Decode[A]) -> A:
    """The answer a first frame on a scope is: a response decoded; the
    finish is `unanswered`; anything else `misrouted`."""
    try:
        frame = server_frame.decode(data)
    except FrameError as cause:
        raise OneShotError("frame") from cause
    if isinstance(frame, server_frame.Response):
        try:
            return decode(frame.payload)
        except Exception as cause:
            raise OneShotError("response") from cause
    if isinstance(frame, server_frame.ResponseFinish):
        raise OneShotError("unanswered")
    raise OneShotError("misrouted")


async def answer(scope: Scope, decode: Decode[A]) -> A:
    """The one answer on `scope`, read and decoded.

    One frame is the answer. The scope's requests are read by nobody, and
    the finish that follows the answer is taken and let go of: once
    answered, nothing is left to stop. The task awaiting this cancelled
    before the answer lets go of the scope, which sends the request's
    cancel where it has one (see `wire.cancel`), and the cancellation
    goes on up; a request with no cancel is let go of the same, and its
    answer is discarded where it lands."""
    scope.request_receiver.close()
    try:
        data = await scope.response_receiver.recv()
    except asyncio.CancelledError:
        scope.response_receiver.close()
        raise
    scope.response_receiver.disarm()
    if data is None:
        raise OneShotError("closed")
    return read(data, decode)


async def execute(handle: Handle, request: Q, encode: Encode[Q], decode: Decode[A]) -> A:
    """Send `request` and read its one answer: the response frame,
    whichever answer it is. The scope's finish follows and is not waited
    for; the civilization opens no channel on a one-answer scope. The absence
    of an answer is the `OneShotError` of its kind."""
    try:
        scope = await open(handle, request, encode)
    except OpenError as error:
        raise OneShotError(error.kind) from error
    return await answer(scope, decode)
