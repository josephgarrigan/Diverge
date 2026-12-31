"""A request the agent's container put to the civilization, as the log keeps
it."""

from __future__ import annotations

from typing import Literal

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization.authorizer.authorizer import Authorizer
from diverge_sdk.shared.error import Error, JsonValue

__all__ = ["Command", "CommandType"]

CommandType = Literal["command"]
"""`Command`'s discriminator: always `command`."""


class Command(Model):
    """One request the agent's own container put to the civilization, over
    its civilization connection. `type` is the string `command`, and the
    command's members - its path, its body, its authorizer and whether it
    authorized the request - lie beside it: see `command_log.Command`,
    and `command_log` for the rules it
    is kept by. It moves nothing in the run's life: a command makes the
    agent neither active nor inactive."""

    type: CommandType = "command"
    """Always `command`."""
    path: str
    """See `command_log.Command.path`."""
    request: JsonValue
    """See `command_log.Command.request`."""
    authorizer: Authorizer
    """See `command_log.Command.authorizer`."""
    authorized: bool
    """See `command_log.Command.authorized`."""
    authorizer_error: Error | None = Field(default=None, exclude_if=is_none)
    """See `command_log.Command.authorizer_error`."""
    authorizer_message: str | None = Field(default=None, exclude_if=is_none)
    """See `command_log.Command.authorizer_message`."""
