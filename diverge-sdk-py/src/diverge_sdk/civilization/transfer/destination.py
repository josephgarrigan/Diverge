"""The two places a transfer lands."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization import reference

__all__ = [
    "Destination",
    "DESTINATION",
    "AgentDestination",
    "ToolDestination",
]


class AgentDestination(Strict):
    """A path in an agent's container. The Rust's
    `Destination::Agent`."""

    agent: reference.Agent
    """The agent: see `reference.Agent`."""
    path: list[str]
    """The destination, as components from the container's root; at
    least one, each a name."""


class ToolDestination(Strict):
    """A path in a tool's container. The Rust's `Destination::Tool`."""

    tool: reference.Tool
    """The tool: see `reference.Tool`."""
    path: list[str]
    """The destination, as components from the container's root; at
    least one, each a name."""


Destination = Annotated[
    AgentDestination | ToolDestination,
    Field(union_mode="left_to_right"),
]
"""Where a transfer puts what it copies: at a path in an agent's
container, or at a path in a tool's. Untagged JSON, told apart by its
members (`{"agent":...,"path":...}`, `{"tool":...,"path":...}`), and an
object with members of both does not validate.

A file source lands at `path`, replaced whole. A directory source lands
as `path`: each file of it at `path` joined with the file's path within
the source, every parent made, and nothing already at the destination
removed. An agent or a tool that is not running is started for the transfer, and
held up until it finishes."""

DESTINATION: TypeAdapter[AgentDestination | ToolDestination] = TypeAdapter(Destination)
