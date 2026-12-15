"""One agent, as the daemon holds it."""

from __future__ import annotations

from typing import Annotated

from pydantic import AfterValidator, Field

from diverge_sdk.daemon._time import UtcDateTime
from diverge_sdk._model import Model, by_key, is_empty, is_none
from diverge_sdk.daemon.agent_log import Provider
from diverge_sdk.daemon.creator import Creator
from diverge_sdk.daemon.endpoints.agents.edit.client.request.listing import Listing
from diverge_sdk.shared.permission.grant import Grant

__all__ = ["Agent", "key"]


class Agent(Model):
    """One agent of the caller's: what the daemon knows of it without
    reading its log.

    Everything here the daemon holds for the agent's life, so a list
    costs no more than the agents it names. What an agent has SAID is
    its `logs`, read separately; what it was made from is its
    template's, named by id, and the mounts it added are its create's
    and its edits', and neither is repeated here."""

    name: str | None = Field(default=None, exclude_if=is_none)
    """The name, as its create gave it, if it gave one; absent for an
    agent made with none, which is reached by its template and its index
    alone."""
    template: str
    """The template it was made from, by id: the hash a
    `templates.create` answered, and what a `templates.list` names it
    by."""
    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """Its number among all agents the daemon ever made from that
    template, deleted ones included: the first made is `1`, each after is
    one more, and no number is given twice. The template and the index
    together name the agent once and for all, where a name is free again
    once the agent is deleted."""
    creator: Creator
    """Who made it: the client, over an endpoint, or the agent or the
    tool of the client's that did so through the daemon. One `Creator`,
    the direct maker; the maker's own maker is on the maker's list
    item."""
    created: UtcDateTime
    """When the create made it."""
    active: bool
    """Whether the agent is active now: working, a loop running in it.
    Whether its container is up is `deployed`."""
    last_active: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """When that last changed: the time its loop began, if one runs; the
    time its last loop ended, if not; absent for an agent that has never
    run a loop."""
    deployed: bool
    """Whether its container is up now."""
    last_deployed: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """When that last changed: the time its container came up, if it is
    up; the time it last went down, if not; absent for one never
    deployed."""
    provider: Provider | None = Field(default=None, exclude_if=is_none)
    """The provider it is deployed on, or was last; absent for an agent
    never deployed. See `Provider`."""
    logs_index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The `logs_index` of its latest log item: how long its log is, and
    where a read that wants only what comes next starts. `0` for an
    empty log."""
    tools: Annotated[dict[str, Listing], AfterValidator(by_key)] = Field(default_factory=dict[str, Listing], exclude_if=is_empty)
    """The tools its record lists, each keyed by the id of its tool
    template, its value where it runs (`{}` for a tool of this daemon, or
    another daemon): what an `edit` gave it, as it stands. See `Listing`.
    Absent when empty. The `tools` list reports the same from the other
    side."""
    dependencies: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The tool templates its LAST registration declared, by id, in the
    order it first declared them, each once: the tools it has as
    dependencies now, as `tools` lists them from the other side. A
    registration replaces them whole. A template here may be among
    `tools` as well: the agent has that tool once. Absent when empty: an
    agent that never registered, or declared nothing."""
    permissions: list[Grant] = Field(default_factory=list[Grant], exclude_if=is_empty)
    """What its container declared it may ask of the daemon, at its
    registration when it last started: see `Grant`. Declared anew at
    every start, so it changes as the image does. Absent when empty."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Its tags, sorted bytewise: what `tag` put on it and `untag` has
    not taken off. Absent when empty."""


def key(agent: Agent) -> tuple[str, int]:
    """Keyed by the template and the index, which together name the
    agent once and for all; the name is not in it."""
    return (agent.template, agent.index)
