"""Opening the scope and reading its one answer."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from ...server import response
from .. import request
from .execute_handle import ExecuteHandle

__all__ = ["execute", "ExecuteError", "ExecuteErrorKind"]

ExecuteErrorKind = Literal[
    "send", "request", "closed", "frame", "unanswered", "misrouted", "response", "not_found", "unauthorized", "unauthorized_with_error", "unauthorized_with_message", "civilization"
]
"""Why a connect did not connect."""

_SAYS: dict[ExecuteErrorKind, str] = {
    "send": "the request never went out",
    "request": "agents connect request did not serialize",
    "closed": "connection ended before the connect answered",
    "frame": "agents connect answer did not decode",
    "unanswered": "the connect finished without an answer",
    "misrouted": "a frame arrived that does not belong on the main stream",
    "response": "agents connect answer did not parse",
    "not_found": "no agent is the one named",
    "unauthorized": "the request was not authorized",
    "unauthorized_with_error": "the authorizer gave no answer",
    "unauthorized_with_message": "the request was not authorized",
    "civilization": "the civilization could not connect to the agent",
}


class ExecuteError(Exception):
    """A connect that did not connect.

    Seven of the kinds are this end's view of something going wrong: the
    request never went out (`send`) or would not serialize (`request`);
    the connection ended before anything came back (`closed`); what came
    back was not a frame (`frame`); the scope finished without an answer
    (`unanswered`); a frame arrived that does not belong on the main
    stream (`misrouted`); the response did not parse (`response`). The
    last five are the civilization saying so itself, and they are the only
    ones that mean the exchange worked: no agent is the one named
    (`not_found`), the request was not authorized
    (`unauthorized`, or `unauthorized_with_error`, its error why the
    authorizer gave no answer, or `unauthorized_with_message`, its error
    the authorizer's message), or the
    civilization failed (`civilization`, its error in `error`). The parser's or the
    sender's own error is the cause."""

    kind: ExecuteErrorKind
    """Which."""
    error: shared_error.Error
    """The civilization's own error, on `civilization`; `None` otherwise."""

    def __init__(self, kind: ExecuteErrorKind, error: shared_error.Error = None) -> None:
        super().__init__(_SAYS[kind])
        self.kind = kind
        self.error = error


async def execute(handle: Handle, frame: request.Frame) -> ExecuteHandle:
    """Open an agents connect on `handle` and read the civilization's one
    answer: the `ExecuteHandle` when the agent is connected, else the
    `ExecuteError` saying why it is not. The scope's request receiver is
    let go of unread: the civilization opens no channel of its own on a
    connect."""
    try:
        payload = request.encode(frame)
    except Exception as cause:
        raise ExecuteError("request") from cause
    try:
        scope = await handle.send_request(payload)
    except Exception as cause:
        raise ExecuteError("send") from cause
    scope.request_receiver.close()
    data = await scope.response_receiver.recv()
    if data is None:
        raise ExecuteError("closed")
    try:
        envelope = server_frame.decode(data)
    except FrameError as cause:
        scope.response_receiver.close()
        raise ExecuteError("frame") from cause
    if isinstance(envelope, server_frame.ResponseFinish):
        raise ExecuteError("unanswered")
    if not isinstance(envelope, server_frame.Response):
        scope.response_receiver.close()
        raise ExecuteError("misrouted")
    try:
        answer = response.decode(envelope.payload)
    except Exception as cause:
        scope.response_receiver.close()
        raise ExecuteError("response") from cause
    if answer == "connected":
        return ExecuteHandle(handle, scope)
    # Any other answer is the scope's only one: its finish follows, and
    # nothing is left to stop.
    scope.response_receiver.disarm()
    if isinstance(answer, response.UnauthorizedWithError):
        raise ExecuteError("unauthorized_with_error", answer.unauthorized_with_error)
    if isinstance(answer, response.UnauthorizedWithMessage):
        raise ExecuteError("unauthorized_with_message", answer.unauthorized_with_message)
    if isinstance(answer, response.ErrorVariant):
        raise ExecuteError("civilization", answer.error)
    raise ExecuteError(answer)
