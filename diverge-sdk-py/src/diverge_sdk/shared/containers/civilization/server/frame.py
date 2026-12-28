"""One server frame of the civilization connection, as it crosses a wire."""

from __future__ import annotations

from diverge_sdk.wire.decode import DecodeError
from diverge_sdk.wire.frame import server as wire
from diverge_sdk.wire.frame.server import Response, ResponseFinish, ChannelRequest, ChannelResponse, ChannelResponseFinish, Credit
from diverge_sdk.wire.frame.error import FrameError

__all__ = ["Frame", "Auth", "Response", "ResponseFinish", "ChannelRequest", "ChannelResponse", "ChannelResponseFinish", "Credit", "encode", "decode"]

Frame = Response | ResponseFinish | ChannelRequest | ChannelResponse | ChannelResponseFinish | Credit
"""One server frame of the civilization protocol, as the civilization sends it to
the program: a response on a scope, the scope's finish, a channel
request the civilization opens on a scope, a channel response or its finish
answering a channel the program opened. One channel response of the
provider's half per frame, in the order the civilization sent them, and the
proxy writes each to the program's socket as it is.

Every variant is the wire's own `ServerFrame` variant of the same
name, with the same members: the very classes of
`wire.frame.server`; `Auth` is left out, as it is of the client's.

On the wire: the server frame's own bytes, with no tag in front, so
that a bridge forwards bytes. An `Auth` frame, type `0`, does not
decode."""


class Auth(DecodeError):
    """An `Auth` frame where a civilization connection's frame was expected:
    the one frame that does not pass. A `DecodeError` of kind
    `unexpected_tag`, the tag the frame type `0`."""

    def __init__(self) -> None:
        super().__init__("unexpected_tag", 0)
        self.args = ("an auth frame does not pass on a civilization connection",)


def encode(frame: Frame) -> bytes:
    """The server frame's own encoding, and nothing in front of it."""
    return wire.encode(frame)


def decode(data: bytes) -> Frame:
    """The frame out of its bytes: one that is not a server frame at all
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
