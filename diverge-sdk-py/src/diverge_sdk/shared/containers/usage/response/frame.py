"""What a server's response frame carries for a container's usage."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from .usage import Usage

__all__ = ["Frame", "FRAME", "UsageVariant", "ErrorVariant", "USAGE", "UNSUPPORTED", "ERROR", "encode", "decode"]

USAGE = 0
"""Tag for `UsageVariant`."""
UNSUPPORTED = 1
"""Tag for `"unsupported"`."""
ERROR = 2
"""Tag for `ErrorVariant`."""


class UsageVariant(Strict):
    """The count, as the provider measured it when it answered. Tag `0`."""

    usage: Usage


class ErrorVariant(Strict):
    """The provider holds the count out and could not take it: why. Tag
    `2`."""

    error: shared_error.Error


Frame = UsageVariant | Literal["unsupported"] | ErrorVariant
"""How much of its memory, or of its own disk, a running container is
using (which of the two is the channel's to say, and the answer is in
one form). A payload leads with one byte saying which (`0` usage, `1`
`"unsupported"`, `2` error) and the first and the last carry JSON after
it. `"unsupported"`: the provider does not hold this count out; nothing
is measured.

The provider sends exactly one of these on the channel and finishes
it. As JSON: `{"usage":{"bytes":...}}`, `"unsupported"`,
`{"error":...}`."""

FRAME: TypeAdapter[UsageVariant | Literal["unsupported"] | ErrorVariant] = TypeAdapter(Frame)


def encode(frame: UsageVariant | Literal["unsupported"] | ErrorVariant) -> bytes:
    """A tag, and, for the count and the error, that variant's own JSON."""
    if isinstance(frame, UsageVariant):
        return tagged(USAGE, json(frame.usage))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(UNSUPPORTED)


def decode(data: bytes) -> UsageVariant | Literal["unsupported"] | ErrorVariant:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if tag == USAGE:
        return UsageVariant(usage=value_of(Usage, rest))
    if tag == UNSUPPORTED:
        return "unsupported"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
