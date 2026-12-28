"""What a server's response frame carries for a create."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .created import Created

__all__ = ["Frame", "FRAME", "CreatedVariant", "ErrorVariant", "encode", "decode"]


class CreatedVariant(Strict):
    """The agent exists: its template, its index, and its name if the
    request gave one. Tag `0`."""

    created: Created


class ErrorVariant(Strict):
    """A failure. Tag `3`: nothing changed. See `shared.error.Error`
    for why it says so little."""

    error: shared_error.Error


Frame = CreatedVariant | Literal["in_use", "forbidden"] | ErrorVariant
"""A create's answer: the agent exists, and what names it; the name is in
use; forbidden; or a failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which (`0` created: the agent exists, and its template and index reach
it from now on; `1` in_use: the name is an agent's of the caller's
already, nothing was created; `2` forbidden; `3` error). The rest is that
variant's own JSON: the agent's `Created` for the first, the error for
the last, and nothing for the two between.

`in_use` is an ANSWER: nothing was created and nothing is retried; the
caller uses the agent it has or chooses another name. An `error` is the
absence of an answer: the civilization could not create the agent, and nothing
is held. `forbidden` is an answer every endpoint has: no grant allows
what the request asks over what it names, and nothing changed (see
`civilization.grant`). As JSON: `{"created":{...}}`, `"in_use"`,
`"forbidden"`, `{"error":...}`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CREATED = 0
IN_USE = 1
FORBIDDEN = 2
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, and that variant's own JSON: the agent, the error, or
    nothing."""
    if isinstance(frame, CreatedVariant):
        return tagged(CREATED, json(frame.created))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "in_use":
        return tagged(IN_USE)
    if frame == "forbidden":
        return tagged(FORBIDDEN)
    raise ValueError(f"not a frame: {frame!r}")


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then, for the agent and the
    error, its JSON."""
    tag, rest = split_tag(data)
    if tag == CREATED:
        return CreatedVariant(created=parse(Created, rest))
    if tag == IN_USE:
        return "in_use"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
