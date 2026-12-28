"""What a server's response frame carries for an attach."""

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
    "ATTACHED",
    "NOT_FOUND",
    "TEMPLATE_NOT_FOUND",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

ATTACHED = 0
NOT_FOUND = 1
TEMPLATE_NOT_FOUND = 2
FORBIDDEN = 3
ERROR = 4


class ErrorVariant(Strict):
    """A failure. The agent was not given the tool, and never saw it. See
    `shared.error.Error` for why it says so little. Tag `4`."""

    error: shared_error.Error


Frame = Literal["attached", "not_found", "template_not_found", "forbidden"] | ErrorVariant
"""An attach's answer: the agent has the tool, no agent is the one named, no
template is, forbidden, or a failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which (`0` attached, `1` not_found, `2` template_not_found, `3` forbidden, `4` error)
and only the error carries anything after it.

- `attached`: The agent has the tool, and its record lists it.
- `not_found`: No agent is the one named; nothing changed.
- `template_not_found`: No tool template of the civilization's is the one named; nothing changed.

`forbidden` is an answer every endpoint has: see `civilization.grant`. An
`error` is the absence of an answer: the civilization could not make the
change, for whatever reason it knows."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"attached": ATTACHED, "not_found": NOT_FOUND, "template_not_found": TEMPLATE_NOT_FOUND, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == ATTACHED:
        return "attached"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == TEMPLATE_NOT_FOUND:
        return "template_not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
