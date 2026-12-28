"""What a server's response frame carries for a detach."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Active",
    "ActiveVariant",
    "ErrorVariant",
    "DETACHED",
    "NOT_FOUND",
    "ACTIVE",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

DETACHED = 0
NOT_FOUND = 1
ACTIVE = 2
FORBIDDEN = 3
ERROR = 4


class Active(Model):
    """What follows the `active` tag, as JSON: `{"templates":[...]}`."""

    templates: list[str]
    """The tools of those asked for that the agent is using, by their
    templates' ids: at least one."""


class ActiveVariant(Strict):
    """The agent has a tool call or a resource read unanswered in the
    tools named here; nothing changed. Tag `2`."""

    active: Active


class ErrorVariant(Strict):
    """A failure. Every tool is as it was. See
    `shared.error.Error` for why it says so little. Tag `4`."""

    error: shared_error.Error


Frame = Literal["detached", "not_found", "forbidden"] | ActiveVariant | ErrorVariant
"""A detach's answer: every tool is detached, no agent is the one named, the
agent is using some of the tools, forbidden, or a failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which (`0` detached, `1` not_found, `2` active, `3` forbidden, `4` error)
and only `active` and the error carry anything after it.

- `detached`: The agent's record lists none of the tools named.
- `not_found`: No agent is the one named; nothing changed.
- `active`: The agent has a tool call or a resource read unanswered in the tools named here; nothing changed.

`forbidden` is an answer every endpoint has: see `civilization.grant`. An
`error` is the absence of an answer: the civilization could not make the
change, for whatever reason it knows."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if isinstance(frame, ActiveVariant):
        return tagged(ACTIVE, json(frame.active))
    return tagged({"detached": DETACHED, "not_found": NOT_FOUND, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DETACHED:
        return "detached"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == ACTIVE:
        return ActiveVariant(active=parse(Active, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
