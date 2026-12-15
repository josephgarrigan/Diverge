"""What a server's response frame carries for a transfer."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `5`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Literal["transferred"] | Literal["not_found"] | Literal["no_destination"] | Literal["held"] | Literal["forbidden"] | ErrorVariant
"""A transfer's answer: it landed, no volume is the one named, no agent,
tool or volume is the destination's, a volume held,
forbidden, or a failure.

A transfer is one question and one reply, sent once everything has
landed, so there is exactly one of these per scope, before the finish
that ends it. A payload leads with one byte saying which — `0` for
`Transferred`, `1` for `NotFound`, `2` for `NoDestination`, `3` for
`Held`, `4` for `Forbidden`, `5` for `Error` — and the rest is that
variant's own JSON: nothing for the first five; the error for the
last.

# Answers, and one failure

`NotFound`, `NoDestination` and `Held` are ANSWERS: the daemon looked,
and no volume is the one named or nothing is at the path, or the
destination names an agent, a tool or a volume that is none, or a volume at either end is held — a running container has
it, or another download, upload or transfer is on it — and in each
case nothing landed and nothing is retried. An `Error` is the absence
of an answer: the daemon could not copy, or could not finish copying,
for whatever reason it knows; a file is at the destination whole or as
it was, never the half between, and files that landed before the
failure stay.

# Forbidden

`Forbidden` is an answer every endpoint has: the account the request
is served for — the connection's — or the tool the request came from
holds no grant allowing what the request asks over what it names, and
nothing changed. Where the answer is a stream it comes as an error
does: exactly one, with nothing before it, then the finish. Nothing is
retried. See `grant`.

# As JSON

For a client that prints what the daemon answered: the variant, snake
case, over its payload — `{"found":…}`, `{"error":…}` — and a bare
variant the string alone — `"not_found"`. The wire is the tag byte and
the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

TRANSFERRED = 0
NOT_FOUND = 1
NO_DESTINATION = 2
HELD = 3
FORBIDDEN = 4
ERROR = 5


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "transferred":
        return tagged(TRANSFERRED)
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "no_destination":
        return tagged(NO_DESTINATION)
    if frame == "held":
        return tagged(HELD)
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == TRANSFERRED:
        return "transferred"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == NO_DESTINATION:
        return "no_destination"
    if tag == HELD:
        return "held"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
