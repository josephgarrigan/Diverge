"""One ask a proxy opens on a begin scope, owned."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.postgres.request.connect import Connect
from diverge_sdk.shared.mcp.call_tool.request import request as call_tool
from diverge_sdk.shared.mcp.list_resources.request import request as list_resources
from diverge_sdk.shared.mcp.list_tools.request import request as list_tools
from diverge_sdk.shared.mcp.read_resource.request import request as read_resource

from ..endpoints.agents.begin.server.channel_request import frame as agents
from ..endpoints.tools.begin.server.channel_request import frame as tools

__all__ = [
    "Ask",
    "ASK",
    "Postgres",
    "Civilization",
    "McpListTools",
    "McpListResources",
    "McpCallTool",
    "McpReadResource",
    "from_agents",
    "from_tools",
]

U32 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]


class Postgres(Strict):
    """The proxy's half of a database connection, by the id the proxy
    minted and the scope the driver dialled."""

    postgres: Connect


class Civilization(Strict):
    """A civilization connection the program opened, by the id the proxy
    minted."""

    civilization: U32


class McpListTools(Strict):
    """What tools the caller's servers have."""

    mcp_list_tools: list_tools.Request


class McpListResources(Strict):
    """What resources they have."""

    mcp_list_resources: list_resources.Request


class McpCallTool(Strict):
    """Run one of their tools."""

    mcp_call_tool: call_tool.Request


class McpReadResource(Strict):
    """Read one of their resources."""

    mcp_read_resource: read_resource.Request


Ask = Postgres | Civilization | McpListTools | McpListResources | McpCallTool | McpReadResource | Literal["mcp_notifications"]
"""What the proxy asks the server for on a begin scope, in the one form
both families' frames convert into, so the relay of each is written
once: an agent container's are the database connections, the civilization
connection and the five MCP exchanges outward (`"mcp_notifications"`
being everything their servers say on their own account), a tool
container's the database connections and the civilization connection.

Owned: in the Rust the frame it came from borrows the message it
arrived in and an ask outlives that message; here every value owns
itself, and the form is kept so that both families read as one."""

ASK: TypeAdapter[Ask] = TypeAdapter(Ask)


def from_agents(frame: agents.Frame) -> Ask:
    """An agent container's ask, as an `Ask`."""
    if isinstance(frame, agents.Postgres):
        return Postgres(postgres=frame.postgres)
    if isinstance(frame, agents.Civilization):
        return Civilization(civilization=frame.civilization.connection_id)
    if isinstance(frame, agents.McpListTools):
        return McpListTools(mcp_list_tools=frame.mcp_list_tools)
    if isinstance(frame, agents.McpListResources):
        return McpListResources(mcp_list_resources=frame.mcp_list_resources)
    if isinstance(frame, agents.McpCallTool):
        return McpCallTool(mcp_call_tool=frame.mcp_call_tool)
    if isinstance(frame, agents.McpReadResource):
        return McpReadResource(mcp_read_resource=frame.mcp_read_resource)
    return "mcp_notifications"


def from_tools(frame: tools.Frame) -> Ask:
    """A tool container's ask, as an `Ask`."""
    if isinstance(frame, tools.Postgres):
        return Postgres(postgres=frame.postgres)
    return Civilization(civilization=frame.civilization.connection_id)
