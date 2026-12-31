"""The channels a client opens on a frontend request.

The rules:

1. `body` carries a piece of the request's body (after a `101`, a piece
   of what the page sends) and is answered by the channel's finish, and
   nothing before it, once the civilization has taken it. A client sends its
   next `body` once the last is finished, which is what keeps them in
   order.
2. `end` ends the body, and is answered by the channel's finish.
3. `cancel` drops the request: it is the scope's cancel (see
   `wire.cancel`), which the civilization answers with the channel's bare
   finish, and then the scope's.
"""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Strict
from diverge_sdk.wire import cancel
from diverge_sdk.wire.decode import DecodeError, content, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "Body", "BODY", "END", "CANCEL", "CANCELS", "encode", "decode"]


class Body(Strict):
    """Tag `0`: a piece of the body."""

    body: bytes


Frame = Body | Literal["end", "cancel"]
"""One channel on a frontend request: one byte of tag, then the bytes as they are
for `body`, nothing for `end` (tag `1`: the body is done) and `cancel`
(tag `2`: drop the request)."""

BODY = 0
END = 1
CANCEL = 2

CANCELS = cancel.scope(CANCEL)
"""What the request says of cancels: `cancel` ends its scope, and none
of its channels is cancelled apart from it."""


def encode(frame: Frame) -> bytes:
    """The tag, then the bytes or nothing: nothing can go wrong."""
    if isinstance(frame, Body):
        return tagged(BODY, frame.body)
    return tagged(END if frame == "end" else CANCEL)


def decode(data: bytes) -> Frame:
    """A channel request out of its payload: the tag, then what it
    promised; anything after a bare tag is ignored."""
    tag, rest = split_tag(data)
    if tag == BODY:
        return Body(body=content(rest))
    if tag == END:
        return "end"
    if tag == CANCEL:
        return "cancel"
    raise DecodeError("unexpected_tag", tag)
