"""One request, a stream of answers."""

from __future__ import annotations

from collections.abc import AsyncIterator
from typing import Generic, TypeAlias, TypeVar

from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.client.scope import Scope
from diverge_sdk.wire.decode import Decode
from diverge_sdk.wire.encode import Encode
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .cancel import Cancel
from .error import OpenError, StreamError
from .one_shot import open

__all__ = ["Decoder", "ExecuteStream", "OpenError", "StreamError", "execute", "execute_cancellable"]

Q = TypeVar("Q")
T = TypeVar("T")

Decoder: TypeAlias = Decode[T]
"""How a stream's item is read out of one response: the payload after
the envelope, to the item."""


class ExecuteStream(Generic[T]):
    """The responses on a scope, each decoded, until the finish, which
    ends the iteration and is never an item. The connection ending first
    is the `closed` error; a quiet scope is a scope still running.

    Letting go (see `wire.cancel`):

    1. `close`, or leaving an `async for` before the finish (`break`,
       `return`, a raise), lets go of the stream, which sends its
       request's cancel where it has one: the civilization stops the work where
       the cancel arrives.
    2. A stream read to its finish sends nothing.
    3. A request with no cancel sends nothing either way.

    A stream nobody reads stalls its sender, and only its sender."""

    __slots__ = ("_scope", "_decode", "_over")

    def __init__(self, scope: Scope, decode: Decoder[T], asked: bool = False) -> None:
        """Over `scope`'s responses. `asked` is `True` for the one kind of
        stream whose caller also reads what the server asks on the scope,
        and answers it; otherwise nobody does."""
        self._scope = scope
        self._decode = decode
        self._over = False
        if not asked:
            scope.request_receiver.close()

    @property
    def scope(self) -> int:
        """The scope's number, for a cancel."""
        return self._scope.scope

    def close(self) -> None:
        """Read nothing more: the stream is let go of, and where it has
        not finished its request's cancel is sent. Closing it twice, or
        after its finish, is nothing."""
        self._scope.response_receiver.close()

    async def recv(self) -> T | None:
        """The next item, or `None` at the finish; the `StreamError` of
        its kind for a stream that stopped short of it, after which the
        stream yields nothing."""
        if self._over:
            return None
        data = await self._scope.response_receiver.recv()
        if data is None:
            self._over = True
            raise StreamError("closed")
        try:
            frame = server_frame.decode(data)
        except FrameError as cause:
            self._over = True
            raise StreamError("frame") from cause
        if isinstance(frame, server_frame.Response):
            try:
                return self._decode(frame.payload)
            except Exception as cause:
                self._over = True
                raise StreamError("response") from cause
        self._over = True
        if isinstance(frame, server_frame.ResponseFinish):
            return None
        raise StreamError("misrouted")

    def __aiter__(self) -> AsyncIterator[T]:
        return self._iterate()

    async def _iterate(self) -> AsyncIterator[T]:
        """Reading to the end; leaving the loop early closes it."""
        try:
            while True:
                item = await self.recv()
                if item is None:
                    return
                yield item
        finally:
            self.close()


async def execute(handle: Handle, request: Q, encode: Encode[Q], decode: Decoder[T]) -> ExecuteStream[T]:
    """Send `request` and hand back its stream of answers. A scope that
    did not open is the `OpenError`."""
    scope = await open(handle, request, encode)
    return ExecuteStream(scope, decode)


async def execute_cancellable(
    handle: Handle, request: Q, encode: Encode[Q], decode: Decoder[T]
) -> tuple[ExecuteStream[T], Cancel]:
    """Send `request` and hand back its stream of answers and the cancel
    that ends it: one channel request on the scope, which the civilization acts
    on where it arrives, finishing the scope, and what was sent before it
    arrived stands."""
    scope = await open(handle, request, encode)
    return ExecuteStream(scope, decode), Cancel(handle, scope.scope)
