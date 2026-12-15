"""The three places a transfer lands."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.daemon import reference

__all__ = [
    "Destination",
    "DESTINATION",
    "AgentDestination",
    "ToolDestination",
    "VolumeDestination",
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


class VolumeDestination(Strict):
    """A path in a volume. The Rust's `Destination::Volume`."""

    volume: reference.Volume
    """The volume: see `reference.Volume`."""
    path: list[str]
    """The destination, as components from the volume's root; at least
    one, each a name."""


Destination = Annotated[
    AgentDestination | ToolDestination | VolumeDestination,
    Field(union_mode="left_to_right"),
]
"""Where a transfer puts what it copies: at a path in an agent's
container, at a path in a tool's, or at a path in a volume. Untagged
JSON, told apart by its members (`{"agent":...,"path":...}`,
`{"tool":...,"path":...}`, `{"volume":...,"path":...}`), and an object
with members of more than one does not validate.

A file source lands at `path`, replaced whole. A directory source lands
as `path`: each file of it at `path` joined with the file's path within
the source, every parent made, and nothing already at the destination
removed. A volume is written at rest: one a running container has, or
another download, upload or transfer is on, is the transfer's `held`. An
agent or a tool that is not running is started for the transfer, and
held up until it finishes. Another daemon's tool is no destination: its
container is that daemon's, and naming one is the transfer's
`no_destination`."""

DESTINATION: TypeAdapter[AgentDestination | ToolDestination | VolumeDestination] = TypeAdapter(Destination)
