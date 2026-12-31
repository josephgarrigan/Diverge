"""A running container scope, as every `ExecuteHandle` holds it."""

from __future__ import annotations

import asyncio
from collections.abc import AsyncIterator, Callable
from dataclasses import dataclass
from typing import Generic, Literal, TypeAlias, TypeVar

from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.credit import Receiver
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .answered.answered import Answered
from .open_error import OpenError
from .streams.channel_stream import ChannelStream
from .unary import UnaryError, unary
from .writes import Content, Writes

__all__ = [
    "Scoped",
    "Ending",
    "EndingKind",
    "Decoded",
    "DecodedItem",
    "DecodedError",
    "WaitError",
    "WaitErrorKind",
]

T = TypeVar("T")
R = TypeVar("R")

EndingKind: TypeAlias = Literal["finished", "closed", "frame", "misrouted", "undecodable", "provider", "let_go"]
"""How a main stream ended."""


@dataclass(frozen=True, slots=True)
class Ending:
    """How a main stream ended, kept so that every later reader is told
    the same thing.

    - `finished`: the finish came: the run is over, or the connection.
    - `closed`: the connection ended before the finish.
    - `frame`: what came back was not a frame; `cause` is why.
    - `misrouted`: a frame arrived that does not belong on the main
      stream.
    - `undecodable`: a main-stream frame did not parse, and `message` is
      what the parser said.
    - `provider`: the provider ended the scope with its own `error`.
    - `let_go`: the main stream's reader was let go of before the finish,
      and the scope's cancel sent."""

    kind: EndingKind
    """Which."""
    cause: BaseException | None = None
    """The frame's decode error, on `frame`."""
    message: str | None = None
    """The parser's words, on `undecodable`."""
    error: shared_error.Error = None
    """The provider's error, on `provider`."""


@dataclass(frozen=True, slots=True)
class DecodedItem(Generic[T]):
    """Something to hand back."""

    item: T


@dataclass(frozen=True, slots=True)
class DecodedError:
    """The provider's error: the scope is over."""

    error: shared_error.Error


Decoded: TypeAlias = "DecodedItem[T] | DecodedError | Literal['skip']"
"""What one main-stream frame decodes to, for `Scoped.read`."""

WaitErrorKind: TypeAlias = Literal["closed", "frame", "misrouted", "response", "undecodable", "provider", "let_go"]
"""Why a scope stopped without ending as it should."""

_SAYS: dict[WaitErrorKind, str] = {
    "closed": "connection ended before the scope finished",
    "frame": "main stream frame did not decode",
    "misrouted": "a frame arrived that does not belong on the main stream",
    "response": "main stream frame did not parse",
    "undecodable": "main stream frame did not parse",
    "provider": "the provider ended the scope with an error",
    "let_go": "the scope's stream was let go of before its finish",
}


class WaitError(Exception):
    """A scope that stopped without ending as it should.

    - `closed`: the connection ended before the scope's finish.
    - `frame`: what came back was not a frame.
    - `misrouted`: a frame arrived that does not belong on the main
      stream.
    - `response`: the main-stream frame did not parse; the parser's error
      is the cause.
    - `undecodable`: the main-stream frame did not parse, and an earlier
      reader was told so: this is what the parser said, replayed, as
      `message`.
    - `provider`: the provider ended the scope with its own error, carried
      as `error`: the container never came up, or is gone; the connection
      never was, or its runner said no.
    - `let_go`: the main stream's reader was let go of before the scope's
      finish, which sent the scope's cancel."""

    kind: WaitErrorKind
    """Which."""
    message: str | None
    """The parser's words, on `undecodable`."""
    error: shared_error.Error
    """The provider's error, on `provider`."""

    def __init__(self, kind: WaitErrorKind, message: str | None = None, error: shared_error.Error = None) -> None:
        super().__init__(_SAYS[kind] if message is None else f"{_SAYS[kind]}: {message}")
        self.kind = kind
        self.message = message
        self.error = error


def _replay(ending: Ending) -> None:
    """An ending, as a reader's answer: `None` for the finish, a raise for
    the rest."""
    if ending.kind == "finished":
        return None
    if ending.kind == "frame":
        raise WaitError("frame") from ending.cause
    if ending.kind == "undecodable":
        raise WaitError("undecodable", message=ending.message)
    if ending.kind == "provider":
        raise WaitError("provider", error=ending.error)
    raise WaitError(ending.kind)


class _LetGo(Exception):
    """A write's content cut short: the write that supplied it was let go
    of."""

    def __init__(self) -> None:
        super().__init__("the write was let go")


