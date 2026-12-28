"""What one entry of a command log holds."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Model
from diverge_sdk.shared.error import JsonValue

__all__ = ["Item", "ITEM", "CommandVariant"]


class CommandVariant(Model):
    """A request put to the civilization: `type` `command`, beside the members
    of `Command`."""

    type: Literal["command"] = "command"
    path: str
    """See `Command.path`."""
    request: JsonValue
    """See `Command.request`."""
    allowed: bool
    """See `Command.allowed`."""


Item = CommandVariant
"""One item of a command log, told apart by `type`: a command, the one
kind there is."""

ITEM: TypeAdapter[CommandVariant] = TypeAdapter(Item)
