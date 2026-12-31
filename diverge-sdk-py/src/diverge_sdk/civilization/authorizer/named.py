"""Who names a tool their authorizer."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.shared.identity import Identity

__all__ = ["Named"]


class Named(Model):
    """Everything that names a tool its `Authorizer`, as a delete refused
    because of it answers: each in the order it came to name it, each list
    absent when empty.

    The tool is let go when each account is deleted or edited to name
    another, and each template is deleted."""

    accounts: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """The accounts."""
    agent_templates: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The agent templates, by id."""
    tool_templates: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The tool templates, by id."""
