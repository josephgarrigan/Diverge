"""`AHEAD` frames ahead: how a reader keeps its sender from outrunning it.

Every stream on a connection (a scope's responses, a scope's channel
requests, a channel's responses, in either direction) is paced by its
reader. The rules:

1. Every stream opens with room for exactly `AHEAD` frames.
2. A sender sends a response, a channel request or a channel response
   only while it has room, and sending spends it. Without room the send
   waits (`Window.take`); only that stream waits, and the connection
   carries every other one meanwhile.
3. A finish needs no room and never waits: a reader's queue holds at
   most `AHEAD` frames and the finish behind them (`DEPTH`).
4. The reader gives room back (`Kind.RESPONSES`, `Kind.REQUESTS`) when
   its consumer TAKES a frame off the queue, not when the frame is
   filed, one credit for each frame taken. One frame is being worked on
   while up to `AHEAD` more wait; that is the whole of "ahead". A credit
   says that and nothing else.
5. A reader that reads no more sends nothing for it: its stream stays
   open, and its sender holds no room. What stops a sender is a cancel
   (see `wire.cancel`), which is a frame of the thing it stops, and
   which a reader that is let go of sends of its own accord where its
   stream has one (`Receiver.arm`).
6. A cancel needs no room and never waits, as a finish does not: it is
   not filed in a reader's queue, and is acted on where it arrives.
7. A frame that arrives on a stream whose queue is full broke rule 2,
   and ends the connection. A credit for a stream the sender does not
   know, one that already ended, is nothing.
8. A scope that finishes or is cancelled, a channel that is cancelled,
   or a connection that ends, ends every window under it, and a send
   waiting on one returns (`Ended`).
9. Opening a scope is not paced: a server reads requests as its session
   yields them.
10. A sender may wait for all its room to come back without spending
    any (`Window.ready`): all of it back, `AHEAD` again, is every frame
    it sent on the stream taken by the reader's consumer (rule 4), the
    receipt.

Which bounds memory, everywhere: what can sit in a queue is `AHEAD`
frames and one finish per stream, beside the one its consumer is
working on, and a frame of content is at most `CHUNK_SIZE` and its
header.

In one event loop the Rust's channels are plain calls: a `Receiver` is
the queue and its own sending end, which the router `file`s into, and a
reader posts what it owes through a function, its `Outbox`.
"""

from __future__ import annotations

import asyncio
from collections import deque
from collections.abc import AsyncIterator, Callable
from dataclasses import dataclass
from enum import IntEnum
from typing import Generic, Literal, TypeAlias, TypeVar

from diverge_sdk import AHEAD

from .frame.kind import CHANNEL_RESPONSE_FINISH, RESPONSE_FINISH

__all__ = [
    "DEPTH",
    "Kind",
    "Credit",
    "Cancel",
    "Post",
    "Outbox",
    "Ended",
    "Window",
    "Receiver",
    "Filer",
    "Overrun",
    "finishes",
    "receiver",
    "file",
]

T = TypeVar("T")

DEPTH = AHEAD + 1
"""How many frames a reader's queue holds: `AHEAD` frames, and the
finish (rule 3)."""


class Kind(IntEnum):
    """What a credit says, as the one byte of its payload: room for one
    more frame, on one of the two kinds of stream."""

    RESPONSES = 0
    """Room for one more frame on the response stream the header names:
    channel `0` for the scope's own responses, `N` for channel `N`'s."""
    REQUESTS = 1
    """Room for one more channel request in the scope."""

    @classmethod
    def of(cls, byte: int | None) -> Kind | None:
        """The kind a byte names; `None` for one this revision does not."""
        if byte == 0:
            return cls.RESPONSES
        if byte == 1:
            return cls.REQUESTS
        return None


@dataclass(frozen=True, slots=True)
class Credit:
    """One credit to send: the stream it is for, and what it says.
    Rule 4, as a reader posts it."""

    scope: int
    """The scope."""
    channel: int
    """The channel, in the numbering of the end sending the stream; `0`
    for the scope's own responses and for its channel requests."""
    kind: Kind
    """What it says."""


@dataclass(frozen=True, slots=True)
class Cancel:
    """A cancel a reader sends when it is let go of before its stream's
    finish (rule 5): the cancel of the scope it reads the answer of, or
    of the one channel it reads the answer on.

    The epochs are what make a late one nothing: a scope's or a
    channel's number may be minted again once it has ended, and a cancel
    is sent only while the scope, and the channel, are still the ones it
    was made for."""

    scope: int
    """The scope the cancel is sent in."""
    epoch: int
    """Which opening of that scope's number it was made for."""
    channel: tuple[int, int] | None
    """The channel it cancels, and which opening of that number it was
    made for; `None` for the scope's own cancel."""
    payload: bytes
    """The channel request's payload that is the cancel."""