async def _held(content: Content, let_go: asyncio.Event) -> AsyncIterator[bytes]:
    """`content` for as long as the write that supplied it is held: each
    piece as it comes, and, once the write has ended (`let_go` set), one
    error in place of the next piece, `content` let go of, and the end. A
    write answered has had its content read to the end already, so this
    ends nothing that was wanted."""
    if isinstance(content, bytes):
        if let_go.is_set():
            raise _LetGo()
        yield content
        return
    pieces = aiter(content)
    loop = asyncio.get_running_loop()
    try:
        while True:
            if let_go.is_set():
                raise _LetGo()
            piece = loop.create_task(_next(pieces))
            gone = loop.create_task(let_go.wait())
            try:
                await asyncio.wait((piece, gone), return_when=asyncio.FIRST_COMPLETED)
            finally:
                gone.cancel()
            if not piece.done():
                piece.cancel()
                raise _LetGo()
            got = piece.result()
            if got is None:
                return
            yield got[0]
    finally:
        closing = getattr(pieces, "aclose", None)
        if closing is not None:
            await closing()


async def _next(pieces: AsyncIterator[bytes]) -> tuple[bytes] | None:
    """The next piece, boxed, or `None` at the end."""
    try:
        return (await anext(pieces),)
    except StopAsyncIteration:
        return None


