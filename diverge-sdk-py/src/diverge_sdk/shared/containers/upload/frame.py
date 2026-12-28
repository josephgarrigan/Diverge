"""One file's content, as whoever has it sends it."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.write_bytes.response import frame as write_bytes
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "Body", "ErrorVariant", "BODY", "ERROR", "encode", "decode"]


class Body(Strict):
    """A piece of the file: `shared.containers.write_bytes.response.Frame`,
    which is what a piece of a file is anywhere, each at most
    `CHUNK_SIZE`, appended to the pieces before it. Tag `0`."""

    body: bytes


class ErrorVariant(Strict):
    """A failure: the client cannot supply the content it was asked for
    (its source went away, the read it was piping stopped, whatever it
    knows). See `shared.error.Error` for why it says so little. Tag
    `1`."""

    error: shared_error.Error


Frame = Body | ErrorVariant
"""A piece of the file being written, or the news that there will not be
one. A payload leads with one byte saying which (`0` body, `1` error)
and the rest is that variant's own bytes: the piece raw, or the error's
JSON.

| the channel ends with | means |
|-----------------------|-------|
| bodies, then a finish | that was the whole content |
| an error, then a finish | the full content was not streamed |

Only a finish ends it. A write whose content ended in an error is
abandoned: whoever was writing it discards what it wrote, and answers
the scope with an error of its own. The failure is this scope's; the bytes are
not."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

BODY = 0
"""Tag for `Body`."""
ERROR = 1
"""Tag for `ErrorVariant`."""


def encode(frame: Frame) -> bytes:
    """The tag, then the piece as it is, or the error as JSON."""
    if isinstance(frame, Body):
        return tagged(BODY, write_bytes.encode(frame.body))
    return tagged(ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Frame:
    """A frame out of its payload. No bytes at all is the `empty` error,
    which is not a zero-length body: that is a tag followed by nothing,
    ordinary on a stream."""
    tag, rest = split_tag(data)
    if tag == BODY:
        return Body(body=write_bytes.decode(rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
