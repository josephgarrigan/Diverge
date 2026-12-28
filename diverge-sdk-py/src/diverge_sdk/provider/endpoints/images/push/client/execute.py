"""Performing a push: opening the scope, answering the provider's asks
for the image, and the push as it is told."""

from __future__ import annotations

import asyncio
from collections.abc import Coroutine
from typing import Any, Literal

from diverge_sdk.provider.client.oci_store import OciStore
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.credit import Receiver
from diverge_sdk.wire.frame import server as server_frame

from .... import _execute
from ....containers.client import ask as asks
from ....containers.client.answer import answer_oci
from ..server import channel_request, response
from . import request

__all__ = ["Kinds", "ExecuteStream", "ExecuteStreamError", "execute", "serve"]

Kinds = Literal[
    "insufficient_capacity", "unavailable", "proof_failed", "malformed", "unsupported", "platform_not_found", "refused"
]
"""What ends the push short of the image, beside the machinery's kinds:
the six refusals, and the provider's error, `refused`, its value the
error's `refusal`."""

ExecuteStream = _execute.ExecuteStream
"""The push, one `response.Frame` per item, in the order the provider
sends them: zero or more `blob` answers, then `pushed` or `exists`, then
the end. A refusal and the provider's error are the last thing, as an
`ExecuteStreamError` of its kind, with nothing after it."""

ExecuteStreamError = _execute.ExecuteStreamError
"""Why the stream stopped short of the image pushed: see `Kinds`."""

_running: set[asyncio.Task[None]] = set()
"""The serving loops and the answers in flight, held so that none is
collected while it runs."""


def _spawn(coroutine: Coroutine[Any, Any, None]) -> None:
    task = asyncio.get_running_loop().create_task(coroutine)
    _running.add(task)
    task.add_done_callback(_running.discard)


def _terminal(frame: response.Frame) -> _execute.Terminated | None:
    if isinstance(frame, response.ErrorVariant):
        return _execute.Terminated("refused", frame.error)
    if isinstance(frame, str):
        return _execute.Terminated(frame)
    return None


async def execute(handle: Handle, frame: request.Frame, store: OciStore) -> _execute.ExecuteStream[response.Frame]:
    """Ask the provider to push the image, answer what it asks of the
    image from `store`, and read what the push says.

    The serving task starts before the first frame is read: a provider
    that takes the image from the caller asks for its manifest, its blobs
    and the proof before it answers anything but progress, so `serve`
    runs right after the request goes out, answering every channel the
    provider opens on the scope from `store`, each ask on a task of its
    own, exactly as a run answers the same asks. It ends when the scope's
    request stream does.

    Reads nothing before returning. A caller opens one channel on a push,
    its cancel: the stream let go of before its finish sends it by
    itself, and the provider stops the push where it arrives."""
    scope = await _execute.open(handle, request.encode(frame))
    _spawn(serve(scope.request_receiver, handle, scope.scope, frame.image, store))
    return _execute.ExecuteStream(scope, response.decode, _terminal, asked=True)


async def serve(requests: Receiver[bytes], handle: Handle, scope: int, image: Image, store: OciStore) -> None:
    """Read every channel request the provider opens on `scope` and
    answer it from `store`, until the scope's request stream ends.
    `image` is the push's own, which every ask is about.

    A frame that is not a channel request is passed over. An ask that
    will not decode is a channel this end cannot serve, and is answered
    as such: the finish with nothing before it.

    What `execute` runs for the scope it opens, public for a caller that
    opened the push's scope itself and wants its asks answered from a
    store all the same: a civilization, which reads the provider's answers as
    they are and answers its asks from another source."""
    async for data in requests:
        try:
            envelope = server_frame.decode(data)
        except Exception:
            continue
        if not isinstance(envelope, server_frame.ChannelRequest):
            continue
        try:
            ask = channel_request.decode(envelope.payload)
        except Exception:
            _spawn(_finish(handle, scope, envelope.channel))
            continue
        if isinstance(ask, channel_request.OciManifest):
            owned: asks.Ask = asks.OciManifest(ask.oci_manifest.digest)
        elif isinstance(ask, channel_request.OciBlob):
            owned = asks.OciBlob(ask.oci_blob.digest)
        else:
            owned = asks.OciProve(ask.oci_prove)
        _spawn(answer_oci(handle, scope, envelope.channel, owned, image, store))


async def _finish(handle: Handle, scope: int, channel: int) -> None:
    """The channel's finish; a connection that will not take it has
    nobody to tell."""
    try:
        await handle.send_channel_response_finish(scope, channel)
    except Exception:
        return
