"""One client frame of the civilization connection, as it crosses a wire."""

from __future__ import annotations

from diverge_sdk.wire.decode import DecodeError
from diverge_sdk.wire.frame import client as wire
from diverge_sdk.wire.frame.client import Request, ChannelRequest, ChannelResponse, ChannelResponseFinish, Credit
from diverge_sdk.wire.frame.error import FrameError

__all__ = ["Frame", "Auth", "Request", "ChannelRequest", "ChannelResponse", "ChannelResponseFinish", "Credit", "encode", "decode"]

Frame = Request | ChannelRequest | ChannelResponse | ChannelResponseFinish | Credit
"""One client frame of the civilization protocol, as the program sent it on
the proxy's `/civilization`: a request opening a scope, a channel request on
one, a channel response or its finish answering a channel the civilization
opened on one. One channel response of the caller's half per frame, in
the order the program sent them.

Every variant is the wire's own `ClientFrame` variant of the same
name, with the same members: the very classes of
`wire.frame.client`. The one the wire has and this does not is
`Auth`, which never passes: see `containers.civilization`.

On the wire: the client frame's own bytes (its type byte, the scope,
the channel, the payload) exactly as the wire lays them out, with no
tag in front, so that a bridge forwards bytes. An `Auth` frame, type
`0`, does not decode."""


class Auth(DecodeError):
    """An `Auth` frame where a civilization connection's frame was expected:
    the one frame that does not pass. A `DecodeError` of kind
    `unexpected_tag`, the tag the frame type `0`."""

    def __init__(self) -> None:
        super().__init__("unexpected_tag", 0)
        self.args = ("an auth frame does not pass on a civilization connection",)


def encode(frame: Frame) -> bytes:
    """The client frame's own encoding, and nothing in front of it."""
    return wire.encode(frame)


def decode(data: bytes) -> Frame:
    """The frame out of its bytes: one that is not a client frame at all
    (shorter than its header, or of a type the wire does not have) is
    the `body` error with the wire's `FrameError` as its cause; an
    `Auth` frame is `Auth`."""
    try:
        frame = wire.decode(data)
    except FrameError as cause:
        raise DecodeError("body") from cause
    if isinstance(frame, wire.Auth):
        raise Auth()
    return frame
