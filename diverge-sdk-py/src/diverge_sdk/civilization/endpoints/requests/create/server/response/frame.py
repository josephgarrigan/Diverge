"""What a server's response frame carries for a requests create."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .created import Created
from .responded import Responded

__all__ = ["Frame", "FRAME", "CreatedVariant", "RespondedVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class CreatedVariant(Strict):
    """The request exists. Tag `0`."""

    created: Created


class RespondedVariant(Strict):
    """It was answered. Tag `2`."""

    responded: Responded


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `1`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `6`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `5`."""

    error: shared_error.Error


Frame = CreatedVariant | RespondedVariant | Literal["unauthorized"] | Literal["no_recipient"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""What becomes of a request, or the one refusal that ends the create.

A create is a stream with an end: `Created`,
first; then `Responded` and the finish - or,
where the
caller took the request back or went, the finish with no
`Responded` before it. A create that is refused is exactly one of
`Unauthorized`, `NoRecipient` and
`Error`, with nothing before it, then the finish.

A payload leads with one byte saying which, and the rest is that
variant's own JSON; a bare answer carries nothing after its tag.

# Unauthorized

`Unauthorized`, tag `3`,
`UnauthorizedWithMessage`, tag `6`
and then the message, and
`UnauthorizedWithError`, tag `1`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload, and a bare variant the string alone.
The wire is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CREATED = 0
RESPONDED = 2
UNAUTHORIZED = 3
UNAUTHORIZED_WITH_ERROR = 1
UNAUTHORIZED_WITH_MESSAGE = 6
NO_RECIPIENT = 4
ERROR = 5


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, CreatedVariant):
        return tagged(CREATED, json(frame.created))
    if isinstance(frame, RespondedVariant):
        return tagged(RESPONDED, json(frame.responded))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "unauthorized":
        return tagged(UNAUTHORIZED)
    return tagged(NO_RECIPIENT)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == CREATED:
        return CreatedVariant(created=parse(Created, rest))
    if tag == RESPONDED:
        return RespondedVariant(responded=parse(Responded, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == NO_RECIPIENT:
        return "no_recipient"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
