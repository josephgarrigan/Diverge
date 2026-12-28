"""One request a requester put to the civilization, as its log keeps it."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.shared.error import JsonValue

__all__ = ["Command"]


class Command(Model):
    """One request: where it went, what it said, and whether the civilization
    let it through. See the rules in `command_log`."""

    path: str
    """The request's path, as the civilization names it: `agents/message`,
    `agents/templates/create`, `logs`."""
    request: JsonValue
    """The request's body, a template's arguments replaced (rule 2)."""
    allowed: bool
    """Whether the civilization let it through (rule 3)."""
