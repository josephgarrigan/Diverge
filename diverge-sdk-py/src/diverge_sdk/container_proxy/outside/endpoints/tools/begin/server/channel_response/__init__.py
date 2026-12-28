"""The answers the proxy sends on the channels the server opened.

`civilization` is what the program sent on a civilization connection, `postgres` is
what the container's driver wrote on a database connection. The five
`mcp_*` are what the container's own MCP server answered (the family's
own, each the shape `shared.mcp` defines) and `mcp_close_session` what
the proxy answers when a caller's session is closed."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        civilization as civilization,
        mcp_call_tool as mcp_call_tool,
        mcp_close_session as mcp_close_session,
        mcp_list_resources as mcp_list_resources,
        mcp_list_tools as mcp_list_tools,
        mcp_notifications as mcp_notifications,
        mcp_read_resource as mcp_read_resource,
        postgres as postgres,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("civilization", "mcp_call_tool", "mcp_close_session", "mcp_list_resources", "mcp_list_tools", "mcp_notifications", "mcp_read_resource", "postgres"))
