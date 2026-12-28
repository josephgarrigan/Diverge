"""What a server's response frame carries for a connect."""

from __future__ import annotations

from typing import Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "BytesVariant", "ErrorVariant", "encode", "decode"]


class BytesVariant(Strict):
    """Bytes of the backend protocol, as the database said them. Tag
    `0`. As JSON, standard base64; on the wire, the bytes as they are."""

    bytes_: Base64 = Field(alias="bytes")


class ErrorVariant(Strict):
    """A failure before anything was dialled. Tag `3`."""

    error: shared_error.Error


Frame = BytesVariant | Literal["not_found"] | Literal["forbidden"] | ErrorVariant
"""One answer on a connection: bytes the database said, or the one
answer that says why there is no connection.

A payload leads with one byte saying which: `0` for `bytes`, `1` for
`not_found`, `2` for `forbidden`, `3` for `error`. The rules:

1. `bytes` comes zero or more times, in the order the database said
   them, and the finish follows the last: the session over, by either
   end. Where they are cut means nothing.
2. `not_found` (what the compartment would be of is not there, and it
   is on no record), `forbidden` (the account the request is served for
   holds no grant allowing it) and `error` each come alone, with
   nothing before them, and the finish follows: no connection was made.
3. What fails once the connection is admitted is in the bytes, as
   Postgres's own `ErrorResponse`: see `connect`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload (the bytes in base64, `{"bytes":"..."}`,
`{"error":...}`) and a bare variant the string alone (`"not_found"`).
The wire is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

BYTES = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the bytes as they are, nothing, or the error's JSON."""
    if isinstance(frame, BytesVariant):
        return tagged(BYTES, frame.bytes_)
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "not_found":
        return tagged(NOT_FOUND)
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """An answer out of its payload: the tag, then the database's bytes
    as they are, nothing for a bare answer, the error's JSON for a
    failure."""
    tag, rest = split_tag(data)
    if tag == BYTES:
        return BytesVariant(bytes=rest)
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
