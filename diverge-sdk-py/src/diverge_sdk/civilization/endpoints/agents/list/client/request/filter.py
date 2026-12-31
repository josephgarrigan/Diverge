"""What narrows a list of agents."""

from __future__ import annotations


from pydantic import Field

from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization.creator import Creator
from diverge_sdk.civilization.key.exact.agent import Agent

from .active import Active

__all__ = ["Filter"]


class Filter(Model):
    """The filter over agents: every member optional, and every one given a
    condition a agent passes or does not. In a list
    request it is flattened into the request and narrows
    what the civilization sends. A filter with no member given passes every
    agent.

    # Any one of, every one of

    A member that lists candidates matches a agent that is any one of
    them, or was made by any one of them; `all_tags` a agent that
    carries every one of them, `any_tags` one that carries any one of
    them. An empty list is absent, and matches every agent."""

    agents: list[Agent] = Field(default_factory=list[Agent], exclude_if=is_empty)
    """Exactly these agents, each by what names it once and for all: the
    template it was made from and its index. See
    `key.exact.Agent`. Absent when empty, and then any
    agent."""
    names: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these names, as a create gave them."""
    templates: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Made from any one of these templates, by id."""
    creators: list[Creator] = Field(default_factory=list[Creator], exclude_if=is_empty)
    """Made by any one of these, directly: see `civilization.creator.Creator`.
    Absent when empty, and then made by anybody."""
    active: Active | None = Field(default=None, exclude_if=is_none)
    """Whether active (working, a loop running) now, `True`, or not,
    `False`, or ever: `"ever"`, active at some time, or `"never"`, the
    agents that have never run a loop. See `Active`. Absent, any."""
    deployed: bool | None = Field(default=None, exclude_if=is_none)
    """Whether deployed (its container up), `True`, or not, `False`;
    absent, either."""
    tool_templates: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Having a tool of any one of these tool templates, by id: an agent
    whose template lists one of them, or whose record does, as its
    `tools` say. Absent when empty, and then whatever tools it has, or
    none."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among the agent's tags, as `tag` put them.
    Absent when empty, and then any tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these among the agent's tags; with `all_tags`, both
    hold. Absent when empty, and then any tags."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The earliest `created` to list, inclusive; absent, no earliest."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest `created` to list, inclusive; absent, no latest."""
