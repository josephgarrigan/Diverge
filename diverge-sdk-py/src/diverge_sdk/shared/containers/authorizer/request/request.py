"""The question."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.shared.error import JsonValue
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "encode", "decode"]


class Request(Model):
    """May this request be served? JSON on every hop, the program's
    included: `{"caller":...,"path":...,"request":...}`."""

    caller: Creator
    """Who put it: an account, an agent or a tool, in the form a `Creator`
    has."""
    path: str
    """The request's path, as the civilization names it: `agents/message`,
    `agents/templates/create`, `logs/list`."""
    request: JsonValue
    """The request's body, whole, `relay` and every credential in it
    included."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it. The tag that says which
    request this is belongs to whichever frame carries it."""
    return json(request)


def decode(data: bytes) -> Request:
    """The request out of its JSON."""
    return value_of(Request, data)
