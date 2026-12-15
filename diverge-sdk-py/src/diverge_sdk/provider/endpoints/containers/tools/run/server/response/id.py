"""A tool container's id, and its server's name."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.shared.containers.response.source import Source

__all__ = ["Id"]


class Id(Model):
    """What the provider decided to call this tool container, where its
    image came from, and what the MCP server inside it calls itself.

    The first two members are an agent container's
    `shared.containers.response.Id`, member for member. The third is a
    tool container's alone: an agent container serves no MCP server of
    its own."""

    id: str
    """The id itself: opaque, the provider's to mint, and the one thing
    that names this container anywhere else. See
    `shared.containers.response.Id.id`."""
    source: Source
    """Where the provider took the container's image from. See
    `Source`."""
    name: str
    """The name the container's MCP server gives itself: its
    `serverInfo.name`, as the proxy read it when the container's program
    registered: see the tools begin's `Registered`. The provider carries
    it as the proxy said it, and reads nothing of it. A caller that
    merges this tool's list into an agent's names it under this, folded:
    see `shared.mcp.prefix.fold`."""
