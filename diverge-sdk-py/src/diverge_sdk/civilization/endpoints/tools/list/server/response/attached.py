"""One agent that has a tool."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization import key as civilization_key
from diverge_sdk.civilization._time import UtcDateTime

__all__ = ["Attached"]


class Attached(Model):
    """One agent that has the tool, and how: its last registration
    declared the tool's template, its record lists it, or both. A tool an
    agent owns has at most one, its owner; a tool that is nobody's in
    particular every agent that has it."""

    agent: civilization_key.Agent
    """The agent, by its `civilization.key`: its template and its index, with
    its name beside when it has one."""
    declared: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """When the agent's registration last declared the template. On the
    wire an RFC 3339 timestamp in UTC. Every registration that declares it
    moves this forward; one that leaves it out takes it away. Absent
    where the agent's program does not declare the tool."""
    listed: bool
    """Whether the agent's record lists the template, in its `tools`. An
    agent here has the tool one way at least: declared, listed, or
    both."""