Post: TypeAlias = Credit | Cancel
"""What a reader posts to its connection: a credit it owes (rule 4), or
the cancel it sends on being let go of (rule 5)."""

Outbox: TypeAlias = Callable[[Post], None]
"""Where a reader posts: the connection's outbox, which sends what it is
given beside whatever reads."""

Ended: TypeAlias = Literal["scope", "connection", "cancelled"]
"""Why a send will not happen (rule 8): the scope finished (or, of one
channel's window, its answer did); the connection ended; or the stream's
reader cancelled it, the scope or the one channel."""


class Window:
    """One outgoing stream's room, shared by whoever sends on it and
    whoever routes its credits. Opens with room for `AHEAD` frames (rule
    1)."""

    __slots__ = ("_room", "_ended", "_waiting")

    def __init__(self) -> None:
        self._room = AHEAD
        self._ended: Ended | None = None
        self._waiting: list[asyncio.Future[None]] = []

    async def _changed(self) -> None:
        waiter: asyncio.Future[None] = asyncio.get_running_loop().create_future()
        self._waiting.append(waiter)
        try:
            await waiter
        finally:
            if waiter in self._waiting:
                self._waiting.remove(waiter)

    def _wake(self) -> None:
        waiting, self._waiting = self._waiting, []
        for waiter in waiting:
            if not waiter.done():
                waiter.set_result(None)

    async def take(self) -> Ended | None:
        """Wait for room, and spend it (rule 2): `None` once spent; or why
        there is no stream (rule 8), which outranks room. Cancelled while
        waiting, nothing was spent."""
        while True:
            if self._ended is not None:
                return self._ended
            if self._room > 0:
                self._room -= 1
                return None
            await self._changed()

    async def ready(self) -> bool:
        """Wait for all the room to come back without spending any (rule
        10): `True` once the stream has `AHEAD` again, every frame sent on
        it taken, and `False` once the stream ended (rule 8), which
        outranks room as it does in `take`."""
        while True:
            if self._ended is not None:
                return False
            if self._room >= AHEAD:
                return True
            await self._changed()

    def ended(self) -> Ended | None:
        """Why the stream ended, once it has (rule 8); `None` while it is
        open."""
        return self._ended

    async def over(self) -> Ended:
        """Returns once the stream has ended (rule 8), with why: what a
        sender whose work has a cost of its own waits on beside that
        work to stop it."""
        while self._ended is None:
            await self._changed()
        return self._ended

    def apply(self, kind: Kind = Kind.RESPONSES) -> None:
        """A credit arrived: room for one more."""
        del kind
        self._room += 1
        self._wake()

    def end(self, why: Ended) -> bool:
        """Rule 8. The first ending stands, and `True` is this call having
        been it: what lets two ends of one stream (a handler finishing
        it, a cancel arriving for it) settle between them which sends its
        finish, so that exactly one does."""
        if self._ended is not None:
            return False
        self._ended = why
        self._wake()
        return True


