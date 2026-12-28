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

__all__ = ["Frame", "FRAME", "CreatedVariant", "RespondedVariant", "ErrorVariant", "encode", "decode"]


class CreatedVariant(Strict):
    """The request exists. Tag `0`."""

    created: Created


class RespondedVariant(Strict):
    """It was answered. Tag `2`."""

    responded: Responded


class ErrorVariant(Strict):
    """A failure. Tag `5`."""

    error: shared_error.Error


Frame = CreatedVariant | RespondedVariant | Literal["forbidden"] | Literal["no_recipient"] | ErrorVariant
"""What becomes of a request, or the one refusal that ends the create.

A create is a stream with an end: `Created`, first; then `Responded`
and the finish — or, where the caller took the request
back or went, the finish with no `Responded` before it. A create that
is refused is exactly one of `Forbidden`, `NoRecipient` and `Error`,
with nothing before it, then the finish.

A payload leads with one byte saying which, and the rest is that
variant's own JSON; a bare answer carries nothing after its tag.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload, and a bare variant the string alone. The wire
is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CREATED = 0
RESPONDED = 2
FORBIDDEN = 3
NO_RECIPIENT = 4
ERROR = 5


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, CreatedVariant):
        return tagged(CREATED, json(frame.created))
    if isinstance(frame, RespondedVariant):
        return tagged(RESPONDED, json(frame.responded))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "forbidden":
        return tagged(FORBIDDEN)
    return tagged(NO_RECIPIENT)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == CREATED:
        return CreatedVariant(created=parse(Created, rest))
    if tag == RESPONDED:
        return RespondedVariant(responded=parse(Responded, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == NO_RECIPIENT:
        return "no_recipient"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
