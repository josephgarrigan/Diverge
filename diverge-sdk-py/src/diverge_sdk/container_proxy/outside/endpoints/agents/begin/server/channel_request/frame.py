"""What a server's channel request frame carries for an agent container
begin."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.civilization.request import civilization as civilization_request
from diverge_sdk.shared.containers.postgres.request import connect as connect_request
from diverge_sdk.shared.mcp.call_tool.request import request as call_tool
from diverge_sdk.shared.mcp.list_resources.request import request as list_resources
from diverge_sdk.shared.mcp.list_tools.request import request as list_tools
from diverge_sdk.shared.mcp.read_resource.request import request as read_resource
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = [
    "Frame",
    "FRAME",
    "Postgres",
    "McpListTools",
    "McpListResources",
    "McpCallTool",
    "McpReadResource",
    "Civilization",
    "encode",
    "decode",
]


class Postgres(Strict):
    """The proxy's half of a database connection the container's driver
    opened. Tag `0`. An id the proxy minted, and the scope whose listener
    the driver dialled. What comes back is everything
    the database says; the server opens the other half, or declines by
    finishing this one with nothing before it. See
    `shared.containers.postgres`."""

    postgres: connect_request.Connect


class McpListTools(Strict):
    """What tools the caller's servers have. Tag `1`.

    The container asking OUTWARD: an agent's tool calls go to servers
    that live with the caller, so the five exchanges in `shared.mcp`
    travel this direction too."""

    mcp_list_tools: list_tools.Request


class McpListResources(Strict):
    """What resources they have. Tag `2`."""

    mcp_list_resources: list_resources.Request


class McpCallTool(Strict):
    """Run one of their tools. Tag `3`."""

    mcp_call_tool: call_tool.Request


class McpReadResource(Strict):
    """Read one of their resources. Tag `4`."""

    mcp_read_resource: read_resource.Request


class Civilization(Strict):
    """A civilization connection the program opened, by the id the proxy minted.
    Tag `6`.

    This half is the proxy's own. What comes back on it is everything the
    CIVILIZATION says, as `civilization.server.Frame`s; its finish is the connection
    closed, and an empty finish is the connection declined. See
    `shared.containers.civilization` for the pair."""

    civilization: civilization_request.Civilization


Frame = (
    Postgres
    | McpListTools
    | McpListResources
    | McpCallTool
    | McpReadResource
    | Literal["mcp_notifications"]
    | Civilization
)
"""What the proxy asks the server for once an agent container has begun.
A payload leads with one byte saying which, and the rest is that
variant's own bytes.

| tag | asks for |
|-----|----------|
| `0` | `Postgres` |
| `1` | `McpListTools` |
| `2` | `McpListResources` |
| `3` | `McpCallTool` |
| `4` | `McpReadResource` |
| `5` | `"mcp_notifications"`: everything their servers say on their own account; it carries nothing |
| `6` | `Civilization` |

Seven: everything an agent container asks of the world outside (its
database connections, its tool calls outward to the caller's MCP
servers, its civilization connection) which the server relays to the caller
as the provider protocol's own channel requests. A tool container's
begin has the first and the last, and no tool call outward."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_POSTGRES = 0
_MCP_LIST_TOOLS = 1
_MCP_LIST_RESOURCES = 2
_MCP_CALL_TOOL = 3
_MCP_READ_RESOURCE = 4
_MCP_NOTIFICATIONS = 5
_CIVILIZATION = 6


def encode(frame: Frame) -> bytes:
    """The tag, then the ask's own bytes: an id's four, MCP's params as
    JSON, or nothing."""
    if isinstance(frame, Postgres):
        return tagged(_POSTGRES, connect_request.encode_connect(frame.postgres))
    if isinstance(frame, McpListTools):
        return tagged(_MCP_LIST_TOOLS, list_tools.encode(frame.mcp_list_tools))
    if isinstance(frame, McpListResources):
        return tagged(_MCP_LIST_RESOURCES, list_resources.encode(frame.mcp_list_resources))
    if isinstance(frame, McpCallTool):
        return tagged(_MCP_CALL_TOOL, call_tool.encode(frame.mcp_call_tool))
    if isinstance(frame, McpReadResource):
        return tagged(_MCP_READ_RESOURCE, read_resource.encode(frame.mcp_read_resource))
    if isinstance(frame, Civilization):
        return tagged(_CIVILIZATION, civilization_request.encode(frame.civilization))
    return tagged(_MCP_NOTIFICATIONS)


def decode(data: bytes) -> Frame:
    """An ask out of its payload: no bytes is `empty`, a tag none of the
    seven is `unexpected_tag`, a connect not five bytes or naming no
    scope, a civilization id not four bytes, or MCP params that do not parse
    its own error."""
    tag, rest = split_tag(data)
    if tag == _POSTGRES:
        return Postgres(postgres=connect_request.decode_connect(rest))
    if tag == _MCP_LIST_TOOLS:
        return McpListTools(mcp_list_tools=list_tools.decode(rest))
    if tag == _MCP_LIST_RESOURCES:
        return McpListResources(mcp_list_resources=list_resources.decode(rest))
    if tag == _MCP_CALL_TOOL:
        return McpCallTool(mcp_call_tool=call_tool.decode(rest))
    if tag == _MCP_READ_RESOURCE:
        return McpReadResource(mcp_read_resource=read_resource.decode(rest))
    if tag == _MCP_NOTIFICATIONS:
        return "mcp_notifications"
    if tag == _CIVILIZATION:
        return Civilization(civilization=civilization_request.decode(rest))
    raise DecodeError("unexpected_tag", tag)
