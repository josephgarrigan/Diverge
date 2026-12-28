"""Opening the scope, and answering the civilization's asks."""

from __future__ import annotations

import asyncio
from typing import TypeAlias

from diverge_sdk.civilization.client import stream
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.civilization.client.one_shot import open
from diverge_sdk.provider.client.oci_store import OciStore
from diverge_sdk.provider.endpoints.images.push.client.execute import serve
from diverge_sdk.wire.client.handle import Handle

from ..server import response
from . import request

__all__ = ["OpenError", "ExecuteStream", "execute"]

ExecuteStream: TypeAlias = stream.ExecuteStream[response.Frame]
"""The stream of a push: one `response.Frame` per response, ended by the
civilization's finish."""

_serving: set[asyncio.Task[None]] = set()
"""The serving loops, held so that none is collected while it runs."""


async def execute(handle: Handle, frame: request.Frame, store: OciStore) -> ExecuteStream:
    """Ask the civilization to push the image, answer what it asks of the image
    from `store`, and hand back the stream of what it answers, without
    reading anything: zero or more blobs pulled, then the one answer that
    ends it (see `response.Frame`), then the civilization's finish. The rules:

    1. **The serving task starts before the first frame is read.** A
       provider that takes the image from the caller asks for its
       manifest, its blobs and the proof before it answers anything but
       progress, and the civilization carries each ask here. So a task is
       started right after the request goes out that reads every channel
       the civilization opens on the scope and answers it from `store`, each
       ask on a task of its own, exactly as a push put to a provider
       answers the same asks (the provider push's own `serve`: the
       civilization's asks are the provider's, byte for byte). It ends when
       the scope's request stream does, which the router closes with
       the scope.
    2. **A store that holds nothing is a caller with no image.** Every
       ask is then answered as not held, and the push succeeds only
       where a registry the provider uses serves the image.
    3. **The stream closed before the finish sends the push's cancel**
       by itself, and the civilization stops the push where it arrives (see
       `wire.cancel`).

    A scope that did not open is the `OpenError`."""
    scope = await open(handle, frame, request.encode)
    task = asyncio.get_running_loop().create_task(serve(scope.request_receiver, handle, scope.scope, frame.image, store))
    _serving.add(task)
    task.add_done_callback(_serving.discard)
    return stream.ExecuteStream(scope, response.decode, asked=True)
