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
    "send", "request", "closed", "frame", "unanswered", "misrouted", "response", "not_found", "forbidden", "daemon"
]
"""Why a connect did not connect."""

_SAYS: dict[ExecuteErrorKind, str] = {
    "send": "the request never went out",
    "request": "tools connect request did not serialize",
    "closed": "connection ended before the connect answered",
    "frame": "tools connect answer did not decode",
    "unanswered": "the connect finished without an answer",
    "misrouted": "a frame arrived that does not belong on the main stream",
    "response": "tools connect answer did not parse",
    "not_found": "no tool is the one named",
    "forbidden": "the account is not allowed to connect to the tool",
    "daemon": "the daemon could not serve the tool",
}


class ExecuteError(Exception):
    """A connect that did not connect.

    Seven of the kinds are this end's view of something going wrong: the
    request never went out (`send`) or would not serialize (`request`);
    the connection ended before anything came back (`closed`); what came
    back was not a frame (`frame`); the scope finished without an answer
    (`unanswered`); a frame arrived that does not belong on the main
    stream (`misrouted`); the response did not parse (`response`). The
    last three are the daemon saying so itself, and they are the only
    ones that mean the exchange worked: no tool is the one named
    (`not_found`), the account is not allowed (`forbidden`), or the
    daemon could not serve the tool, a container that would not start
    (`daemon`, its error in `error`). The parser's or the
    sender's own error is the cause."""

    kind: ExecuteErrorKind
    """Which."""
    error: shared_error.Error
    """The daemon's own error, on `daemon`; `None` otherwise."""

    def __init__(self, kind: ExecuteErrorKind, error: shared_error.Error = None) -> None:
        super().__init__(_SAYS[kind])
        self.kind = kind
        self.error = error


async def execute(handle: Handle, frame: request.Frame) -> ExecuteHandle:
    """Open a connect on `handle` and read the daemon's one answer: the
    `ExecuteHandle` when the tool is connected, holding what the daemon
    told of the tool, its image, its template and its server's name, else the
    `ExecuteError` saying why it is not. The scope's request receiver is
    let go of unread: the daemon opens no channel of its own on a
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
    if isinstance(answer, response.Connected):
        return ExecuteHandle(handle, scope, answer.connected.image, answer.connected.template, answer.connected.name)
    # Any other answer is the scope's only one: its finish follows, and
    # nothing is left to stop.
    scope.response_receiver.disarm()
    if isinstance(answer, response.ErrorVariant):
        raise ExecuteError("daemon", answer.error)
    raise ExecuteError(answer)
