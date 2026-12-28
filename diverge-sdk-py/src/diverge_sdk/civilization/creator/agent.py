"""An agent as a creator."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_none

__all__ = ["Agent"]


class Agent(Model):
    """An agent of the client's that made something: named once and for
    all by its template and its index, and by its name as it was
    called."""

    template: str
    """The template the agent was made from, by id."""
    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The agent's number among all agents the civilization ever made from
    that template: the `index` its list item carries. The template and
    the index name the agent once and for all."""
    name: str | None = Field(default=None, exclude_if=is_none)
    """The agent's name, as its create gave it, if it gave one. Absent
    when it had none."""
