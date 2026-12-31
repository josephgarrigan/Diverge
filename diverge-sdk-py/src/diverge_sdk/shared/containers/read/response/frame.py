"""What a response frame carries on a read channel."""

from __future__ import annotations

from diverge_sdk.wire.decode import content

from typing import TypeAlias

__all__ = ["Frame", "encode", "decode"]

Frame: TypeAlias = bytes
"""A piece of the file: bytes and nothing else, no tag, because there is
nothing to discriminate. Sent as they are read: a sender holds no more
than one buffer's worth, so a file larger than memory crosses without
either end ever holding it whole.

It ends with a finish, and only with a finish: there is no `Complete`
and no failure in the payload. A file being read can be written
underneath the reader, and the bytes already sent are then a mix; a
provider can detect that and cannot prevent it, and there is no frame
here to say so. No length anywhere: any length stated up front is a
promise about a number that has already moved.

Straight through, and identical to `write_bytes.response.Frame`, which
is what makes piping a read into a write cost nothing."""


def encode(frame: bytes) -> bytes:
    """The bytes, as they are."""
    return frame


def decode(data: bytes) -> bytes:
    """The bytes, as they are."""
    return content(data)
