"""What narrows a list of agents."""

from __future__ import annotations


from pydantic import Field

from diverge_sdk.daemon._time import UtcDateTime
from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.daemon.creator import Creator
from diverge_sdk.shared.permission.agents.key import Key
from diverge_sdk.shared.permission.within import mixed

from .active import Active

__all__ = ["Filter"]


class Filter(Model):
    """The filter over agents: every member optional, and every one given
    a condition an agent passes or does not. In a list request it is
    flattened into the request and narrows what the daemon sends; in a
    grant's `within` it is read as a test (`agents` and `names` name
    records, `all_tags` and `any_tags` are the tags, every other member
    narrows). A filter with no member given passes every agent.

    A member that lists candidates matches an agent that is any one of
    them, or was made by any one of them; `all_tags` an agent that
    carries every one of them, `any_tags` one that carries any one of
    them. An empty list is absent, and matches every agent."""

    agents: list[Key] = Field(default_factory=list[Key], exclude_if=is_empty)
    """Exactly these agents, each by what names it once and for all: the
    template it was made from and its index. See
    `shared.permission.agents.Key`. Absent when empty, and then any
    agent."""
    names: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these names, as a create gave them."""
    templates: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Made from any one of these templates, by id."""
    creators: list[Creator] = Field(default_factory=list[Creator], exclude_if=is_empty)
    """Made by any one of these, directly: see `daemon.creator.Creator`.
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
    whose LAST registration declared one of them, as its `dependencies`
    say, or whose record lists one, as its `tools` say, another daemon's
    tool among them. Absent when empty, and then whatever tools it has,
    or none."""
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

    def mixed(self) -> str | None:
        """As a grant's `within`: `agents` and `names` name records, and
        `all_tags` and `any_tags` are the tags. Every other member
        narrows. See `shared.permission.Only`."""
        return mixed([bool(self.agents), bool(self.names)], bool(self.all_tags) or bool(self.any_tags))
