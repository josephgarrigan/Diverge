"""What a server's response frame carries for an info request."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .info import Info

__all__ = ["Frame", "FRAME", "InfoVariant", "ErrorVariant", "encode", "decode"]


class InfoVariant(Strict):
    """What the civilization is: see `Info`. Tag `0`."""

    info: Info


class ErrorVariant(Strict):
    """A failure. Tag `2`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = InfoVariant | Literal["forbidden"] | ErrorVariant
"""An info's answer: what the civilization is, forbidden, or a failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which (`0` info, `1` forbidden, `2` error) and the rest is that
variant's own JSON. Served here, the answer is always `info`;
`forbidden` and `error` are a relay's. As JSON, the form the CLI
prints: `{"info":{"version":"1.0.2"}}`, `"forbidden"`, `{"error":...}`.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

INFO = 0
FORBIDDEN = 1
ERROR = 2


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, InfoVariant):
        return tagged(INFO, json(frame.info))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == INFO:
        return InfoVariant(info=parse(Info, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
