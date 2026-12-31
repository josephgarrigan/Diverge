"""The request that opens a frontend request."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization import reference
from diverge_sdk.shared.containers.frontend.request import Head
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """One HTTP request to a tool's frontend. One JSON object: the
    tool, then the head's own members (`method`, `path`, `headers`)
    as `shared.containers.frontend.request.Head` states them, flattened
    in."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    tool: reference.Tool
    """Whose frontend: see `reference.Tool`."""
    method: str
    """The method, as HTTP writes it: `GET`, `POST`, ...."""
    path: str
    """The path and the query, as the request line carries them: see
    `shared.containers.frontend.request.reachable`."""
    headers: list[tuple[str, str]] = Field(default_factory=list[tuple[str, str]])
    """The headers, each a name and a value, in their order; a name may
    repeat. Always written; absent reads as none."""

    @property
    def head(self) -> Head:
        """The request's head: `method`, `path` and `headers`, as the
        `shared.containers.frontend.request.Head` they are flattened
        from."""
        return Head(method=self.method, path=self.path, headers=self.headers)


TAG = 122
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(Frame, rest)
