"""What a server's response frame carries for an expose url."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Url", "UrlVariant", "Frame", "FRAME", "encode", "decode"]


class Url(Model):
    """The base URL of one identity, as the provider answers it."""

    url: str
    """The base URL: an absolute `http` or `https` URL that does not end
    with `/` and has no query and no fragment."""


class UrlVariant(Strict):
    """The base URL of the identity the connection is authorized under.
    Tag `0`."""

    url: Url


Frame = UrlVariant | Literal["unsupported"]
"""An expose url's answer: the base URL, or the refusal.

A payload leads with one byte saying which (`0` for `url`, `1` for
`unsupported`) and the rest is the `Url` as JSON, or nothing for
`unsupported`, which the provider sends when it does not state the
`expose` capability: first and alone, and the finish follows it.

| the scope | means |
|-----------|-------|
| a URL, then a finish | the base URL of the caller's identity |
| unsupported, then a finish | the provider does not expose |"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

URL = 0
UNSUPPORTED = 1


def encode(frame: Frame) -> bytes:
    """The tag, then the `Url` as JSON, or the tag alone."""
    if isinstance(frame, UrlVariant):
        return tagged(URL, json(frame.url))
    return tagged(UNSUPPORTED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the `Url`'s JSON."""
    tag, rest = split_tag(data)
    if tag == URL:
        return UrlVariant(url=value_of(Url, rest))
    if tag == UNSUPPORTED:
        return "unsupported"
    raise DecodeError("unexpected_tag", tag)
