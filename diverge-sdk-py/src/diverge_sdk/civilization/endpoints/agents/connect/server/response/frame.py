"""What a server's response frame carries for an agents connect."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `5`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure: the civilization could not connect the agent, a container
    that would not start among the reasons. Tag `3`. See
    `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Literal["connected", "not_found", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""An agents connect's answer: connected, no agent is the one named,
unauthorized, or a failure.

A connect is a scope held open. Exactly one response leads it,
`Connected`, and nothing follows it on the main
stream for as long as the scope lives: the finish is the client's
disconnect, the client's connection ending, or the agent's container
ending. Or the scope is exactly one `NotFound`,
`Unauthorized` or `Error`, then the
finish. A payload leads with one byte saying which - `0` for
`Connected`, `1` for `NotFound`, `2` for `Unauthorized`, `4` for
`UnauthorizedWithError`, `5` for
`UnauthorizedWithMessage`, `3` for `Error` - and the error carries JSON
after it.

# Connected is the agent up, and held

`Connected` says that the agent is the one named, and that its
container is up - started for the connect if it was down, with every
tool the agent is served - and held up by the scope from here until
the scope ends. A container that will not start is the
`Error`, in the place of `Connected`. The scope makes
the agent neither active nor busy.

# A finish with nothing is an answer

The request was not served: a scope that finishes with no response
before it is that, not a failure. `NotFound` is an
ANSWER: the civilization looked, and no agent of the caller's is the one
named, and nothing is retried.

# Unauthorized

`Unauthorized`,
`UnauthorizedWithMessage` and
`UnauthorizedWithError` are answers
every endpoint has: the authorizer of whoever the request is served
for refused it, saying more or not,
or gave no answer, and nothing was done. Each
comes alone, with nothing before it, then the finish. Nothing is
retried. See `authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"error":...}` - and a bare variant
the string alone - `"connected"`, `"not_found"`. The wire is the tag
byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CONNECTED = 0
NOT_FOUND = 1
UNAUTHORIZED = 2
UNAUTHORIZED_WITH_ERROR = 4
UNAUTHORIZED_WITH_MESSAGE = 5
ERROR = 3

_BARE: dict[str, int] = {"connected": CONNECTED, "not_found": NOT_FOUND, "unauthorized": UNAUTHORIZED}


def encode(frame: Frame) -> bytes:
    """A tag, then the error's JSON, if it is one."""
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the error's JSON where
    the tag promised one."""
    tag, rest = split_tag(data)
    if tag == CONNECTED:
        return "connected"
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
