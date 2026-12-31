"""Opening the scope, and reading whether it is held."""

from __future__ import annotations

import asyncio

from diverge_sdk.provider.endpoints.images.read.client.execute.execute_handle import ExecuteHandle
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from ...server import response
from .. import request
from .error import ExecuteError

__all__ = ["execute"]


async def execute(handle: Handle, frame: request.Frame) -> ExecuteHandle:
    """Open the civilization's read scope of the one image `frame` names on
    `handle`, read the civilization's answer, and hold the scope where it is
    held.

    The first frame on the main stream answers the request: `held` is the
    `ExecuteHandle`, every ask on it answered on its own channel, its
    `platforms` the first the civilization found and every later held and the
    settled read by its `more`; every other
    answer is the `ExecuteError` of the kind it is: `not_found`,
    `unauthorized`, `unauthorized_with_error`,
    `unauthorized_with_message` and
    `civilization`, the scope finishing behind them with no ask answered. A
    finish before any answer, or anything else first, is `unanswered`:
    a settled is never first, a civilization that held nothing says not found.

    There is no timeout: a civilization that never answers is waited on until
    the connection ends, and that is `closed`. The task awaiting this
    cancelled before the answer lets go of the scope, which sends its
    cancel."""
    try:
        payload = request.encode(frame)
    except Exception as cause:
        raise ExecuteError("request") from cause
    try:
        scope = await handle.send_request(payload)
    except Exception as cause:
        raise ExecuteError("send") from cause
    # The civilization opens no channel on a read scope.
    scope.request_receiver.close()
    try:
        data = await scope.response_receiver.recv()
    except asyncio.CancelledError:
        scope.response_receiver.close()
        raise
    if data is None:
        raise ExecuteError("closed")
    try:
        envelope = server_frame.decode(data)
    except FrameError as cause:
        scope.response_receiver.close()
        raise ExecuteError("frame") from cause
    # A router puts only a response and its finish on a scope's response
    # stream, so the only other thing this can be is a finish arriving
    # first: a scope that ended without saying anything.
    if not isinstance(envelope, server_frame.Response):
        scope.response_receiver.close()
        raise ExecuteError("unanswered")
    try:
        answer = response.decode(envelope.payload)
    except Exception as cause:
        scope.response_receiver.close()
        raise ExecuteError("response") from cause
    if isinstance(answer, response.Held):
        return ExecuteHandle(handle, scope.scope, scope.response_receiver, answer.held.platforms)
    if answer == "settled":
        scope.response_receiver.close()
        raise ExecuteError("unanswered")
    # Not held: the finish follows at once, and is read by nobody.
    scope.response_receiver.disarm()
    if isinstance(answer, response.UnauthorizedWithError):
        raise ExecuteError("unauthorized_with_error", answer.unauthorized_with_error)
    if isinstance(answer, response.UnauthorizedWithMessage):
        raise ExecuteError("unauthorized_with_message", answer.unauthorized_with_message)
    if isinstance(answer, response.ErrorVariant):
        raise ExecuteError("civilization", answer.error)
    raise ExecuteError(answer)
