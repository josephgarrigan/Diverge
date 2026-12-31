"""Reading a client-opened channel that answers once."""

from __future__ import annotations

import asyncio
from typing import Generic, Literal, TypeAlias, TypeVar

from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .answered.answered import Answered, Refusal

__all__ = ["unary", "UnaryError", "UnaryErrorKind"]

T = TypeVar("T")
R = TypeVar("R")

UnaryErrorKind: TypeAlias = Literal["request", "send", "closed", "frame", "unanswered", "misrouted", "response", "refused", "too_large"]
"""Why a unary exchange did not produce its answer."""

_SAYS: dict[UnaryErrorKind, str] = {
    "request": "channel request did not serialize",
    "send": "the channel request never went out",
    "closed": "connection ended before the channel answered",
    "frame": "channel answer did not decode",
    "unanswered": "the channel finished without an answer",
    "misrouted": "a frame arrived that does not belong on a channel",
    "response": "channel answer did not parse",
    "refused": "the provider refused",
    "too_large": "what there was to answer with is over the limit",
}


class UnaryError(Exception, Generic[R]):
    """A unary exchange that did not produce its answer: the channel
    request would not serialize (`request`); it never went out (`send`);
    the connection ended before anything came back (`closed`); what came
    back was not a frame (`frame`); the channel finished without an
    answer in it, the provider could not serve the exchange and said
    nothing else (`unanswered`); a frame arrived that does not belong on
    a channel's stream (`misrouted`); the answer did not parse
    (`response`); the provider refused, in the wire's own words
    (`refused`, carried as `refusal`); or it said that what there was to
    answer with is over `MAX_VALUE_SIZE` (`too_large`). The parser's or the sender's own
    error is the cause."""

    kind: UnaryErrorKind
    """Which."""
    refusal: R | None
    """The provider's refusal, on `refused`."""

    def __init__(self, kind: UnaryErrorKind, refusal: R | None = None) -> None:
        super().__init__(_SAYS[kind])
        self.kind = kind
        self.refusal = refusal


async def unary(handle: Handle, scope: int, payload: bytes, answered: Answered[T, R]) -> T:
    """Open a channel on `scope` with `payload` and take its one answer,
    read by `answered`.

    One frame, then the finish, is the shape of every unary exchange: a
    write's confirmation, the image's info, a message's fate, a tool's
    result. This reads the frame and leaves; the finish that follows is
    taken and let go of, which is what tells the router nobody is
    listening for it. A finish arriving FIRST is a provider that could
    not serve the exchange at all (`unanswered`, the wire's standing
    meaning for it). There is no timeout: a provider that never answers
    is waited on until the connection dies. The task awaiting this
    cancelled before the answer lets go of the channel, which sends its
    cancel where it has one."""
    try:
        channel = await handle.send_channel_request(scope, payload)
    except Exception as cause:
        raise UnaryError[R]("send") from cause
    receiver = channel.response_receiver
    try:
        data = await receiver.recv()
    except asyncio.CancelledError:
        receiver.close()
        raise
    # One frame is the answer; the finish behind it is taken and let go of.
    receiver.disarm()
    if data is None:
        raise UnaryError[R]("closed")
    try:
        frame = server_frame.decode(data)
    except FrameError as cause:
        raise UnaryError[R]("frame") from cause
    if isinstance(frame, server_frame.ChannelResponseFinish):
        raise UnaryError[R]("unanswered")
    if not isinstance(frame, server_frame.ChannelResponse):
        raise UnaryError[R]("misrouted")
    try:
        answer = answered(frame.payload)
    except Exception as cause:
        raise UnaryError[R]("response") from cause
    if answer == "too_large":
        raise UnaryError[R]("too_large")
    if isinstance(answer, Refusal):
        raise UnaryError("refused", answer.refusal)
    return answer.item
