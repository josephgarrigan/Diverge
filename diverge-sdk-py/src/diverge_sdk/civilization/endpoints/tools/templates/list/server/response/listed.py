"""One template, as the civilization holds it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator import Creator
from diverge_sdk.civilization.endpoints.tools.templates.shown import Shown

__all__ = ["Listed", "key"]


class Listed(Model):
    """One template of the caller's: its id, when it was made, who made it,
    its tags and the template, with its arguments where
    the request asked for them. The tags are the caller's and not
    the template's: not in it, and not in its hash."""

    id: str
    """The id: the template's hash, as `templates` states it."""
    created: UtcDateTime
    """When it was first made: by a create, or by the registration of the
    agent's program that first declared it. On the wire an RFC 3339
    timestamp in UTC. A template made again (answered `exists`, declared
    again, or made anew after a delete) keeps it, as it keeps its
    creator."""
    creator: Creator
    """Who made it: the client, over an endpoint; the agent or the tool
    of the client's that did so through the civilization; or the agent whose
    program first declared it at its registration. One `Creator`, the
    direct maker. A template made again (answered `exists`, declared
    again, or made anew after a delete) is the first maker's still."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Its tags, sorted bytewise: what `tag` put on it and `untag` has not
    taken off. Absent when empty."""
    template: Shown
    """The template: every member of it, as it was handed in, and its
    `arguments` only where the request said `"arguments": true`. See
    `Shown`. With the arguments it is the bytes the id is
    the hash of; without them it is not."""


def key(listed: Listed) -> str:
    """Keyed by the id."""
    return listed.id
