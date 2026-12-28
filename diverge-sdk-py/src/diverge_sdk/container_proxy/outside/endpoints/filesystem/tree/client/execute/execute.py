"""Opening the scope."""

from __future__ import annotations

from diverge_sdk.container_proxy.outside.client import _opening
from diverge_sdk.wire.client.handle import Handle

from ..request import frame as request
from .error import ExecuteError
from .execute_handle import ExecuteHandle
from .execute_stream import ExecuteStream

__all__ = ["execute"]


async def execute(handle: Handle) -> tuple[ExecuteStream, ExecuteHandle]:
    """Watch the container's tree.

    Reads nothing before returning: the proxy's first frame is the
    snapshot, or the error, and both are the stream's. The scope's inbox
    is let go of, because the proxy opens no channel on a tree; a stray
    one is dropped where it lands rather than growing forever."""
    try:
        scope = await _opening.open(handle, lambda: request.encode(request.Frame()))
    except _opening.Failure as failure:
        raise ExecuteError("send" if failure.kind == "send" else "request") from failure.__cause__
    scope.request_receiver.close()
    return ExecuteStream(scope.response_receiver), ExecuteHandle(handle, scope.scope)
