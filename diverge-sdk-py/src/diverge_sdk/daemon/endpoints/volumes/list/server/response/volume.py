"""One volume, as a provider lists it and the daemon knows it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.daemon._time import UtcDateTime
from diverge_sdk.daemon.agent_log.identity import Identity
from diverge_sdk.daemon.key import agent as key_agent
from diverge_sdk.daemon.key import tool as key_tool
from diverge_sdk.daemon.reference import volume as reference
from diverge_sdk.provider.endpoints.volumes.mode import Mode

__all__ = ["Volume", "key"]


def _not(value: bool) -> bool:
    """`skip_serializing_if = "std::ops::Not::not"`: skipped when
    false."""
    return not value


class Volume(Model):
    """One volume: the provider that holds it, and what that provider's
    listing says of it — its name, how many bytes it reserves, when it
    came into being, its mode — with the agents and the tools of the
    daemon's that name it in their mounts, and its tags, which are the
    daemon's. No creator: a volume is the provider's. How much of it is
    used, and the hash of its content, cost the provider a walk, and are a
    `stat`'s."""

    provider: Identity
    """The provider that holds it: see `Identity`."""
    name: str
    """The name the provider lists it under: the whole of how it is named,
    with the provider."""
    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """How many bytes it reserves, as the provider lists it."""
    mode: Mode
    """The mode it is in: see `Mode`."""
    created: UtcDateTime
    """When it came into being, as the provider says: its listing's seconds
    since the Unix epoch, as an RFC 3339 timestamp in UTC."""
    provided: bool = Field(default=False, exclude_if=_not)
    """Whether the provider provides the volume as it is, as its listing
    says: `true`, and its size and its mode cannot be edited and it cannot
    be deleted — an `edit` or a `delete` of it is answered `provided`. Its
    tags are the daemon's, and are put on and taken off as any volume's.
    Absent when `false`."""
    agents: list[key_agent.Agent] = Field(default_factory=list[key_agent.Agent], exclude_if=is_empty)
    """The agents that name it in their mounts — a volume mount of the
    provider they are pinned to, or a FUSE mount of a file or a directory
    in it — running or not, in no order: see `key.Agent`. Absent when
    empty."""
    tools: list[key_tool.Tool] = Field(default_factory=list[key_tool.Tool], exclude_if=is_empty)
    """The tools that name it in their mounts, the same way (a tool names
    what its template names): see `key.Tool`. A tool another daemon runs
    mounts nothing of this daemon's, and is never among them. Absent when
    empty."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The tags on it, as `tag` put them: the daemon's, not the provider's.
    Absent when empty."""


def key(volume: Volume) -> reference.Volume:
    """Keyed by the provider and the name, as a volume is referred to:
    see `shared.listing.Keyed`."""
    return reference.Volume(provider=volume.provider, name=volume.name)
