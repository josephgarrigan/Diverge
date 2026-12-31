"""What resources a server offers."""

from __future__ import annotations

from typing import Annotated, Literal

from mcp_types import ErrorData, ListResourcesResult
from pydantic import PlainSerializer, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.wire.decode import DecodeError, over, split_tag, value_of
from diverge_sdk.wire.encode import tagged

from ..._json import dump, plain

__all__ = ["Frame", "FRAME", "ResultVariant", "ErrorVariant", "encode", "decode"]


class ResultVariant(Strict):
    """    The resources, and the cursor for the rest if there are more. Tag `0`."""

    result: Annotated[ListResourcesResult, PlainSerializer(plain)]


class ErrorVariant(Strict):
    """The server refused or could not answer. Tag `1`. MCP's
    `ErrorData` rather than `shared.error.Error`: see `Frame`."""

    error: Annotated[ErrorData, PlainSerializer(plain)]


Frame = ResultVariant | ErrorVariant | Literal["too_large"]
"""The resources, or the reason there are none to give.

A payload leads with one byte saying which (`0` for the result, `1`
for the error) and the rest is that variant's own JSON. One frame,
then the finish. The error is MCP's `ErrorData`, relayed whole, for
the reason `call_tool` gives.

As JSON, `{"result":...}` or `{"error":...}`.

`"too_large"` (tag `2`, nothing after it): what there was to answer with, a
result or an error, is over `MAX_VALUE_SIZE`, and is not sent. Whoever reads
it answers an MCP error for it: see `shared.mcp.too_large`. One sent over
the limit all the same is read as this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

RESULT = 0
"""Tag for the result."""
ERROR = 1
"""Tag for the error."""
TOO_LARGE = 2
"""Tag for `"too_large"`."""


def encode(frame: Frame) -> bytes:
    """The tag, then the variant's own JSON, as rmcp writes it."""
    if frame == "too_large":
        return tagged(TOO_LARGE)
    if isinstance(frame, ResultVariant):
        return tagged(RESULT, dump(frame.result))
    return tagged(ERROR, dump(frame.error))


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as MCP's type. A tag that names no variant is the
    `unexpected_tag` `DecodeError`."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == RESULT:
        return ResultVariant(result=value_of(ListResourcesResult, rest))
    if tag == ERROR:
        return ErrorVariant(error=value_of(ErrorData, rest))
    if tag == TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
