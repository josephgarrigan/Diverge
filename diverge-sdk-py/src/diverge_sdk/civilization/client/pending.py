"""One answer that may be waited for, or cancelled."""

from __future__ import annotations

import asyncio
from typing import Generic, TypeVar

from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.client.scope import Scope
from diverge_sdk.wire.decode import Decode
from diverge_sdk.wire.encode import Encode
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .cancel import Cancel
from .error import OneShotError
from .one_shot import open

__all__ = ["Pending", "execute"]

Q = TypeVar("Q")
A = TypeVar("A")


class Pending(Generic[A]):
    """An answer not yet come: a message sent and not yet taken, say.
    `wait` reads it, or the finish with none before it; `cancel` ends the
    scope where the cancel arrives. Nothing is sent on a cancelled scope
    but its finish, so a cancel says nothing of whether the message had
    been taken: an answer the civilization sent before the cancel arrived is
    still read by `wait`, and none comes after it."""

    __slots__ = ("_scope", "_decode", "_cancel")

    def __init__(self, handle: Handle, scope: Scope, decode: Decode[A]) -> None:
        self._scope = scope
        self._decode = decode
        self._cancel = Cancel(handle, scope.scope)

    @property
    def scope(self) -> int:
        """The scope's number."""
        return self._scope.scope

    async def wait(self) -> A | None:
        """The one answer, or `None`. The first frame on the scope decides:

        1. A response: the answer, decoded, whichever it is; the finish
           after it is read by nobody.
        2. The finish: no answer before it, `None`. A cancel ends a scope
           so, and so does a request the civilization could not serve.
        3. Any other frame: the `misrouted` error.
        4. Nothing, the connection gone: the `closed` error.

        The task awaiting this cancelled lets go of the scope, which sends
        its cancel."""
        scope = self._scope
        scope.request_receiver.close()
        try:
            data = await scope.response_receiver.recv()
        except asyncio.CancelledError:
            scope.response_receiver.close()
            raise
        scope.response_receiver.disarm()
        if data is None:
            raise OneShotError("closed")
        try:
            frame = server_frame.decode(data)
        except FrameError as cause:
            raise OneShotError("frame") from cause
        if isinstance(frame, server_frame.Response):
            try:
                return self._decode(frame.payload)
            except Exception as cause:
                raise OneShotError("response") from cause
        if isinstance(frame, server_frame.ResponseFinish):
            return None
        raise OneShotError("misrouted")

    async def cancel(self) -> None:
        """End the scope where the cancel arrives, whether or not the
        answer was sent."""
        await self._cancel.cancel()


async def execute(handle: Handle, request: Q, encode: Encode[Q], decode: Decode[A]) -> Pending[A]:
    """Send `request` and hand back its pending answer. A scope that did
    not open is the `OpenError`."""
    scope = await open(handle, request, encode)
    return Pending(handle, scope, decode)
