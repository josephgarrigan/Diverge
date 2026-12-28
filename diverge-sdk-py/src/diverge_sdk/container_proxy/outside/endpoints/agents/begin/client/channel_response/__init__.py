"""What the server sends back on a begin, one module per kind of channel
the proxy opens.

Every one answers the CONTAINER, relayed: `postgres` is what its
database said, `civilization` the server frames that answer a frame of its
civilization connection, and the five `mcp_*` what the caller's MCP servers
answered its tool calls with; each the shape `shared` defines."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        civilization as civilization,
        mcp_call_tool as mcp_call_tool,
        mcp_list_resources as mcp_list_resources,
        mcp_list_tools as mcp_list_tools,
        mcp_notifications as mcp_notifications,
        mcp_read_resource as mcp_read_resource,
        postgres as postgres,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("civilization", "mcp_call_tool", "mcp_list_resources", "mcp_list_tools", "mcp_notifications", "mcp_read_resource", "postgres"))
