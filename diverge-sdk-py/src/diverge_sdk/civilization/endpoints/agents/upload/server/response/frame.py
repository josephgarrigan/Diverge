"""What a server's response frame carries for an upload."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "UPLOADED", "NOT_FOUND", "FORBIDDEN", "ERROR", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `3`. Nothing changed. See `shared.error.Error` for
    why it says so little."""

    error: shared_error.Error


Frame = Literal["uploaded", "not_found", "forbidden"] | ErrorVariant
"""An upload's answer: every file is in place (`uploaded`),
no agent is the one named and nothing landed (`not_found`), forbidden, or a
failure.

One question and one reply, sent once every content channel has
finished, so there is exactly one of these per scope, before the finish
that ends it. A payload leads with one byte saying which (`0` uploaded,
`1` not_found, `2` forbidden, `3` error) and only the error carries
anything after it.

`not_found` is an ANSWER: the civilization looked, nothing was asked for and
nothing landed. An `error` is the absence of an answer: a content
channel ended in an error, a path was never finished, the container
could not take the file; a file is at its path whole or as it was, never
the half between, and files that landed before the failure stay.

`forbidden` is an answer every endpoint has: the account the request is
served for (the connection's), or the tool the request came from, holds
no grant allowing what the request asks over what it names, and nothing
changed. Where the answer is a stream it comes as an error does: exactly
one, with nothing before it, then the finish. Nothing is retried. See
`civilization.grant`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

UPLOADED = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3

_BARE: dict[str, int] = {"uploaded": UPLOADED, "not_found": NOT_FOUND, "forbidden": FORBIDDEN}


def encode(frame: Frame) -> bytes:
    """A tag, and, for the error alone, that variant's own JSON."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the error's JSON where
    the tag promises one."""
    tag, rest = split_tag(data)
    if tag == UPLOADED:
        return "uploaded"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
