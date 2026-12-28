"""The answers a provider sends on the channels a caller opened.

`filetree` is the container's tree, `read` a file's bytes, `write_path` whether
one landed, `transfer` whether one landed in another container, `postgres` what
the container wrote on a database connection. The other five are what the
container's MCP server said, one per exchange, and each is the shape
`shared.mcp` defines: what a channel
carries is what MCP says it carries, whichever direction it runs."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        civilization as civilization,
        exec as exec,
        filetree as filetree,
        mcp_call_tool as mcp_call_tool,
        mcp_list_resources as mcp_list_resources,
        mcp_list_tools as mcp_list_tools,
        mcp_notifications as mcp_notifications,
        mcp_read_resource as mcp_read_resource,
        postgres as postgres,
        read as read,
        transfer as transfer,
        write_path as write_path,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        (
            "exec",
            "filetree",
            "mcp_call_tool",
            "mcp_list_resources",
            "mcp_list_tools",
            "mcp_notifications",
            "mcp_read_resource",
            "civilization",
            "postgres",
            "read",
            "transfer",
            "write_path",
        ),
    )
