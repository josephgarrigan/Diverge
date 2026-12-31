"""What a terminal starts at."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Open", "encode", "decode"]

U16 = Annotated[int, Field(ge=0, le=0xFFFF)]


class Open(Model):
    """Start a terminal this many characters wide and this many lines
    tall: what programs lay their output out to, until a `Resize`."""

    cols: U16
    """Characters across a line."""
    rows: U16
    """Lines down the screen."""


def encode(open_: Open) -> bytes:
    """Its JSON, and nothing in front of it."""
    return json(open_)


def decode(data: bytes) -> Open:
    """The size out of its JSON."""
    return value_of(Open, data)
