"""What a server's response frame carries for a usage."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.usage.response.usage import Usage
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "UsageVariant",
    "ErrorVariant",
    "USAGE",
    "NOT_DEPLOYED",
    "UNSUPPORTED",
    "NOT_FOUND",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

USAGE = 0
"""Tag for `UsageVariant`."""
NOT_DEPLOYED = 1
"""Tag for `"not_deployed"`."""
UNSUPPORTED = 2
"""Tag for `"unsupported"`."""
NOT_FOUND = 3
"""Tag for `"not_found"`."""
FORBIDDEN = 4
"""Tag for `"forbidden"`."""
ERROR = 5
"""Tag for `ErrorVariant`."""


class UsageVariant(Strict):
    """The count, in bytes, as the provider measured it when it
    answered. Tag `0`."""

    usage: Usage


class ErrorVariant(Strict):
    """A failure: the provider's, where it could not take the count, or
    the civilization's, where it could not ask. Tag `5`."""

    error: shared_error.Error


Frame = UsageVariant | Literal["not_deployed", "unsupported", "not_found", "forbidden"] | ErrorVariant
"""A usage's answer: the count, or why there is none. One per scope,
before the finish. A payload leads with one byte saying which (`0`
usage, `1` `not_deployed`: no container running, nothing started; `2`
`unsupported`: the provider does not hold this count out; `3`
`not_found`: nothing of the caller's is the one named; `4` `forbidden`;
`5` error) and the first and the last carry JSON after it. As JSON:
`{"usage":{"bytes":...}}`, `{"error":...}`, or the bare string."""

FRAME: TypeAdapter[UsageVariant | Literal["not_deployed", "unsupported", "not_found", "forbidden"] | ErrorVariant] = TypeAdapter(Frame)

_BARE = {"not_deployed": NOT_DEPLOYED, "unsupported": UNSUPPORTED, "not_found": NOT_FOUND, "forbidden": FORBIDDEN}


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, UsageVariant):
        return tagged(USAGE, json(frame.usage))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if tag == USAGE:
        return UsageVariant(usage=parse(Usage, rest))
    if tag == NOT_DEPLOYED:
        return "not_deployed"
    if tag == UNSUPPORTED:
        return "unsupported"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
