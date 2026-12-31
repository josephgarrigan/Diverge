"""What a blob ask names."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "encode", "decode"]


class Request(Model):
    """The digest, and deliberately nothing else: no offset and no length, and no name, because a blob is identified by its digest."""

    digest: str
    """The blob's digest, `<algorithm>:<hex>`."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it: the tag that says which ask
    belongs to whichever frame carries it."""
    return json(request)


def decode(data: bytes) -> Request:
    """The ask out of its JSON, with nothing in front of it: what a side
    answering the ask reads."""
    return value_of(Request, data)
