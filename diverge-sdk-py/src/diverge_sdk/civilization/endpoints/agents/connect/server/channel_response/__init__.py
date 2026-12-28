"""What the civilization answers each channel of a connect with, one module
per channel the client opens.

The five `mcp_*` are what the agent's tools answered, each the
exchange's own frame of `shared.mcp`, aliased as the provider protocol
aliases the same five: the four that answer once are one channel
response then the finish, the notifications one per notification until
the scope ends. The disconnect is answered by nothing: the scope's
finish is its answer."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        mcp_call_tool as mcp_call_tool,
        mcp_list_resources as mcp_list_resources,
        mcp_list_tools as mcp_list_tools,
        mcp_notifications as mcp_notifications,
        mcp_read_resource as mcp_read_resource,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('mcp_call_tool', 'mcp_list_resources', 'mcp_list_tools', 'mcp_notifications', 'mcp_read_resource', ))
