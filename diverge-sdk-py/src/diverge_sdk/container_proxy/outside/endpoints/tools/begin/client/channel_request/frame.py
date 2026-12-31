"""What a client's channel request frame carries for a tool container
begin."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.authorizer.request import request as authorizer_request
from diverge_sdk.shared.containers.civilization.request import civilization as civilization_request
from diverge_sdk.shared.containers.postgres.request import postgres as postgres_request
from diverge_sdk.shared.mcp import session as mcp_session
from diverge_sdk.shared.mcp.call_tool.request import request as call_tool
from diverge_sdk.shared.mcp.list_resources.request import request as list_resources
from diverge_sdk.shared.mcp.list_tools.request import request as list_tools
from diverge_sdk.shared.mcp.read_resource.request import request as read_resource
from diverge_sdk.wire import cancel as wire_cancel
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = [
    "Frame",
    "FRAME",
    "Postgres",
    "Civilization",
    "McpListTools",
    "McpListResources",
    "McpCallTool",
    "McpReadResource",
    "McpNotifications",
    "McpCloseSession",
    "McpNotificationsCancel", "Authorizer",
    "CANCELS",
    "encode",
    "decode",
]

U32 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]


class Postgres(Strict):
    """The server's half of a database connection. Tag `0`. Opened once
    the server has taken the proxy's half, quoting the same connection;
    what comes back is everything the container's driver wrote. See
    `shared.containers.postgres` for the pair."""

    postgres: postgres_request.Postgres


class Civilization(Strict):
    """A civilization connection the program opened, by the id the proxy
    announced: the server's half of it. Tag `2`. What comes back on it is
    everything the PROGRAM sends, as `civilization.client.Frame`s; its finish is
    the program's socket ended. See `shared.containers.civilization` for the
    pair."""

    civilization: civilization_request.Civilization


class McpListTools(Strict):
    """What tools the container's server has. Tag `3`.

    The family's own exchange, and the first of five: the caller speaking
    to the MCP server inside, each of the exchanges in `shared.mcp` on a
    channel of its own, answered by the container's own server, each
    `Sessioned`: on the session of the caller it names, which the proxy
    opens on its first exchange, as `shared.mcp.session` states."""

    mcp_list_tools: mcp_session.Sessioned[list_tools.Request]


class McpListResources(Strict):
    """What resources it has. Tag `4`."""

    mcp_list_resources: mcp_session.Sessioned[list_resources.Request]


class McpCallTool(Strict):
    """Run one of its tools. Tag `5`."""

    mcp_call_tool: mcp_session.Sessioned[call_tool.Request]


class McpReadResource(Strict):
    """Read one of its resources. Tag `6`."""

    mcp_read_resource: mcp_session.Sessioned[read_resource.Request]


class McpNotifications(Strict):
    """Everything it says on its own account, on the session named. Tag
    `7`. Carries the session alone, and answers for as long as the channel
    lives with what the server sends on that session."""

    mcp_notifications: mcp_session.Sessioned[None]


class McpCloseSession(Strict):
    """The session named, closed. Tag `9`. The last hop of the caller's
    close. The rules:

    1. The proxy removes the session under the caller's `key` and closes
       it: its client cancelled, nothing dialled on it again, an exchange
       already holding the client finishing on it, and a notifications
       channel on it ending with its channel.
    2. It answers once (by a `close_session.response.Frame`) and then the
       finish: closed once the session is removed, and closed for a key
       with no session open.
    3. It is not the container's activity: it marks the container neither
       active nor inactive.
    4. The caller's next exchange on the same key, if one comes, makes a
       new session, as a first exchange does."""

    mcp_close_session: mcp_session.Sessioned[None]


class McpNotificationsCancel(Strict):
    """Stop a stream of notifications. Tag `10`.

    Carries the number of the channel it stops, as this end chose it when
    it opened that channel with `McpNotifications`: a `u32`, big-endian.
    It is that channel's cancel, as `wire.cancel` states one:

    1. It needs no room, and never waits.
    2. The proxy acts on it where it arrives: it sends nothing more on the
       channel named but its finish, and answers this one with a bare
       finish.
    3. A cancel that names a channel already finished, or one never
       opened, is answered with its finish and changes nothing.
    4. A client that lets go of that channel's answer before its finish
       sends it by itself."""

    mcp_notifications_cancel: U32


class Authorizer(Strict):
    """Whether the program authorizes a request put to the civilization. Tag
    `11`. Asked of the program on `POST /authorizer`, and answered once, by
    an `authorizer.response.Frame`, then the finish; however long that
    takes. It marks the container neither active nor inactive. See
    `shared.containers.authorizer`."""

    authorizer: authorizer_request.Request


Frame = (
    Postgres
    | Civilization
    | McpListTools
    | McpListResources
    | McpCallTool
    | McpReadResource
    | McpNotifications
    | McpCloseSession
    | McpNotificationsCancel
    | Authorizer
)
"""What the server asks the proxy for once a tool container has begun. A
payload leads with one byte saying which, and the rest is that variant's
own bytes.

