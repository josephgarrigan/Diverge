"""What a manifest ask names."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "encode", "decode"]


class Request(Model):
    """The digest, and deliberately nothing else: a manifest under one name is the same manifest under another, and the media type is the answer's to say."""

    digest: str
    """The manifest's digest, `<algorithm>:<hex>`."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it: the tag that says which ask
    belongs to whichever frame carries it."""
    return json(request)


def decode(data: bytes) -> Request:
    """The ask out of its JSON, with nothing in front of it: what a side
    answering the ask reads."""
    return value_of(Request, data)
