"""What a server's response frame carries for an info request."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

from .capabilities import Capabilities

__all__ = ["Frame", "encode", "decode"]


class Frame(Model):
    """What the provider says it is: the revision of this specification
    it implements, and the capabilities it holds out.

    One of these on channel `0`, then the scope finishes. The payload is
    this struct as JSON, with no tag, because there is nothing to
    discriminate; it runs to the end, so it needs no length either.

    The version is fixed, and the specification defines it: the crate's
    own, `MAJOR.MINOR.PATCH`. The capabilities are the provider's, and
    it states them. There is no failure, as with `capacity` and no other
    response: a provider that could not say what it is could not have
    received the question."""

    version: str
    """The revision: `MAJOR.MINOR.PATCH`."""
    capabilities: Capabilities = Field(default_factory=Capabilities)
    """What the provider does. Absent, nothing: a provider that holds out
    no capability is one that serves only what every provider serves."""


def encode(frame: Frame) -> bytes:
    """The struct as JSON, and nothing in front of it."""
    return json(frame)


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the JSON. What the version says is
    the caller's to judge against the revision it expects."""
    return value_of(Frame, data)
