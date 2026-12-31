"""What a client's channel response frame carries on a content
channel."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, content, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "Body", "ErrorVariant", "encode", "decode"]


class Body(Strict):
    """A piece of the file. Tag `0`: a `shared.containers.write_bytes`
    response frame, which is what a piece of a file is anywhere. As
    JSON, standard base64."""

    body: bytes


class ErrorVariant(Strict):
    """A failure. Tag `1`. The server cannot supply the content it was
    asked for: the caller's source went away, the read it was piping
    stopped, whatever it knows. See `shared.error.Error` for why it says
    so little."""

    error: shared_error.Error


Frame = Body | ErrorVariant
"""A piece of the file being written, or the news that there will not be
one. A payload leads with one byte saying which (`0` `Body`, `1`
`ErrorVariant`) and the rest is that variant's own bytes.

| the channel ends with | means |
|-----------------------|-------|
| bodies, then a finish | that was the whole content |
| an error, then a finish | the full content was not streamed |

Only a finish ends it. A write whose content ended in an error is
abandoned: the proxy discards what it wrote, and answers the scope with
an error of its own. The failure is this scope's; the bytes are not."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_BODY = 0
_ERROR = 1


def encode(frame: Frame) -> bytes:
    """The tag, then the piece or the error's JSON."""
    if isinstance(frame, Body):
        return tagged(_BODY, frame.body)
    return tagged(_ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Frame:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if tag == _BODY:
        return Body(body=content(rest))
    if tag == _ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
