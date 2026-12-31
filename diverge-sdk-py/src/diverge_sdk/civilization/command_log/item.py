"""What one entry of a command log holds."""

from __future__ import annotations

from typing import Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization.authorizer.authorizer import Authorizer
from diverge_sdk.shared.error import Error, JsonValue

__all__ = ["Item", "ITEM", "CommandVariant"]


class CommandVariant(Model):
    """A request put to the civilization: `type` `command`, beside the members
    of `Command`."""

    type: Literal["command"] = "command"
    path: str
    """See `Command.path`."""
    request: JsonValue
    """See `Command.request`."""
    authorizer: Authorizer
    """See `Command.authorizer`."""
    authorized: bool
    """See `Command.authorized`."""
    authorizer_error: Error | None = Field(default=None, exclude_if=is_none)
    """See `Command.authorizer_error`."""
    authorizer_message: str | None = Field(default=None, exclude_if=is_none)
    """See `Command.authorizer_message`."""


Item = CommandVariant
"""One item of a command log, told apart by `type`: a command, the one
kind there is."""

ITEM: TypeAdapter[CommandVariant] = TypeAdapter(Item)