class Receiver(Generic[T]):
    """A reader of one stream: items in the order they arrived (for a
    stream of the wire, whole frames, header included), with what it
    owes told as rule 4 says. Read with `recv` or `async for`; `None` is
    the end: after the finish, or with the connection.

    The rules:

    1. Every item a consumer takes, from the queue or handed straight to
       a reader already waiting, is told to `took`. That is what gives
       the far end room for one more, so what the queue holds is at most
       `AHEAD` items ahead of its reader (`depth`).
    2. The stream is over for the reader once it takes the finish, or
       the end.
    3. `close` reads nothing more: the queue is emptied and closed, and
       where the stream is not over the cancel the reader was armed with
       (`arm`) is sent, once. A reader armed with none sends nothing:
       its stream stays open, and its sender holds no room. It is the
       Rust's drop as well as its `close`: a reader let go of without
       it keeps its stream open, since nothing in this language runs on
       its own when an object is dropped.
    4. Iterating it with `async for` is reading it to the end; leaving
       the loop early (`break`, `return`, a raise) lets go of it, as
       the iterator is closed.
    5. `disarm` is for a reader that has what it came for, on a stream
       with nothing left but its finish: it sends no cancel from then on,
       and what still arrives is taken and discarded, rule 1 kept.
    6. The feeding end `push`es and `end`s; ending it twice, or pushing
       after an end, is nothing.
    """

    __slots__ = ("_items", "_waiting", "_took", "_finishes", "_closed", "_done", "_discarding", "_cancel")

    def __init__(self, took: Callable[[T], None] | None = None, finishes: Callable[[T], bool] | None = None) -> None:
        self._items: deque[T] = deque()
        self._waiting: deque[asyncio.Future[T | None]] = deque()
        self._took = took
        self._finishes = finishes
        self._closed = False
        self._done = False
        self._discarding = False
        self._cancel: Callable[[], None] | None = None

    def _taken(self, item: T) -> None:
        """Rule 1, and rule 2 for a finish."""
        if self._finishes is not None and self._finishes(item):
            self._done = True
        if self._took is not None:
            self._took(item)

    def push(self, item: T) -> None:
        """One more item, handed straight to a waiting reader if any."""
        if self._closed:
            return
        if self._discarding:
            self._taken(item)
            return
        while self._waiting:
            waiter = self._waiting.popleft()
            if not waiter.done():
                waiter.set_result(item)
                return
        self._items.append(item)

    def end(self) -> None:
        """The feeding end is done: every reader waiting is woken with
        `None`, after what is queued."""
        if self._closed:
            return
        self._closed = True
        self._wake_all()

    def _wake_all(self) -> None:
        while self._waiting:
            waiter = self._waiting.popleft()
            if not waiter.done():
                waiter.set_result(None)

    def arm(self, cancel: Callable[[], None]) -> None:
        """Give the reader the cancel rule 3 sends: the one its stream's
        own protocol defines for it."""
        self._cancel = cancel

    def close(self) -> None:
        """Rule 3: read nothing more, and send the armed cancel where the
        stream is not over."""
        if self._discarding:
            return
        self._items.clear()
        self.end()
        if self._done:
            return
        self._done = True
        cancel, self._cancel = self._cancel, None
        if cancel is not None:
            cancel()

    def disarm(self) -> None:
        """Rule 5: the reader has what it came for, and lets go of the
        stream without stopping it."""
        self._cancel = None
        if self._done or self._discarding or self._closed:
            return
        self._discarding = True
        while self._items:
            self._taken(self._items.popleft())
        self._wake_all()

    @property
    def closed(self) -> bool:
        """Whether nothing more is filed: the feeding end ended, or the
        reader let go."""
        return self._closed

    @property
    def depth(self) -> int:
        """How many items wait to be taken."""
        return len(self._items)

    async def recv(self) -> T | None:
        """The next item, waiting for it; `None` at the end. Rules 1 and 2.
        A wait cancelled takes nothing."""
        if self._items:
            item = self._items.popleft()
            self._taken(item)
            return item
        if self._discarding:
            return None
        if self._closed:
            self._done = True
            return None
        waiter: asyncio.Future[T | None] = asyncio.get_running_loop().create_future()
        self._waiting.append(waiter)
        try:
            item = await waiter
        except asyncio.CancelledError:
            # Handed over and then cancelled before it was taken: it goes
            # back to the front, untaken, so nothing is lost or owed.
            if waiter.done() and not waiter.cancelled():
                handed = waiter.result()
                if handed is not None:
                    self._items.appendleft(handed)
            raise
        if item is None:
            self._done = True
        else:
            self._taken(item)
        return item

    def try_recv(self) -> T | None:
        """The next item if one is waiting; `None` otherwise."""
        if self._items:
            item = self._items.popleft()
            self._taken(item)
            return item
        return None

    def __aiter__(self) -> AsyncIterator[T]:
        return self._iterate()

    async def _iterate(self) -> AsyncIterator[T]:
        """Rule 4."""
        try:
            while True:
                item = await self.recv()
                if item is None:
                    return
                yield item
        finally:
            self.close()


def finishes(frame: bytes) -> bool:
    """Whether a whole frame is a finish: type `3` or `6`, the only two
    that end a stream, in either direction."""
    return len(frame) > 0 and frame[0] in (RESPONSE_FINISH, CHANNEL_RESPONSE_FINISH)


Filer: TypeAlias = Receiver[bytes]
"""The router's end of a reader's queue: in one event loop, the reader
itself, which `file` pushes into."""


def receiver(outbox: Outbox, scope: int, channel: int, requests: bool) -> Receiver[bytes]:
    """A reader of the stream `(scope, channel)` (its channel requests if
    `requests`), with its credits posted to `outbox` as rule 4 says.
    Armed with no cancel."""
    kind = Kind.REQUESTS if requests else Kind.RESPONSES

    def took(frame: bytes) -> None:
        if not finishes(frame):
            outbox(Credit(scope, channel, kind))

    return Receiver(took, finishes)


class Overrun(Exception):
    """A frame arrived with no room for it (rule 7)."""

    def __init__(self) -> None:
        super().__init__("a frame arrived on a stream with no room for it")


def file(filer: Filer | None, frame: bytes) -> Overrun | None:
    """File a frame into a reader's queue (rule 7): an `Overrun` if the
    queue was full, which ends the connection; a reader that is gone
    takes nothing, which is fine, and so does no reader at all."""
    if filer is None or filer.closed:
        return None
    if filer.depth >= DEPTH:
        return Overrun()
    filer.push(frame)
    return None
