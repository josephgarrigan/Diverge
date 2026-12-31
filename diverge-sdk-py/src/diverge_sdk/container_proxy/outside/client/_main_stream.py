"""A scope's main stream after its opening, read to the finish.

Private: the one reader behind every stream an executor of the proxy's
scopes hands back (a begin's conversation or activity, a tree, a read,
an exec's output, a terminal's, an HTTP answer), each of which says what
an item is, what a refusal is, and names its own error.
"""

from __future__ import annotations

from collections.abc import AsyncIterator, Callable
from dataclasses import dataclass
from typing import Generic, Literal, TypeAlias, TypeVar

from diverge_sdk.wire.credit import Receiver
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

__all__ = ["StreamFailure", "Item", "Refusal", "Read", "Fail", "MainStream"]

T = TypeVar("T")
R = TypeVar("R")

StreamFailure = Literal["closed", "frame", "misrouted", "response", "refused", "too_large"]
"""Why a main stream stopped short of its finish."""


@dataclass(frozen=True, slots=True)
class Item(Generic[T]):
    """One item of the stream."""

    item: T


@dataclass(frozen=True, slots=True)
class Refusal(Generic[R]):
    """The proxy's refusal, which ends the stream."""

    refusal: R


Read: TypeAlias = Callable[[bytes], Item[T] | Refusal[R] | Literal["misrouted", "too_large"]]
"""How one response is read: the item it is, the proxy's refusal that
ends the stream, its word that what comes next is over `MAX_VALUE_SIZE`,
which ends it too, or a response that cannot be on this stream at all. A
raise is a response that would not decode."""

Fail: TypeAlias = Callable[[StreamFailure, R | None], Exception]
"""The error a stream ends with, made by the stream's own class: the
kind, and the refusal on `refused`."""


class MainStream(Generic[T, R]):
    """The responses on a scope after its opening, each read by `read`,
    until the proxy's finish, which ends the iteration and is never an
    item. The rules, the Rust's `Stream`:

    1. Zero or more items, then the end, or exactly one error and the
       end. Every error is terminal: `recv` after it is `None`.
    2. The connection ending with the scope open is `closed`; a frame
       that would not decode, `frame`; a frame that is not a response,
       `misrouted`; a response this stream cannot read, `response`; the
       proxy's refusal, `refused`, carrying it; its word that what comes
       next is over the limit, `too_large`.
    3. There is no timeout: a quiet scope is a scope still running.
    4. Leaving an `async for` early, or `close`, lets go of the scope's
       answer, which sends the request's cancel where it has one: what
       the Rust's drop does, said here."""

    __slots__ = ("_receiver", "_read", "_fail")

    def __init__(self, receiver: Receiver[bytes], read: Read[T, R], fail: Fail[R]) -> None:
        self._receiver: Receiver[bytes] | None = receiver
        self._read = read
        self._fail = fail

    @property
    def terminated(self) -> bool:
        """Whether the stream has ended, by its finish or an error."""
        return self._receiver is None

    async def recv(self) -> T | None:
        """The next item, or `None` at the finish. Rules 1 and 2."""
        receiver = self._receiver
        if receiver is None:
            return None
        data = await receiver.recv()
        if data is None:
            raise self._end("closed")
        try:
            frame = server_frame.decode(data)
        except FrameError as cause:
            raise self._end("frame") from cause
        if isinstance(frame, server_frame.ResponseFinish):
            self._receiver = None
            return None
        if not isinstance(frame, server_frame.Response):
            raise self._end("misrouted")
        try:
            read = self._read(frame.payload)
        except Exception as cause:
            raise self._end("response") from cause
        if isinstance(read, Item):
            return read.item
        if isinstance(read, Refusal):
            raise self._end("refused", read.refusal)
        raise self._end(read)

    def _end(self, kind: StreamFailure, refusal: R | None = None) -> Exception:
        self.close()
        return self._fail(kind, refusal)

    def close(self) -> None:
        """Rule 4: read nothing more. Closing it twice, or after its end,
        is nothing."""
        receiver, self._receiver = self._receiver, None
        if receiver is not None:
            receiver.close()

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
