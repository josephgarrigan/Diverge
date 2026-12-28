"""What a server's response frame carries for a rename."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = [
    "Frame",
    "FRAME",
    "ErrorVariant",
    "RENAMED",
    "NOT_FOUND",
    "IN_USE",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

RENAMED = 0
NOT_FOUND = 1
IN_USE = 2
FORBIDDEN = 3
ERROR = 4


class ErrorVariant(Strict):
    """A failure. The agent is named as it was. See
    `shared.error.Error` for why it says so little. Tag `4`."""

    error: shared_error.Error


Frame = Literal["renamed", "not_found", "in_use", "forbidden"] | ErrorVariant
"""A rename's answer: the agent is named as asked, no agent is the one named,
the name is another's, forbidden, or a failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which (`0` renamed, `1` not_found, `2` in_use, `3` forbidden, `4` error)
and only the error carries anything after it.

- `renamed`: The agent has the name asked for, or none where none was.
- `not_found`: No agent is the one named; nothing changed.
- `in_use`: The name is another agent's; nothing changed.

`forbidden` is an answer every endpoint has: see `civilization.grant`. An
`error` is the absence of an answer: the civilization could not make the
change, for whatever reason it knows."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"renamed": RENAMED, "not_found": NOT_FOUND, "in_use": IN_USE, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == RENAMED:
        return "renamed"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == IN_USE:
        return "in_use"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
