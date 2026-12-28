"""What a client's channel request frame carries on a requests create."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.wire import cancel
from diverge_sdk.wire.decode import DecodeError, split_tag

__all__ = ["Frame", "CANCELS", "encode", "decode"]

Frame = Literal["cancel"]
"""What a client asks the civilization for while its request is pending.

A payload leads with one byte saying which, and the rest is that
variant's own bytes.

| tag | asks for |
|-----|----------|
| `0` | `Cancel` |

One, and it answers nothing: what it does is said by the scope itself,
which finishes.

`cancel`, tag `0`: Take the request back. Tag `0`.

Carries nothing, and it is the scope's cancel, as `cancel` states one:
it needs no room, the civilization acts on it where it arrives, and this
channel is answered with a bare finish. What follows is the scope's
finish: the request is removed from every list it was in, and the
scope finishes with no answer. A cancel that arrives after an
answer was taken changes nothing: the answer precedes the finish. A
second cancel changes nothing either."""

CANCEL = 0
"""Tag for `cancel`."""

CANCELS = cancel.scope(CANCEL)
"""What the request says of cancels: `cancel` ends its scope, and none
of its channels is cancelled apart from it."""


def encode(frame: Frame) -> bytes:
    """One byte, laid out by hand: one tag is not a shape a format would
    help with."""
    del frame
    return bytes((CANCEL,))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag alone, anything after it
    ignored rather than refused."""
    tag, _ = split_tag(data)
    if tag != CANCEL:
        raise DecodeError("unexpected_tag", tag)
    return "cancel"
