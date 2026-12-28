"""The shapes a provider exchange is performed over, beside the civilization's:
a stream whose terminal answers end it as errors, and a scope's cancel
by its endpoint's own payload.

Not a barrel's: every endpoint's `execute` imports it by path and
states its own names over it (its `ExecuteStream`, its
`ExecuteStreamError` and its `Cancel`), as each Rust endpoint defines
its own. A one-answer exchange is `_one_shot`.
"""

from __future__ import annotations

from collections.abc import AsyncIterator, Callable
from dataclasses import dataclass
from typing import Generic, TypeAlias, TypeVar

from diverge_sdk.civilization.client.error import OpenError
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.client.handle import Handle, SendError
from diverge_sdk.wire.client.scope import Scope
from diverge_sdk.wire.decode import Decode
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

__all__ = ["Cancel", "ExecuteStream", "ExecuteStreamError", "OpenError", "Terminal", "Terminated", "open"]

T = TypeVar("T")


class ExecuteStreamError(Exception):
    """A stream that ended other than by its finish: the connection
    ending (`closed`); a frame that could not be read (`frame`); a frame
    routed here by mistake (`misrouted`); a response that is not what
    the endpoint reads (`response`); or one of the endpoint's own
    terminal answers (`unsupported`, `already_open`, a `refused`
    carrying the provider's error as `refusal`, and the like). Every one
    is terminal: nothing is read after it."""

    kind: str
    """Which."""
    refusal: shared_error.Error | None
    """The provider's error, where the answer that ended the stream
    carried one."""

    def __init__(self, kind: str, refusal: shared_error.Error | None = None) -> None:
        super().__init__(f"the stream failed: {kind}")
        self.kind = kind
        self.refusal = refusal


@dataclass(frozen=True, slots=True)
class Terminated:
    """An answer that ends a stream as an error: the kind it fails by,
    and the provider's error where it carries one."""

    kind: str
    refusal: shared_error.Error | None = None


Terminal: TypeAlias = Callable[[T], Terminated | None]
"""Which answers end a stream as an error: for a frame, how it ends it;
`None` for an answer that is an item."""


def _never(_: object) -> Terminated | None:
    return None


class ExecuteStream(Generic[T]):
    """The responses on a scope, each decoded, until the finish, which
    ends the iteration and is never an item. An answer `terminal` names
    ends the stream as its `ExecuteStreamError`, as does the connection
    ending, a frame that will not read, or one that does not belong.
    Leaving the loop before the finish, or `close`, lets go of the
    stream, which sends its request's cancel where it has one (see
    `wire.cancel`). A stream nobody reads stalls its sender, and only
    its sender."""

    __slots__ = ("_scope", "_number", "_decode", "_terminal")

    def __init__(
        self,
        scope: Scope,
        decode: Decode[T],
        terminal: Callable[[T], Terminated | None] = _never,
        asked: bool = False,
    ) -> None:
        """Over `scope`'s responses. `asked` is `True` where the caller
        reads the scope's channel requests itself; otherwise nobody
        does."""
        self._scope: Scope | None = scope
        self._number = scope.scope
        self._decode = decode
        self._terminal = terminal
        if not asked:
            scope.request_receiver.close()

    @property
    def scope(self) -> int:
        """The scope's number."""
        return self._number

    @property
    def terminated(self) -> bool:
        """Whether the stream has ended, by its finish or an error."""
        return self._scope is None

    def close(self) -> None:
        """Read nothing more: let go of the stream, sending its cancel
        where it has not finished. Closing twice, or after the finish,
        is nothing."""
        if self._scope is not None:
            self._scope.response_receiver.close()
        self._scope = None

    def _end(self, error: ExecuteStreamError) -> ExecuteStreamError:
        self.close()
        return error

    async def recv(self) -> T | None:
        """The next item, or `None` at the finish; the
        `ExecuteStreamError` of its kind for a stream that ended
        otherwise, after which the stream yields nothing."""
        scope = self._scope
        if scope is None:
            return None
        data = await scope.response_receiver.recv()
        if data is None:
            raise self._end(ExecuteStreamError("closed"))
        try:
            frame = server_frame.decode(data)
        except FrameError as cause:
            raise self._end(ExecuteStreamError("frame")) from cause
        if isinstance(frame, server_frame.ResponseFinish):
            self._scope = None
            return None
        if not isinstance(frame, server_frame.Response):
            raise self._end(ExecuteStreamError("misrouted"))
        try:
            item = self._decode(frame.payload)
        except Exception as cause:
            raise self._end(ExecuteStreamError("response")) from cause
        terminal = self._terminal(item)
        if terminal is not None:
            raise self._end(ExecuteStreamError(terminal.kind, terminal.refusal))
        return item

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


class Cancel:
    """A scope's cancel: one channel request, the endpoint's own payload,
    on the scope. It needs no room and never waits; the provider acts on
    it where it arrives, answers its channel with a bare finish, sends
    nothing more on the scope but its finish, and what was sent before
    stands. A scope already finished, or a connection gone, takes the
    cancel nowhere, and that is not an error: the stream has ended on
    its own."""

    __slots__ = ("_handle", "_scope", "_payload")

    def __init__(self, handle: Handle, scope: int, payload: bytes) -> None:
        self._handle = handle
        self._scope = scope
        self._payload = payload

    @property
    def scope(self) -> int:
        """The scope's number."""
        return self._scope

    async def cancel(self) -> None:
        """Ask the provider to finish the scope."""
        try:
            channel = await self._handle.send_channel_request(self._scope, self._payload)
        except SendError:
            return
        # The cancel's own channel is answered by its bare finish, read by
        # nobody.
        channel.response_receiver.close()


async def open(handle: Handle, payload: bytes) -> Scope:
    """Open a scope with `payload`: the `send` `OpenError` where the
    frame will not go, the `SendError` its cause."""
    try:
        return await handle.send_request(payload)
    except Exception as cause:
        raise OpenError("send") from cause
