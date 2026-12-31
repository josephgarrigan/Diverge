"""What closing a session produced."""

from __future__ import annotations

from typing import Annotated, Literal

from mcp_types import ErrorData
from pydantic import PlainSerializer, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.wire.decode import DecodeError, over, split_tag, value_of
from diverge_sdk.wire.encode import tagged

from ..._json import dump, plain

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """It could not be closed. Tag `1`. MCP's `ErrorData`, for the
    reason the other MCP exchanges give: what is relayed is the MCP
    side's failure, not the provider's."""

    error: Annotated[ErrorData, PlainSerializer(plain)]


Frame = Literal["closed", "too_large"] | ErrorVariant
"""The session is closed, or the reason it could not be. A payload
leads with one byte saying which (`0` for `"closed"`, `1` for the
error) and the rest is that variant's own bytes. The rules:

1. `"closed"` is the tag alone: nothing follows it. The session is
   closed, or was never open.
2. The error is the tag and then the `ErrorData`'s JSON, as every
   other MCP exchange's error is.
3. One frame answers the channel, then the finish.

`"too_large"` (tag `2`, nothing after it): the error there was to answer
with is over `MAX_VALUE_SIZE`, and is not sent. One sent over the limit all
the same is read as this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CLOSED = 0
"""Tag for `"closed"`."""
ERROR = 1
"""Tag for the error."""
TOO_LARGE = 2
"""Tag for `"too_large"`."""


def encode(frame: Frame) -> bytes:
    """The tag, and the error's JSON after it where there is one."""
    if frame == "too_large":
        return tagged(TOO_LARGE)
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, dump(frame.error))
    return tagged(CLOSED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload. Rule 1: whatever follows `"closed"`'s
    tag is ignored, as an empty request ignores its bytes."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == CLOSED:
        return "closed"
    if tag == ERROR:
        return ErrorVariant(error=value_of(ErrorData, rest))
    if tag == TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
