"""The channels a client opens on a connection.

The rules:

1. `close` ends the session: it is the scope's cancel (see
   `wire.cancel`), which the civilization answers with the channel's bare
   finish, and then the scope's.
2. `Bytes` is answered by the channel's finish, and nothing before it,
   once the civilization has taken the bytes toward the database. A client
   sends its next `Bytes` once the last is finished, which is what
   keeps them in order; where the bytes are cut is the client's to
   choose, and means nothing.
3. A channel opened after the session ended is answered by its finish
   and does nothing."""

from __future__ import annotations

import builtins
from dataclasses import dataclass
from typing import Literal

from diverge_sdk.wire import cancel
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "Bytes", "CANCELS", "encode", "decode"]


@dataclass(frozen=True, slots=True)
class Bytes:
    """Tag `1`: these bytes of the frontend protocol, for the database."""

    bytes: builtins.bytes
    """The bytes, as they are."""


Frame = Literal["close"] | Bytes
"""One channel on a connection: one byte of tag, then nothing for
`close` (tag `0`, end the session), and the bytes as they are for
`Bytes`. No JSON form: the wire is the tag and the bytes."""

CLOSE = 0
"""Tag for `close`."""
BYTES = 1
"""Tag for `Bytes`."""

CANCELS = cancel.scope(CLOSE)
"""What the request says of cancels: `close` ends its scope, and none of
its channels is cancelled apart from it."""


def encode(frame: Frame) -> builtins.bytes:
    """The tag, then the bytes for `Bytes`. Nothing here can fail."""
    if isinstance(frame, Bytes):
        return tagged(BYTES, frame.bytes)
    return tagged(CLOSE)


def decode(data: builtins.bytes) -> Frame:
    """A channel request out of its payload: the tag, then the bytes as
    they are; a tag no variant is, the `unexpected_tag` error."""
    tag, rest = split_tag(data)
    if tag == CLOSE:
        return "close"
    if tag == BYTES:
        return Bytes(rest)
    raise DecodeError("unexpected_tag", tag)
