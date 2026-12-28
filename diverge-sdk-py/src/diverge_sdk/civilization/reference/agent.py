"""One agent of the caller's, named either way."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict

__all__ = ["Agent", "AGENT", "AgentName", "AgentTemplateIndex"]


class AgentName(Strict):
    """By name: `{"name":...}`. The Rust's `Agent::Name`."""

    name: str
    """The agent's name, as its create gave it. An agent given none is
    not reached this way."""


class AgentTemplateIndex(Strict):
    """By template and index: `{"template":...,"index":...}`. The Rust's
    `Agent::TemplateIndex`."""

    template: str
    """The template the agent was made from, by id."""
    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The agent's number among all agents the civilization ever made from
    that template, as its list item carries it."""


Agent = Annotated[AgentName | AgentTemplateIndex, Field(union_mode="left_to_right")]
"""One agent of the caller's: by its name, or by its template and its
index. See `reference` for which names what. Untagged JSON, one object
either way; an object with members of both variants does not
validate."""

AGENT: TypeAdapter[AgentName | AgentTemplateIndex] = TypeAdapter(Agent)
