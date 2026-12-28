"""What a server's response frame carries for a get."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.agents.list.server.response.agent import Agent
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Found", "ErrorVariant", "encode", "decode"]


class Found(Strict):
    """The agent, as the list reports it. Tag `0`."""

    found: Agent


class ErrorVariant(Strict):
    """A failure. Tag `3`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = Found | Literal["not_found", "forbidden"] | ErrorVariant
"""A get's answer: the agent, no agent is the one named, forbidden, or
a failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which (`0` found, `1` not_found, `2` forbidden, `3` error) and the rest
is that variant's own JSON: one `Agent`, as a list reports it; nothing
for the bare answers; the error for the last.

`not_found` is an ANSWER: the civilization looked, and no agent of the
caller's is the one named. An `error` is the absence of an answer: the
civilization could not look. `forbidden` is an answer every endpoint has: the
account the request is served for, or the tool the request came from,
holds no grant allowing what the request asks over what it names, and
nothing changed (see `civilization.grant`). As JSON: `{"found":...}`,
`"not_found"`, `"forbidden"`, `{"error":...}`; the wire is the tag byte
and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_AGENT: TypeAdapter[Agent] = TypeAdapter(Agent)

FOUND = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Found):
        return tagged(FOUND, json(frame.found, _AGENT))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(NOT_FOUND if frame == "not_found" else FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == FOUND:
        return Found(found=parse(_AGENT, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
