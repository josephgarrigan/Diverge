"""A tool a connect is open on, and everything a client can do with it."""

from __future__ import annotations

import asyncio
from types import TracebackType
from typing import Literal

from mcp_types import (
    CallToolRequestParams,
    CallToolResult,
    ErrorData,
    ListResourcesResult,
    ListToolsResult,
    PaginatedRequestParams,
    ReadResourceRequestParams,
    ReadResourceResult,
)

from diverge_sdk.provider.endpoints.containers.client.answered.mcp_call_tool import McpCallTool
from diverge_sdk.provider.endpoints.containers.client.answered.mcp_list_resources import McpListResources
from diverge_sdk.provider.endpoints.containers.client.answered.mcp_list_tools import McpListTools
from diverge_sdk.provider.endpoints.containers.client.answered.mcp_notifications import McpNotifications
from diverge_sdk.provider.endpoints.containers.client.answered.mcp_read_resource import McpReadResource
from diverge_sdk.provider.endpoints.containers.client.open_error import OpenError
from diverge_sdk.provider.endpoints.containers.client.streams.channel_stream import ChannelStream
from diverge_sdk.provider.endpoints.containers.client.unary import UnaryError, unary
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.mcp.notifications.response.notification import Notification
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.client.scope import Scope
from diverge_sdk.wire.frame import server as server_frame
from diverge_sdk.wire.frame.error import FrameError

from .. import channel_request

__all__ = ["ExecuteHandle", "End", "McpNotificationsStream"]

McpNotificationsStream = ChannelStream[Notification, ErrorData]
"""The tool's notifications, for as long as the channel lives."""

End = Literal["finished", "closed"]
"""How a connect ended: `"finished"`, the finish came, the disconnect
answered or the tool's run ended; `"closed"`, the connection
ended before the finish."""


def _payload(frame: channel_request.Frame) -> bytes:
    """One channel request of this scope, as its bytes; one that will not
    encode is the `request` `OpenError`."""
    try:
        return channel_request.encode(frame)
    except Exception as cause:
        raise OpenError("request") from cause


def _unary_payload(frame: channel_request.Frame) -> bytes:
    """`_payload`, failing as a unary exchange fails."""
    try:
        return channel_request.encode(frame)
    except Exception as cause:
        raise UnaryError[ErrorData]("request") from cause


class ExecuteHandle:
    """The scope a connect opened, held for the connection's life.

    Every channel a client may open on the tool is a method
    here: the five MCP exchanges, and the disconnect. Each opens its own
    channel, so several may be in flight at once. The readers are the
    provider protocol's: the same shared frames answer the same five
    exchanges there, and the machinery that reads them is written once.

    Letting go disconnects. The Rust's drop is `close`, or leaving an
    `async with`: before the scope's finish it lets go of the scope's
    answer, which sends the disconnect by itself, as `disconnect` does,
    and the daemon finishes the scope where it arrives (see
    `wire.cancel`). A stream of notifications closed before its finish
    sends that channel's own cancel, and the connect goes on. The daemon
    finishes the scope on the tool's run ending, too."""

    __slots__ = ("_handle", "_scope", "_lock", "_end", "_image", "_template", "_name")

    def __init__(self, handle: Handle, scope: Scope, image: Image, template: str, name: str) -> None:
        self._image = image
        self._template = template
        self._name = name
        self._handle = handle
        self._scope = scope
        self._lock = asyncio.Lock()
        self._end: End | None = None

    @property
    def scope(self) -> int:
        """The scope's number, as this end minted it."""
        return self._scope.scope

    @property
    def image(self) -> Image:
        """The image the tool's container was made from, as the daemon
        told it on the connect: what a connecting daemon attests on the
        tool's answers."""
        return self._image

    @property
    def template(self) -> str:
        """The template the tool was made from, by id, as the daemon told
        it on the connect: likewise attested."""
        return self._template

    @property
    def name(self) -> str:
        """The name the tool's MCP server gives itself, as the daemon told
        it on the connect: what a connecting daemon merges the tool's
        list under, folded."""
        return self._name

    async def list_tools(self, params: PaginatedRequestParams | None = None) -> ListToolsResult:
        """`tools/list` against the tool."""
        payload = _unary_payload(channel_request.McpListTools(mcp_list_tools=params))
        return await unary(self._handle, self.scope, payload, McpListTools)

    async def list_resources(self, params: PaginatedRequestParams | None = None) -> ListResourcesResult:
        """`resources/list` against the tool."""
        payload = _unary_payload(channel_request.McpListResources(mcp_list_resources=params))
        return await unary(self._handle, self.scope, payload, McpListResources)

    async def call_tool(self, params: CallToolRequestParams) -> CallToolResult:
        """`tools/call` against the tool."""
        payload = _unary_payload(channel_request.McpCallTool(mcp_call_tool=params))
        return await unary(self._handle, self.scope, payload, McpCallTool)

    async def read_resource(self, params: ReadResourceRequestParams) -> ReadResourceResult:
        """`resources/read` against the tool."""
        payload = _unary_payload(channel_request.McpReadResource(mcp_read_resource=params))
        return await unary(self._handle, self.scope, payload, McpReadResource)

    async def notifications(self) -> McpNotificationsStream:
        """Everything the tool says on its own account, for as long as the
        channel lives."""
        payload = _payload("mcp_notifications")
        try:
            channel = await self._handle.send_channel_request(self.scope, payload)
        except Exception as cause:
            raise OpenError("send") from cause
        return ChannelStream(channel.response_receiver, McpNotifications)

    async def disconnect(self) -> None:
        """Leave the tool. The channel this opens is answered with a bare
        finish, read by nobody; what follows is the scope's own finish,
        on `wait`."""
        payload = _payload("disconnect")
        try:
            channel = await self._handle.send_channel_request(self.scope, payload)
        except Exception as cause:
            raise OpenError("send") from cause
        channel.response_receiver.close()

    async def wait(self) -> End:
        """The connection's end: `"finished"` at the finish, after the
        disconnect or at the tool's run ending, or `"closed"` where
        the connection went first. Resolves once, and answers the same
        way again after."""
        async with self._lock:
            if self._end is None:
                self._end = await self._read()
            return self._end

    async def _read(self) -> End:
        receiver = self._scope.response_receiver
        while True:
            data = await receiver.recv()
            if data is None:
                return "closed"
            try:
                frame = server_frame.decode(data)
            except FrameError:
                return "closed"
            if isinstance(frame, server_frame.ResponseFinish):
                return "finished"

    def close(self) -> None:
        """Let go of the scope: before its finish, the disconnect is sent
        by itself. Twice, or after the finish, is nothing."""
        self._scope.response_receiver.close()

    async def __aenter__(self) -> ExecuteHandle:
        return self

    async def __aexit__(
        self, kind: type[BaseException] | None, value: BaseException | None, traceback: TracebackType | None
    ) -> None:
        self.close()