| tag | asks for |
|-----|----------|
| `0` | `Postgres` |
| `1` | unused |
| `2` | `Civilization` |
| `3` | `McpListTools` |
| `4` | `McpListResources` |
| `5` | `McpCallTool` |
| `6` | `McpReadResource` |
| `7` | `McpNotifications` |
| `8` | unused |
| `9` | `McpCloseSession` |
| `10` | `McpNotificationsCancel` |
| `11` | `Authorizer` |

The first two tags are the same in both begin scopes (the second unused
in each) so a reader of one is a reader of both; what follows is this
family's own exchange, the close of a caller's MCP session,
and how a tool that is an authorizer is asked.
All of them reach INTO the container: the last hop of what a caller
opened on the provider."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_POSTGRES = 0
_CIVILIZATION = 2
_MCP_LIST_TOOLS = 3
_MCP_LIST_RESOURCES = 4
_MCP_CALL_TOOL = 5
_MCP_READ_RESOURCE = 6
_MCP_NOTIFICATIONS = 7
_MCP_CLOSE_SESSION = 9
_MCP_NOTIFICATIONS_CANCEL = 10
_AUTHORIZER = 11

CANCELS: wire_cancel.Cancels = wire_cancel.NONE.with_channels(((_MCP_NOTIFICATIONS, _MCP_NOTIFICATIONS_CANCEL),))
"""What the request says of cancels: its scope has none (a tool's begin
ends with its connection) and a stream of notifications is stopped by a
cancel of its own."""


def encode(frame: Frame) -> bytes:
    """The tag, then the ask's own bytes; the cancel is the tag and the
    channel's number."""
    if isinstance(frame, Postgres):
        return tagged(_POSTGRES, postgres_request.encode(frame.postgres))
    if isinstance(frame, Civilization):
        return tagged(_CIVILIZATION, civilization_request.encode(frame.civilization))
    if isinstance(frame, McpListTools):
        return tagged(_MCP_LIST_TOOLS, mcp_session.encode(frame.mcp_list_tools, mcp_session.LIST_TOOLS))
    if isinstance(frame, McpListResources):
        return tagged(_MCP_LIST_RESOURCES, mcp_session.encode(frame.mcp_list_resources, mcp_session.LIST_RESOURCES))
    if isinstance(frame, McpCallTool):
        return tagged(_MCP_CALL_TOOL, mcp_session.encode(frame.mcp_call_tool, mcp_session.CALL_TOOL))
    if isinstance(frame, McpReadResource):
        return tagged(_MCP_READ_RESOURCE, mcp_session.encode(frame.mcp_read_resource, mcp_session.READ_RESOURCE))
    if isinstance(frame, McpNotifications):
        return tagged(_MCP_NOTIFICATIONS, mcp_session.encode(frame.mcp_notifications, mcp_session.NOTIFICATIONS))
    if isinstance(frame, Authorizer):
        return tagged(_AUTHORIZER, authorizer_request.encode(frame.authorizer))
    if isinstance(frame, McpCloseSession):
        return tagged(_MCP_CLOSE_SESSION, mcp_session.encode(frame.mcp_close_session, mcp_session.CLOSE_SESSION))
    return wire_cancel.channel_cancel(_MCP_NOTIFICATIONS_CANCEL, frame.mcp_notifications_cancel)


def decode(data: bytes) -> Frame:
    """An ask out of its payload: no bytes is `empty`, a tag none of these
    is `unexpected_tag`, a cancel with no channel number `body`, and a
    body that does not read its own error."""
    tag, rest = split_tag(data)
    if tag == _POSTGRES:
        return Postgres(postgres=postgres_request.decode(rest))
    if tag == _CIVILIZATION:
        return Civilization(civilization=civilization_request.decode(rest))
    if tag == _MCP_LIST_TOOLS:
        return McpListTools(mcp_list_tools=mcp_session.decode(rest, mcp_session.LIST_TOOLS))
    if tag == _MCP_LIST_RESOURCES:
        return McpListResources(mcp_list_resources=mcp_session.decode(rest, mcp_session.LIST_RESOURCES))
    if tag == _MCP_CALL_TOOL:
        return McpCallTool(mcp_call_tool=mcp_session.decode(rest, mcp_session.CALL_TOOL))
    if tag == _MCP_READ_RESOURCE:
        return McpReadResource(mcp_read_resource=mcp_session.decode(rest, mcp_session.READ_RESOURCE))
    if tag == _MCP_NOTIFICATIONS:
        return McpNotifications(mcp_notifications=mcp_session.decode(rest, mcp_session.NOTIFICATIONS))
    if tag == _MCP_CLOSE_SESSION:
        return McpCloseSession(mcp_close_session=mcp_session.decode(rest, mcp_session.CLOSE_SESSION))
    if tag == _AUTHORIZER:
        return Authorizer(authorizer=authorizer_request.decode(rest))
    if tag == _MCP_NOTIFICATIONS_CANCEL:
        channel = wire_cancel.channel_of(data)
        if channel is None:
            raise DecodeError("body")
        return McpNotificationsCancel(mcp_notifications_cancel=channel)
    raise DecodeError("unexpected_tag", tag)
