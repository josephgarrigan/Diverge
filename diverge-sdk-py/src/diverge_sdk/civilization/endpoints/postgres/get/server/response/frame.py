"""What a server's response frame carries for a get."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.postgres.mode import Mode
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "ModeVariant", "ErrorVariant", "encode", "decode"]


class ModeVariant(Strict):
    """Which database the civilization serves: local, or remote with the URL, its
    password taken out. Tag `0`."""

    mode: Mode


class ErrorVariant(Strict):
    """A failure. Tag `2`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = ModeVariant | Literal["forbidden"] | ErrorVariant
"""A get's answer: the mode, forbidden, or a failure.

A get is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one
byte saying which — `0` for `Mode`, `1` for `Forbidden`, `2` for
`Error` — and the rest is that variant's own JSON: the mode for the
first, nothing for the bare answers, the error for the last.

# Answers, and one failure

`Mode` is the ANSWER, and there is always one: the civilization serves
exactly one database, so a get never finds nothing. A remote mode's
URL comes back with its password taken out; the rest of it is as the
configuration gave it. An `Error` is the absence of an answer: the
civilization could not say, for whatever reason it knows.

# Forbidden

`Forbidden` is an answer every endpoint has: the account the request
is served for — the connection's — or the tool the request came from
holds no grant allowing what the request asks over what it names, and
nothing changed. Where the answer is a stream it comes as an error
does: exactly one, with nothing before it, then the finish. Nothing is
retried. See `grant`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload — `{"found":…}`, `{"error":…}` — and a bare
variant the string alone — `"not_found"`. The wire is the tag byte and
the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_MODE: TypeAdapter[Mode] = TypeAdapter(Mode)

MODE = 0
FORBIDDEN = 1
ERROR = 2


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ModeVariant):
        return tagged(MODE, json(frame.mode, _MODE))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == MODE:
        return ModeVariant(mode=parse(_MODE, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
