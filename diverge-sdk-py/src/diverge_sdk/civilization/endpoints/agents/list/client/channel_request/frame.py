"""What a client's channel request frame carries on a list scope."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.wire import cancel
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "CANCEL", "CANCELS", "encode", "decode"]

Frame = Literal["cancel"]
"""What a client asks the civilization for while a list is open: one thing,
`cancel`, tag `0`, carrying nothing (the civilization knows which list, since
the channel is on its scope). It is the scope's cancel, as `wire.cancel`
states one: it needs no room, the civilization acts on it where it arrives,
and this channel is answered with a bare finish. What follows is the
scope's finish: the civilization stops listing and finishes the scope, and
frames it had already sent precede the finish, since a cancel is a
request and not a recall. This is how a list, which never ends on its
own, is ended. A cancel of a list that has finished, or a second
cancel, changes nothing."""

CANCEL = 0
"""Tag for `cancel`."""

CANCELS = cancel.scope(CANCEL)
"""What the request says of cancels: `cancel` ends its scope, and none
of its channels is cancelled apart from it."""


def encode(frame: Frame) -> bytes:
    """One byte, laid out by hand: one tag is not a shape a format would
    help with."""
    del frame
    return tagged(CANCEL)


def decode(data: bytes) -> Frame:
    """The tag, which must be the cancel's; anything after it is
    ignored."""
    tag, _ = split_tag(data)
    if tag != CANCEL:
        raise DecodeError("unexpected_tag", tag)
    return "cancel"
