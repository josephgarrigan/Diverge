"""What a client's channel request frame carries on a connect scope."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.mcp.call_tool.request import request as call_tool
from diverge_sdk.shared.mcp.list_resources.request import request as list_resources
from diverge_sdk.shared.mcp.list_tools.request import request as list_tools
from diverge_sdk.shared.mcp.notifications.request import request as notifications
from diverge_sdk.shared.mcp.read_resource.request import request as read_resource
from diverge_sdk.wire import cancel as wire_cancel
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = [
    "Frame",
    "FRAME",
    "McpListTools",
    "McpListResources",
    "McpCallTool",
    "McpReadResource",
    "McpNotificationsCancel",
    "CANCELS",
    "encode",
    "decode",
]

U32 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]


class McpListTools(Strict):
    """What tools are there. Tag `1`. One of the five exchanges
    `shared.mcp` defines: see `shared.mcp.list_tools` for what it asks
    and what answers it."""

    mcp_list_tools: list_tools.Request


class McpListResources(Strict):
    """What resources are there. Tag `2`. See
    `shared.mcp.list_resources`."""

    mcp_list_resources: list_resources.Request


class McpCallTool(Strict):
    """Run one tool. Tag `3`. See `shared.mcp.call_tool`."""

    mcp_call_tool: call_tool.Request


class McpReadResource(Strict):
    """Read one resource. Tag `4`. See `shared.mcp.read_resource`."""

    mcp_read_resource: read_resource.Request


class McpNotificationsCancel(Strict):
    """Stop a stream of notifications. Tag `6`.

    Carries the number of the channel it stops, as this end chose it when
    it opened that channel with `"mcp_notifications"`: a `u32`,
    big-endian. It is that channel's cancel, as `wire.cancel` states one:

    1. It needs no room, and never waits.
    2. The daemon acts on it where it arrives: it sends nothing more on
       the channel named but its finish, and answers this one with a
       bare finish.
    3. A cancel that names a channel already finished, or one never
       opened, is answered with its finish and changes nothing.
    4. A client that lets go of that channel's answer before its finish
       sends it by itself."""

    mcp_notifications_cancel: U32


Frame = (
    Literal["disconnect"]
    | McpListTools
    | McpListResources
    | McpCallTool
    | McpReadResource
    | Literal["mcp_notifications"]
    | McpNotificationsCancel
)
"""What a client asks the daemon for while a connect is open.

A payload leads with one byte saying which, and the rest is that
variant's own bytes: nothing for the disconnect, the exchange's request
as JSON for the MCP exchanges, the channel's number for the cancel.

| tag | asks for |
|-----|----------|
| `0` | `"disconnect"` |
| `1` | `McpListTools` |
| `2` | `McpListResources` |
| `3` | `McpCallTool` |
| `4` | `McpReadResource` |
| `5` | `"mcp_notifications"` |
| `6` | `McpNotificationsCancel` |

`"disconnect"` leaves the tool: it carries nothing, and it is the
scope's cancel, as `wire.cancel` states one: it needs no room, the
daemon acts on it where it arrives, and this channel is answered with a
bare finish. What follows is the scope's finish: the scope holds the
tool no more, a tool held by nothing else stops, and one that no agent
has is deleted. A disconnect of a scope that has finished, or a second
disconnect, changes nothing.
`"mcp_notifications"` is everything the server says on its own account:
see `shared.mcp.notifications`. All but the disconnect and the cancel
reach INTO the tool's container, which is the thing the client cannot
reach: it runs on a provider of the serving daemon's, and the serving
daemon holds its run."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

DISCONNECT = 0
MCP_LIST_TOOLS = 1
MCP_LIST_RESOURCES = 2
MCP_CALL_TOOL = 3
MCP_READ_RESOURCE = 4
MCP_NOTIFICATIONS = 5
MCP_NOTIFICATIONS_CANCEL = 6

CANCELS = wire_cancel.scope(DISCONNECT).with_channels(((MCP_NOTIFICATIONS, MCP_NOTIFICATIONS_CANCEL),))
"""What the request says of cancels: `"disconnect"` ends its scope, and
each stream of notifications is stopped by a cancel of its own."""


def encode(frame: Frame) -> bytes:
    """A tag, then the exchange's request as JSON, if it has one; a
    cancel's channel number, `u32` big-endian."""
    if isinstance(frame, McpListTools):
        return tagged(MCP_LIST_TOOLS, list_tools.encode(frame.mcp_list_tools))
    if isinstance(frame, McpListResources):
        return tagged(MCP_LIST_RESOURCES, list_resources.encode(frame.mcp_list_resources))
    if isinstance(frame, McpCallTool):
        return tagged(MCP_CALL_TOOL, call_tool.encode(frame.mcp_call_tool))
    if isinstance(frame, McpReadResource):
        return tagged(MCP_READ_RESOURCE, read_resource.encode(frame.mcp_read_resource))
    if isinstance(frame, McpNotificationsCancel):
        return wire_cancel.channel_cancel(MCP_NOTIFICATIONS_CANCEL, frame.mcp_notifications_cancel)
    if frame == "mcp_notifications":
        return tagged(MCP_NOTIFICATIONS, notifications.encode(None))
    return tagged(DISCONNECT)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own
    bytes, read as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DISCONNECT:
        return "disconnect"
    if tag == MCP_LIST_TOOLS:
        return McpListTools(mcp_list_tools=list_tools.decode(rest))
    if tag == MCP_LIST_RESOURCES:
        return McpListResources(mcp_list_resources=list_resources.decode(rest))
    if tag == MCP_CALL_TOOL:
        return McpCallTool(mcp_call_tool=call_tool.decode(rest))
    if tag == MCP_READ_RESOURCE:
        return McpReadResource(mcp_read_resource=read_resource.decode(rest))
    if tag == MCP_NOTIFICATIONS:
        notifications.decode(rest)
        return "mcp_notifications"
    if tag == MCP_NOTIFICATIONS_CANCEL:
        channel = wire_cancel.channel_of(data)
        if channel is None:
            raise DecodeError("body")
        return McpNotificationsCancel(mcp_notifications_cancel=channel)
    raise DecodeError("unexpected_tag", tag)
