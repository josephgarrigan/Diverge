"""One request a requester put to the civilization, as its log keeps it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization.authorizer.authorizer import Authorizer
from diverge_sdk.shared.error import Error, JsonValue

__all__ = ["Command"]


class Command(Model):
    """One request: where it went, what it said, what it was put to, and
    whether it was authorized. See the rules in `command_log`."""

    path: str
    """The request's path, as the civilization names it: `agents/message`,
    `agents/templates/create`, `logs/list`."""
    request: JsonValue
    """The request's body, a template's arguments replaced (rule 2)."""
    authorizer: Authorizer
    """What it was put to (rule 3)."""
    authorized: bool
    """Whether it was authorized (rule 4)."""
    authorizer_error: Error | None = Field(default=None, exclude_if=is_none)
    """Why the authorizer gave no answer (rule 4). Absent when it gave
    one."""
    authorizer_message: str | None = Field(default=None, exclude_if=is_none)
    """What the authorizer said with its refusal (rule 4). Absent when it
    said nothing more, or did not refuse."""
