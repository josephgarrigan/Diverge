"""A request the agent's container put to the civilization, as the log keeps
it."""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Model
from diverge_sdk.shared.error import JsonValue

__all__ = ["Command", "CommandType"]

CommandType = Literal["command"]
"""`Command`'s discriminator: always `command`."""


class Command(Model):
    """One request the agent's own container put to the civilization, over its
    civilization connection, under the permissions its program declared.
    `type` is the string `command`, and the command's members (its path,
    its body, whether it was let through) lie beside it: see
    `command_log.Command`. It moves nothing in the run's life."""

    type: CommandType = "command"
    """Always `command`."""
    path: str
    """See `command_log.Command.path`."""
    request: JsonValue
    """See `command_log.Command.request`."""
    allowed: bool
    """See `command_log.Command.allowed`."""
