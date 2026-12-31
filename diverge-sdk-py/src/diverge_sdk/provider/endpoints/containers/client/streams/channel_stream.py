"""One client-opened channel, read as a stream of what it answers."""

from __future__ import annotations

from collections.abc import AsyncIterator
from typing import Generic, Literal, TypeAlias, TypeVar

from diverge_sdk.wire.credit import Receiver
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from ..answered.answered import Answered, Refusal

__all__ = ["ChannelStream", "ChannelStreamError", "ChannelStreamErrorKind"]

T = TypeVar("T")
R = TypeVar("R")

ChannelStreamErrorKind: TypeAlias = Literal["closed", "frame", "misrouted", "response", "refused", "too_large"]
"""Why a channel stopped without ending."""

_SAYS: dict[ChannelStreamErrorKind, str] = {
    "closed": "connection ended in the middle of a channel",
    "frame": "channel frame did not decode",
    "misrouted": "a frame arrived that does not belong on a channel",
    "response": "channel frame did not parse",
    "refused": "the provider refused to go on",
    "too_large": "what there was to send is over the limit",
}


class ChannelStreamError(Exception, Generic[R]):
    """A channel that stopped without ending. None of these is the channel
    finishing, which is the stream's end; every one is the last thing the
    stream yields.

    - `closed`: the connection ended mid-way: the frames stopped without a
      finish, and what was happening is unknown, not over.
    - `frame`: what came back was not a frame.
    - `misrouted`: a frame arrived that is neither a channel response nor
      its finish; reported rather than treated as the end, so a channel
      that BROKE never arrives as one that ENDED.
    - `response`: a frame did not parse; the parser's error is the cause.
    - `refused`: the provider said it will not, or cannot, go on (an
      answer of a kind, but not one of the channel's items) carried as
      `refusal`.
    - `too_large`: the provider said that what there was to send is over
      `MAX_VALUE_SIZE`, and it ends there."""

    kind: ChannelStreamErrorKind
    """Which."""
    refusal: R | None
    """The provider's refusal, on `refused`."""

    def __init__(self, kind: ChannelStreamErrorKind, refusal: R | None = None) -> None:
        super().__init__(_SAYS[kind])
        self.kind = kind
        self.refusal = refusal


class ChannelStream(Generic[T, R]):
    """A channel this end opened, and the answers coming back on it.

    The item is the channel's own: what `answered` makes of each frame
    with the two envelopes taken off. It yields zero or more items, and
    then either ends or raises exactly one `ChannelStreamError` and ends.
    Every error is terminal.

    The end (`recv` answering `None`, an `async for` ending) is the
    provider finishing the channel as it should: the tree no longer
    watched, the file all read, the loop over. `closed` is the connection
    going away mid-way, and the two are worth telling apart: one says the
    exchange is over, the other says nothing at all. A quiet channel is a
    channel still running.

    # Reading it, and letting go of it

    1. The channel is paced by this stream's reader (see `wire.credit`):
       the provider sends the next frame only once this one's was taken,
       so a stream nobody reads stalls its own sender and nothing else.
    2. Let go of before its finish (`close`, or leaving an `async for`
       early) it sends its channel's cancel where the channel has one (a
       file tree, a read, a command, a terminal's output, a frontend or
       API request, a stream of notifications, an image's blob) and the
       provider ends that answer where the cancel arrives (see
       `wire.cancel`). This is the Rust's drop: a stream simply forgotten
       sends nothing.
    3. A channel with no cancel is not stopped apart from its scope:
       letting go of its stream sends nothing, and the provider goes on
       until the exchange ends on its own terms or the scope does."""

    __slots__ = ("_receiver", "_answered")

    def __init__(self, receiver: Receiver[bytes], answered: Answered[T, R]) -> None:
        """Take the responses, from the executor that opened the
        channel."""
        self._receiver: Receiver[bytes] | None = receiver
        self._answered = answered

    @property
    def is_terminated(self) -> bool:
        """Whether the stream has ended, by its finish or an error: the
        Rust's `FusedStream`."""
        return self._receiver is None

    def _end(self, error: ChannelStreamError[R]) -> ChannelStreamError[R]:
        """End the stream here, and raise this last."""
        self.close()
        return error

    async def recv(self) -> T | None:
        """The next answer, or `None` at the finish; the
        `ChannelStreamError` that ends it otherwise."""
        receiver = self._receiver
        if receiver is None:
            return None
        data = await receiver.recv()
        if data is None:
            raise self._end(ChannelStreamError[R]("closed"))
        try:
            frame = server_frame.decode(data)
        except FrameError as cause:
            raise self._end(ChannelStreamError[R]("frame")) from cause
        if isinstance(frame, server_frame.ChannelResponseFinish):
            # The finish: the channel ending as it should.
            self._receiver = None
            return None
        if not isinstance(frame, server_frame.ChannelResponse):
            raise self._end(ChannelStreamError[R]("misrouted"))
        try:
            answer = self._answered(frame.payload)
        except Exception as cause:
            raise self._end(ChannelStreamError[R]("response")) from cause
        if answer == "too_large":
            raise self._end(ChannelStreamError[R]("too_large"))
        if isinstance(answer, Refusal):
            raise self._end(ChannelStreamError("refused", answer.refusal))
        return answer.item

    def close(self) -> None:
        """Read nothing more: the channel is let go of, and its cancel sent
        where it has one and has not finished. Twice is nothing."""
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
