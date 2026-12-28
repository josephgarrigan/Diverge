"""What the civilization answers a frontend request with."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.shared.containers.frontend import output
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "HeadVariant",
    "Body",
    "ErrorVariant",
    "HEAD",
    "BODY",
    "NOT_FOUND",
    "FORBIDDEN",
    "NO_FRONTEND",
    "ERROR",
    "encode",
    "decode",
    "from_owned",
]


class HeadVariant(Strict):
    """Tag `0`: the response's head. First, and once."""

    head: output.Head


class Body(Strict):
    """Tag `1`: a piece of the response's body. As JSON, standard
    base64."""

    body: Base64


class ErrorVariant(Strict):
    """Tag `5`: no answer, or the civilization failed: the container's words,
    or its own."""

    error: shared_error.Error


Frame = HeadVariant | Body | Literal["not_found", "forbidden", "no_frontend"] | ErrorVariant
"""One answer: a frame of the program's answer, as
`shared.containers.frontend` states it (exactly one `head`, then any number
of `body`) or exactly one `not_found` (tag `2`: nothing is a tool by
that reference), `forbidden` (tag `3`: the requester holds no `frontend`
grant reaching it), `no_frontend` (tag `4`: the tool's image declares no
frontend) or `error`, and the finish; an `error` also ends a body broken
off. As JSON, the bytes of a body are standard base64."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

HEAD = 0
BODY = 1
NOT_FOUND = 2
FORBIDDEN = 3
NO_FRONTEND = 4
ERROR = 5


def from_owned(owned: output.Owned) -> Frame:
    """The container's frame, as the civilization answers it: its `error` the
    civilization's `error`."""
    if isinstance(owned, output.HeadVariant):
        return HeadVariant(head=owned.head)
    if isinstance(owned, output.Body):
        return Body(body=owned.body)
    return ErrorVariant(error=owned.error)


def encode(frame: Frame) -> bytes:
    """A tag, then the head's JSON, the bytes as they are, the error's
    JSON, or nothing."""
    if isinstance(frame, HeadVariant):
        return tagged(HEAD, json(frame.head))
    if isinstance(frame, Body):
        return tagged(BODY, frame.body)
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "forbidden":
        return tagged(FORBIDDEN)
    return tagged(NO_FRONTEND)


def decode(data: bytes) -> Frame:
    """One answer out of its payload: the tag, then the JSON or the bytes
    the tag promised."""
    tag, rest = split_tag(data)
    if tag == HEAD:
        return HeadVariant(head=parse(output.Head, rest))
    if tag == BODY:
        return Body(body=rest)
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == NO_FRONTEND:
        return "no_frontend"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
