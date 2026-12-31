"""The request that opens a terminal."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization import reference
from diverge_sdk.shared.containers.terminal.open import Open
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]

_U16 = Annotated[int, Field(ge=0, le=0xFFFF)]


class Frame(Model):
    """Open a terminal in an agent's container. One JSON object: the
    agent, then the size's own members (`cols`, `rows`) as
    `shared.containers.terminal.open.Open` states them, flattened in."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    agent: reference.Agent
    """Whose container: see `reference.Agent`."""
    cols: _U16
    """Characters across a line."""
    rows: _U16
    """Lines down the screen."""

    @property
    def size(self) -> Open:
        """The terminal's size: `cols` and `rows`, as the
        `shared.containers.terminal.open.Open` they are flattened
        from."""
        return Open(cols=self.cols, rows=self.rows)


TAG = 118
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
