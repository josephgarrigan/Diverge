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
    "UnauthorizedWithError",
    "UnauthorizedWithMessage",
    "ErrorVariant",
    "USAGE",
    "NOT_DEPLOYED",
    "UNSUPPORTED",
    "NOT_FOUND",
    "UNAUTHORIZED",
    "ERROR",
    "UNAUTHORIZED_WITH_ERROR",
    "UNAUTHORIZED_WITH_MESSAGE",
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
UNAUTHORIZED = 4
"""Tag for `"unauthorized"`."""
ERROR = 5
"""Tag for `ErrorVariant`."""
UNAUTHORIZED_WITH_ERROR = 6
"""Tag for `UnauthorizedWithError`."""

UNAUTHORIZED_WITH_MESSAGE = 7
"""Tag for `UnauthorizedWithMessage`."""


class UsageVariant(Strict):
    """The count, in bytes, as the provider measured it when it
    answered. Tag `0`."""

    usage: Usage


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let through.
    The error says why. Tag `6`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `7`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure: the provider's, where it could not take the count, or
    the civilization's, where it could not ask. Tag `5`."""

    error: shared_error.Error


Frame = UsageVariant | Literal["not_deployed", "unsupported", "not_found", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A usage's answer: the count, or why there is none. One per scope,
before the finish. A payload leads with one byte saying which (`0`
usage, `1` `not_deployed`: no container running, nothing started; `2`
`unsupported`: the provider does not hold this count out; `3`
`not_found`: nothing of the caller's is the one named; `4` `unauthorized`:
the authorizer refused; `6` unauthorized with error: it gave no answer;
`7` unauthorized with message: it refused, and said more; `5` error) and
the first and the last three carry JSON after it. As JSON:
`{"usage":{"bytes":...}}`, `{"error":...}`, or the bare string."""

FRAME: TypeAdapter[UsageVariant | Literal["not_deployed", "unsupported", "not_found", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant] = TypeAdapter(Frame)

_BARE = {"not_deployed": NOT_DEPLOYED, "unsupported": UNSUPPORTED, "not_found": NOT_FOUND, "unauthorized": UNAUTHORIZED}


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, UsageVariant):
        return tagged(USAGE, json(frame.usage))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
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
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
