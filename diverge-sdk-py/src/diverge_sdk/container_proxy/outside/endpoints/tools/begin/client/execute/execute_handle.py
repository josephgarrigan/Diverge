"""The begin scope, held for the connection's life."""

from __future__ import annotations

from typing import Literal, Never

from mcp_types import CallToolResult, ErrorData, ListResourcesResult, ListToolsResult, ReadResourceResult

from diverge_sdk.provider.endpoints.containers.client import ChannelStream, OpenError, UnaryError, unary
from diverge_sdk.provider.endpoints.containers.client.answered import (
    Authorizer,
    Civilization,
    McpCallTool,
    McpCloseSession,
    McpListResources,
    McpListTools,
    McpNotifications,
    McpReadResource,
    Postgres,
)
from diverge_sdk.shared.containers.authorizer.request import request as authorizer_request
from diverge_sdk.shared.containers.authorizer.response import answer as authorizer_answer
from diverge_sdk.shared.containers.civilization.client import frame as civilization_client
from diverge_sdk.shared.containers.civilization.request.civilization import Civilization as CivilizationRequest
from diverge_sdk.shared.containers.postgres.request.postgres import Postgres as PostgresRequest
from diverge_sdk.shared.mcp.attestation.caller import AgentVariant, Client, Public, ToolVariant
from diverge_sdk.shared.mcp.call_tool.request import request as call_tool
from diverge_sdk.shared.mcp.list_resources.request import request as list_resources
from diverge_sdk.shared.mcp.list_tools.request import request as list_tools
from diverge_sdk.shared.mcp.notifications.response.notification import Notification
from diverge_sdk.shared.mcp.read_resource.request import request as read_resource
from diverge_sdk.shared.mcp.session import Sessioned
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.credit import Receiver

from ..channel_request import frame as channel_request

__all__ = ["ExecuteHandle"]

_Caller = AgentVariant | Client | ToolVariant | Public


class ExecuteHandle:
    """The begin scope a tool container's server holds.

    Every channel the server may open on it is a method here (the five MCP
    exchanges into the container's server, the close of a caller's MCP
    session, the server's half of a database connection and of a civilization
    connection) and so is answering a channel the proxy opened, by the
    proxy's own channel number. Copies share the scope, which is how a
    connector's exchanges ride the runner's begin.

    Every MCP exchange's refusal (the container's server's error, whole)
    is the `refused` `UnaryError` carrying it.

    Letting go of it does nothing: no frame is sent. The scope is the
    connection's life, and the connection ends when the container
    does."""

    __slots__ = ("_handle", "_scope")

    def __init__(self, handle: Handle, scope: int) -> None:
        self._handle = handle
        self._scope = scope

    @property
    def scope(self) -> int:
        """The scope's number, as this end minted it."""
        return self._scope

    async def list_tools(self, request: Sessioned[list_tools.Request]) -> ListToolsResult:
        """What tools the container's server has."""
        payload = _payload(channel_request.McpListTools(mcp_list_tools=request))
        return await unary(self._handle, self._scope, payload, McpListTools)

    async def list_resources(self, request: Sessioned[list_resources.Request]) -> ListResourcesResult:
        """What resources it has."""
        payload = _payload(channel_request.McpListResources(mcp_list_resources=request))
        return await unary(self._handle, self._scope, payload, McpListResources)

    async def call_tool(self, request: Sessioned[call_tool.Request]) -> CallToolResult:
        """Run one of its tools."""
        payload = _payload(channel_request.McpCallTool(mcp_call_tool=request))
        return await unary(self._handle, self._scope, payload, McpCallTool)

    async def read_resource(self, request: Sessioned[read_resource.Request]) -> ReadResourceResult:
        """Read one of its resources."""
        payload = _payload(channel_request.McpReadResource(mcp_read_resource=request))
        return await unary(self._handle, self._scope, payload, McpReadResource)

    async def notifications(self, session: _Caller) -> ChannelStream[Notification | Literal["too_large"], ErrorData]:
        """Everything it says on its own account on `session`'s MCP
        session, for as long as the channel lives. Letting go of the
        stream before its finish sends the channel's own cancel."""
        payload = channel_request.encode(
            channel_request.McpNotifications(mcp_notifications=Sessioned(session=session, request=None))
        )
        return ChannelStream(await self._open(payload), McpNotifications)

    async def close_session(self, session: _Caller) -> None:
        """Close `session`'s MCP session: returns once the proxy has
        removed it, or found none open, which is closed all the same. The
        proxy's error is the `refused` `UnaryError`."""
        payload = _payload(channel_request.McpCloseSession(mcp_close_session=Sessioned(session=session, request=None)))
        await unary(self._handle, self._scope, payload, McpCloseSession)

    async def authorize(self, request: authorizer_request.Request) -> authorizer_answer.Answer:
        """Ask the program whether a request is authorized. Returns once it
        has answered, however long that takes; why it gave no answer is the
        `refused` `UnaryError`."""
        return await unary(self._handle, self._scope, _payload(channel_request.Authorizer(authorizer=request)), Authorizer)

    async def civilization(self, connection_id: int) -> ChannelStream[civilization_client.Frame, Never]:
        """The server's half of a civilization connection the proxy announced,
        quoting the id the proxy minted: what comes back is every client
        frame the program sent on it, until the finish, which is the
        program's socket ended. See `shared.containers.civilization`."""
        payload = channel_request.encode(channel_request.Civilization(civilization=CivilizationRequest(connection_id=connection_id)))
        return ChannelStream(await self._open(payload), Civilization)

    async def postgres(self, connection_id: int) -> ChannelStream[bytes, Never]:
        """The server's half of a database connection the proxy announced,
        quoting the id the proxy minted: what comes back is everything the
        container's driver wrote, until the finish."""
        payload = channel_request.encode(channel_request.Postgres(postgres=PostgresRequest(connection_id=connection_id)))
        return ChannelStream(await self._open(payload), Postgres)

    async def respond(self, channel: int, payload: bytes) -> None:
        """One answer on a channel the proxy opened, by its number."""
        await self._handle.send_channel_response(self._scope, channel, payload)

    async def finish(self, channel: int) -> None:
        """The end of the answers on a channel the proxy opened."""
        await self._handle.send_channel_response_finish(self._scope, channel)

    async def _open(self, payload: bytes) -> Receiver[bytes]:
        try:
            channel = await self._handle.send_channel_request(self._scope, payload)
        except Exception as cause:
            raise OpenError("send") from cause
        return channel.response_receiver


def _payload(frame: channel_request.Frame) -> bytes:
    """One channel request of this family, as its bytes; one that will
    not encode is the `request` `UnaryError`."""
    try:
        return channel_request.encode(frame)
    except Exception as cause:
        raise UnaryError[ErrorData]("request") from cause
