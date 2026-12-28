"""What a server's response frame carries for a tools get."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.tools.list.server.response.listed import Listed
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Found",
    "ErrorVariant",
    "FOUND",
    "NOT_FOUND",
    "FORBIDDEN",
    "ERROR",
    "encode",
    "decode",
]

FOUND = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3


class Found(Strict):
    """The tool, as the list reports it. Tag `0`."""

    found: Listed


class ErrorVariant(Strict):
    """A failure. See `shared.error.Error` for why it says so little. Tag
    `3`."""

    error: shared_error.Error


Frame = Found | Literal["not_found", "forbidden"] | ErrorVariant
"""A get's answer: the tool, no tool is the one named, forbidden, or a
failure.

One question and one reply, so there is exactly one of these per
scope, before the finish that ends it. A payload leads with one byte
saying which (`0` found, `1` not_found, `2` forbidden, `3` error)
and the rest is that variant's own JSON: one `Listed`, as a list
reports it; nothing for the bare answers; the error for the last.

`not_found` is an ANSWER: the civilization looked, and no tool of the
caller's is the one named (no template has the id, or the template
has no tool under the owner), and nothing is retried. An `error` is
the absence of an answer: the civilization could not look.

A request that says `"arguments": true` asks one thing more: the
`arguments` action over the tool, beside the `get`. A caller without
it is answered `forbidden`, and no part of the tool is sent; the same
request saying `false` is judged by the `get` alone.

`forbidden` is an answer every endpoint has: the account the request is
served for, or the tool the request came from, holds no grant allowing
what the request asks over what it names, and nothing changed (see
`civilization.grant`). As JSON, for a client that prints what the civilization
answered: the variant, snake case, over its payload, and a bare variant
the string alone; the wire is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Found):
        return tagged(FOUND, json(frame.found))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"not_found": NOT_FOUND, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == FOUND:
        return Found(found=parse(Listed, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
