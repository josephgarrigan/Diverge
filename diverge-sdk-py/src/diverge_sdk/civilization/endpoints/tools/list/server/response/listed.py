"""One tool, as the civilization holds it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization import key as civilization_key
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator import Creator
from diverge_sdk.civilization.expose.exposure import Exposure
from diverge_sdk.shared.containers.info.mode import Mode
from diverge_sdk.shared.containers.info.scope import Scope

from diverge_sdk.civilization.endpoints.tools.templates.shown import Shown

from .run import Run

__all__ = ["Listed", "key"]


class Listed(Model):
    """One tool: its template and its owner, which together name it, when
    it was made, who made it, its tags, the template, with its arguments
    where the request asked for them, the agents that have it, and its
    run, if its container is up. The tags are the tool's and not the
    template's: not in it, and not in its hash."""

    id: str
    """The template, by id: the lowercase hexadecimal SHA-256 of its
    canonical bytes, as `tools` states it."""
    owner: civilization_key.Owner
    """Whose the tool is: the one agent, or nobody in particular, as its
    image's scope decides. See `civilization.key.Owner`."""
    mode: Mode
    """How the tool is kept running, as its image's `mode` says: lazy, run
    while anything holds it, or eager, held as well by any agent that has
    it. See `Mode`."""
    scope: Scope
    """How far the tool is shared, as its image's `scope` says: one per
    agent, or one for all. See `Scope`."""
    created: UtcDateTime
    """When the tool was made: by the create of the first agent whose
    template lists it, the first attach of it, or the first naming of it
    as an authorizer. On the wire an RFC 3339 timestamp in UTC."""
    creator: Creator
    """Who made it: whoever's request that was. One `Creator`, the direct maker; the maker's own maker is on the maker's
    list item."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Its tags, sorted bytewise: what `tag` put on it and `untag` has not
    taken off. Absent when empty."""
    template: Shown
    """The template: every member of it, as it was made, and its
    `arguments` only where the request said `"arguments": true`. See
    `Shown`. With the arguments it is the bytes the id is the hash of;
    without them it is not."""
    agents: list[civilization_key.Agent] = Field(default_factory=list[civilization_key.Agent], exclude_if=is_empty)
    """The agents that have it now, by their templates or attached, in the
    order they came to have it. At most one for a tool an agent owns.
    Absent when empty."""
    active: bool
    """Whether it is active now: working, a call or a read the civilization
    routed into it in flight, what its log marks `active`."""
    last_active: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """When that last changed: the time its first call or read in flight
    began, if one is; the time its last ended, if not; absent for a tool
    never asked."""
    deployed: bool
    """Whether its container is up now."""
    last_deployed: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """When that last changed: the time its container came up, if it is
    up; the time it last went down, if not; absent for one never
    deployed."""
    run: Run | None = Field(default=None, exclude_if=is_none)
    """Its run, while it is deployed: see `Run`. Absent while it does not
    run."""
    exposures: list[Exposure] = Field(default_factory=list[Exposure], exclude_if=is_empty)
    """What of it is reached at a public URL, as each of its template's
    exposures came to. See `Exposure`. Absent when empty."""


def key(listed: Listed) -> tuple[str, civilization_key.Owner]:
    """Keyed by the template's id and the owner, which together name the
    tool."""
    return (listed.id, listed.owner)