class Scoped:
    """The scope a run or a connection opened, held for its life: the
    handle and number every channel is opened on, the writes started and
    not yet asked for, and the main stream, read by exactly one reader,
    its ending kept for everyone.

    Shared by every holder of a family's `ExecuteHandle`, so every one
    sees the same end.

    # The main stream has one reader

    `read` takes frames off it under a lock, one at a time, decoding each
    with the family's own reading of its response frame: an item to hand
    back, a frame that says nothing, or the provider's error. Whatever
    ends the stream (the finish, the connection, the provider's error, a
    frame that cannot be there) is kept as an `Ending` and answered
    again, the same way, to every later reader and to every `ended`.
    Nothing a provider sends on the main stream is read and thrown away:
    each family hands its items out as a stream, and `ended` waits for
    that stream's reader to reach the end."""

    __slots__ = ("_handle", "_scope", "_writes", "_main", "_ending", "_lock", "_ended")

    def __init__(self, handle: Handle, scope: int, writes: Writes, main: Receiver[bytes]) -> None:
        self._handle = handle
        self._scope = scope
        self._writes = writes
        self._main: Receiver[bytes] | None = main
        self._ending: Ending | None = None
        self._lock = asyncio.Lock()
        self._ended = asyncio.Event()

    @property
    def scope(self) -> int:
        """The scope's number, as this end minted it."""
        return self._scope

    @property
    def handle(self) -> Handle:
        """The handle every channel is opened on."""
        return self._handle

    @property
    def writes(self) -> Writes:
        """The writes started and not yet asked for."""
        return self._writes

    async def open(self, payload: bytes, answered: Answered[T, R]) -> ChannelStream[T, R]:
        """Open a channel that streams, with `payload` as its request. A
        send that fails is the `send` `OpenError`."""
        try:
            channel = await self._handle.send_channel_request(self._scope, payload)
        except Exception as cause:
            raise OpenError("send") from cause
        return ChannelStream(channel.response_receiver, answered)

    async def unary(self, payload: bytes, answered: Answered[T, R]) -> T:
        """Open a channel that answers once, and take the answer."""
        return await unary(self._handle, self._scope, payload, answered)

    async def bare(self, payload: bytes) -> None:
        """Open a channel nothing answers on (a cancel, a disconnect) and
        let it go. A send that fails is the `send` `OpenError`."""
        try:
            channel = await self._handle.send_channel_request(self._scope, payload)
        except Exception as cause:
            raise OpenError("send") from cause
        channel.response_receiver.disarm()

    async def open_writing(
        self, encode: Callable[[int], bytes], content: Content, answered: Answered[T, R]
    ) -> tuple[ChannelStream[T, R], int]:
        """Open a channel that streams and whose body the provider asks
        for: keep `content` under a fresh write id, open the channel
        `encode` builds for that id, and hand back its stream and the id.
        A body the provider never asks for stays kept until `forget` takes
        it back, or the scope ends; one whose channel never opened is
        taken back at once."""
        write_id = self._writes.register(content)
        try:
            try:
                payload = encode(write_id)
            except Exception as cause:
                raise OpenError("request") from cause
            stream = await self.open(payload, answered)
        except BaseException:
            self._writes.take(write_id)
            raise
        # The body is the caller's to forget from here on.
        return stream, write_id

    def forget(self, write_id: int) -> None:
        """Take a kept body back, asked for or not: nothing is kept for an
        ask that will not arrive."""
        self._writes.take(write_id)

    async def write(self, encode: Callable[[int], bytes], content: Content, answered: Answered[None, R]) -> None:
        """Write a file: keep `content` under a fresh write id, open the
        `write_path` channel `encode` builds for that id, and take its
        answer. The provider asks for the content on a channel of its own,
        which the serving loop answers from the pending writes. However
        the write ends (answered, failed, or the awaiting task cancelled)
        the content is taken back out of the pending set, so nothing is
        kept for an ask that will not arrive.

        Let go of before its answer, the rules:

        1. The write's channel sends its cancel as it goes (see
           `wire.cancel`), and the provider stops the write: the file is
           as it was.
        2. Content the provider had asked for already ends there, with an
           error in place of its next piece, and `content` is let go of:
           its source is read no further.
        3. Content not yet asked for is taken back, as above."""
        let_go = asyncio.Event()
        write_id = self._writes.register(_held(content, let_go))
        try:
            try:
                payload = encode(write_id)
            except Exception as cause:
                raise UnaryError[R]("request") from cause
            await self.unary(payload, answered)
        finally:
            let_go.set()
            self._writes.take(write_id)

    async def read(self, decode: Callable[[bytes], Decoded[T]]) -> T | None:
        """One frame off the main stream, decoded.

        `decode` reads one main-stream payload as the family's response
        frame. A `DecodedItem` is handed back; `"skip"` is read past; a
        `DecodedError` is the provider ending the scope, kept and raised
        as the `provider` `WaitError`. `None` is the finish (the run over,
        or the connection, as it should) and a `WaitError` everything
        else that ends a stream. A stream that has ended answers every
        later call the way it answered the first. Reads take turns, under
        the lock."""
        async with self._lock:
            while True:
                main = self._main
                if main is None or self._ending is not None:
                    return _replay(self._ending or Ending("let_go"))
                data = await main.recv()
                # Let go of while waiting: the ending is already kept.
                if self._ending is not None:
                    return _replay(self._ending)
                if data is None:
                    return self._end(Ending("closed"))
                try:
                    envelope = server_frame.decode(data)
                except FrameError as cause:
                    return self._end(Ending("frame", cause=cause))
                if isinstance(envelope, server_frame.ResponseFinish):
                    return self._end(Ending("finished"))
                if not isinstance(envelope, server_frame.Response):
                    return self._end(Ending("misrouted"))
                try:
                    decoded = decode(envelope.payload)
                except Exception as cause:
                    # The first reader gets the parser's own error; every
                    # later one gets its message.
                    self._keep(Ending("undecodable", message=str(cause)))
                    raise WaitError("response") from cause
                if isinstance(decoded, DecodedItem):
                    return decoded.item
                if isinstance(decoded, DecodedError):
                    return self._end(Ending("provider", error=decoded.error))

    async def ended(self) -> None:
        """The scope's end, without reading the main stream: both
        families' main streams carry items, which somebody else is
        reading.

        Returns when whoever reads the stream reads its end, and answers
        the same way to every call after. It reads nothing itself, so that
        no item is lost to a caller who only wanted the end: a caller that
        wants the end and not the items drains the stream."""
        await self._ended.wait()
        if self._ending is not None:
            _replay(self._ending)

    def let_go(self) -> None:
        """The main stream's reader is being let go of.

        1. A main stream that has ended is left as it ended.
        2. One still open is let go of: its receiver is closed, which
           sends the scope's cancel where its request has one (see
           `wire.cancel`), a run's cancel, which stops the container, and
           the ending kept is `let_go`, for every `ended`.
        3. It does not wait: a `read` waiting on the stream is woken, and
           answers the `let_go` it finds kept."""
        if self._ending is not None:
            return
        main = self._main
        self._keep(Ending("let_go"))
        if main is not None:
            main.close()

    def _keep(self, ending: Ending) -> None:
        """Keep the ending, let go of the receiver's slot, and wake every
        `ended`."""
        self._ending = ending
        self._main = None
        self._ended.set()

    def _end(self, ending: Ending) -> None:
        """Keep the ending, wake every `ended`, and answer this reader
        with it."""
        self._keep(ending)
        return _replay(ending)

    def __repr__(self) -> str:
        return f"Scoped(scope={self._scope}, writes={self._writes!r})"

