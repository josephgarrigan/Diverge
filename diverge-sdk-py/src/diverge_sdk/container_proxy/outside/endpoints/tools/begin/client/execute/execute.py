"""Opening the scope, and hearing that it has begun."""

from __future__ import annotations

from diverge_sdk.container_proxy.outside.client import _opening
from diverge_sdk.container_proxy.outside.client.ask import Ask, from_tools
from diverge_sdk.container_proxy.outside.client.asks import Asks
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.containers.request.which import Index, OwnerVariant
from diverge_sdk.shared.error import JsonValue
from diverge_sdk.wire.client.handle import Handle

from ...server.channel_request import frame as channel_request
from ...server.response import frame as response
from ..request import frame as request
from .events import Events
from .error import ExecuteError
from .execute_handle import ExecuteHandle

__all__ = ["execute"]


async def execute(
    handle: Handle,
    arguments: JsonValue,
    template: str,
    which: Index | OwnerVariant,
    image: Image,
) -> tuple[ExecuteHandle, Asks[Ask], Events, response.Registered]:
    """Begin the server's work on a tool container: open the scope carrying
    `arguments`, `template`, the id of the template the container is made
    from, `which` record of it the container is, and `image`, the image it
    runs (the `image` of the run request the server is serving) and wait
    for the proxy to say it has begun.

    Reads exactly one frame off the main stream before returning, because
    nothing may be opened on the scope before its `Begun`: a refusal is
    `refused`, the container's server's own words; a finish first is
    `unanswered`; a word about activity first is a proxy out of
    order, `misrouted`. The main stream then carries the proxy's two words
    about the container's activity, which the `Events` hand out, and its
    end is how theirs is heard. What comes back is the handle, the asks
    the proxy will open, the events, and the name the
    container's MCP server gives itself."""
    try:
        scope = await _opening.open(handle, lambda: request.encode(request.of(arguments, template, which, image)))
        payload = _opening.answer(await scope.response_receiver.recv())
    except _opening.Failure as failure:
        raise ExecuteError(failure.kind) from failure.__cause__
    try:
        frame = response.decode(payload)
    except Exception as cause:
        raise ExecuteError("response") from cause
    if frame == "too_large":
        scope.response_receiver.close()
        scope.request_receiver.close()
        raise ExecuteError("too_large")
    if isinstance(frame, response.ErrorVariant):
        scope.response_receiver.close()
        scope.request_receiver.close()
        raise ExecuteError("refused", frame.error)
    if not isinstance(frame, response.Begun):
        # Nothing comes before `Begun`; anything else first is a proxy out
        # of order, which is a frame this end cannot place.
        scope.response_receiver.close()
        scope.request_receiver.close()
        raise ExecuteError("misrouted")
    return (
        ExecuteHandle(handle, scope.scope),
        Asks(scope.request_receiver, _decode_ask),
        Events(scope.response_receiver),
        frame.begun,
    )


def _decode_ask(payload: bytes) -> Ask:
    """This family's asks, decoded into the shared owned form."""
    return from_tools(channel_request.decode(payload))
