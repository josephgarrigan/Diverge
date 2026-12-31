"""What a server's response frame carries for a read."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, content, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "Body", "ErrorVariant", "encode", "decode"]


class Body(Strict):
    """A piece of the file. Tag `0`. Each at most `CHUNK_SIZE`, in order,
    and every one appends to the file: a `shared.containers.read`
    response frame, which means the same thing wherever the exchange
    happens. As JSON, standard base64."""

    body: bytes


class ErrorVariant(Strict):
    """A failure. Tag `1`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = Body | ErrorVariant
"""A piece of the file, or the news that there will not be one. A
payload leads with one byte saying which (`0` `Body`, `1`
`ErrorVariant`) and the rest is that variant's own bytes: the piece as
it is, or the error's JSON.

| the scope ends with | means |
|---------------------|-------|
| bodies, then a finish | the bytes are the file |
| an error, then a finish | the file was not read, or not all of it |

Only a finish ends it. A zero-byte file is one empty body, then the
finish, so that a finish with nothing before it keeps its standing
meaning: could not serve, with nothing to say. The failure is this
scope's; the bytes are not."""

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
