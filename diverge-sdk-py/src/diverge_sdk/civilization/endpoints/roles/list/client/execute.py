"""Opening the scope and reading it until the cancel, or the end."""

from __future__ import annotations

from typing import TYPE_CHECKING, TypeAlias

from diverge_sdk.civilization.client import stream
from diverge_sdk.civilization.client.cancel import Cancel
from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.wire.client.handle import Handle

from . import request

if TYPE_CHECKING:
    from ..server import response

__all__ = ["ExecuteStream", "OpenError", "execute"]

ExecuteStream: TypeAlias = "stream.ExecuteStream[response.Frame]"
"""The stream: one `response.Frame` per response, ended by the civilization's
finish. The response is imported where it is used: a `Role` holds
`grant.Grant`s, a grant over roles reaches by this list's `Filter`, and
naming the filter must not build the role first."""


async def execute(handle: Handle, frame: request.Frame) -> tuple[ExecuteStream, Cancel]:
    """Open the scope and hand back its stream and its `Cancel`, without
    reading anything: the civilization's first frame is the stream's. The
    stream ends at the civilization's finish, which a cancel provokes; a client
    that wants the list once reads to `listed` and cancels. A scope that
    did not open is the `OpenError`."""
    from ..server import response

    return await stream.execute_cancellable(handle, frame, request.encode, response.decode)
