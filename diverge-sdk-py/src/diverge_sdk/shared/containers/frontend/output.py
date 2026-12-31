"""What comes back from a frontend request."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.wire.decode import DecodeError, content, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Head",
    "Frame",
    "FRAME",
    "Owned",
    "HeadVariant",
    "Body",
    "ErrorVariant",
    "HEAD",
    "BODY",
    "ERROR",
    "encode",
    "decode",
]

HEAD = 0
"""Tag of `HeadVariant`."""
BODY = 1
"""Tag of `Body`."""
ERROR = 2
"""Tag of `ErrorVariant`."""


class Head(Model):
    """An HTTP response's head, as JSON: its status and its headers in
    their order."""

    status: Annotated[int, Field(ge=0, le=0xFFFF)]
    """The status code."""
    headers: list[tuple[str, str]] = Field(default_factory=list[tuple[str, str]])
    """The headers, each a name and a value, in their order; a name may
    repeat. Always written; absent reads as none."""


class HeadVariant(Strict):
    """Tag `0`: the response's head. First, and once."""

    head: Head


class Body(Strict):
    """Tag `1`: a piece of the response's body, or, after a `101`, of
    what the program sends."""

    body: Base64


class ErrorVariant(Strict):
    """Tag `2`: no response, and why; or, after a head, the body broken
    off. Last."""

    error: shared_error.Error


Frame = HeadVariant | Body | ErrorVariant
"""One frame of a frontend request's output: one byte of tag, then JSON
for `Head` and `Error`, the bytes as they are for `Body` (see
`frontend`)."""

FRAME: TypeAdapter[HeadVariant | Body | ErrorVariant] = TypeAdapter(Frame)

Owned = Frame
"""A `Frame` that owns its bytes: in this package every frame does."""


def encode(frame: HeadVariant | Body | ErrorVariant) -> bytes:
    """The frame's payload: its tag, then the JSON or the bytes."""
    if isinstance(frame, HeadVariant):
        return tagged(HEAD, json(frame.head))
    if isinstance(frame, Body):
        return tagged(BODY, frame.body)
    return tagged(ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> HeadVariant | Body | ErrorVariant:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if tag == HEAD:
        return HeadVariant(head=value_of(Head, rest))
    if tag == BODY:
        return Body(body=content(rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
