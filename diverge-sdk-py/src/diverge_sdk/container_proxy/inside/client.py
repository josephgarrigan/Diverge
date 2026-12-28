"""The client: the proxy, from the inside."""

from __future__ import annotations

import asyncio
from types import TracebackType
from typing import Any, TypeVar

from mcp_types import (
    CallToolRequestParams,
    CallToolResult,
    ListResourcesResult,
    ListToolsResult,
    PaginatedRequestParams,
    ReadResourceRequestParams,
    ReadResourceResult,
)
from pydantic import BaseModel, ValidationError

from diverge_sdk.shared.mcp._json import plain
from diverge_sdk.wire.client.socket_handle import SocketHandle

from . import autonomous as _autonomous
from . import civilization as _civilization
from .error import Error
from .mcp import mcp_url
from .mcp_peer import McpPeer
from .postgres import Scope, postgres_address, postgres_url, postgres_url_as

__all__ = ["Client"]

M = TypeVar("M", bound=BaseModel)


class Client:
    """The proxy beside the container, as one client.

    Made without a connection and held for the program's life; every
    feature the proxy carries is a method here: MCP, the civilization, Postgres,
    and an agent container's run of its own.
    MCP opens its session the first time it is used; the civilization is a
    WebSocket the program dials when it asks, and holds as a handle;
    Postgres is the program's own driver dialing the URL the client names.
    There is nothing to connect: `close` (or leaving an `async with`) ends
    the MCP session, where the Rust's ends when the client is dropped."""

    __slots__ = ("_mcp",)

    def __init__(self) -> None:
        """The client. No I/O happens here."""
        self._mcp: asyncio.Task[McpPeer] | None = None
        """The MCP session with the proxy's server at `/mcp`, made by the
        first MCP method that needs it."""

    async def _session(self) -> McpPeer:
        """The MCP session, dialed and initialized on first use.

        Concurrent first callers wait for the one dial; a dial that failed
        leaves nothing behind, so the next call tries again. The session
        answers the server's requests with refusals and ignores its
        notifications, and announces this package as the client. A caller
        cancelled while it waits does not cancel the dial the others wait
        for."""
        if self._mcp is None:
            dial = asyncio.get_running_loop().create_task(McpPeer.connect(mcp_url()))
            self._mcp = dial

            def forget(done: asyncio.Task[McpPeer]) -> None:
                if (done.cancelled() or done.exception() is not None) and self._mcp is done:
                    self._mcp = None

            dial.add_done_callback(forget)
        return await asyncio.shield(self._mcp)

    async def _exchange(self, method: str, params: BaseModel | None, result: type[M]) -> M:
        """One exchange on the session, its result read as `result`.
        `params` is written as rmcp's request writes its `params`, which
        every request of the four has: a list with none is `{}`, as
        rmcp's `RequestOptionalParam` writes it."""
        sent: Any = {} if params is None else plain(params)
        answer = await (await self._session()).request(method, sent)
        try:
            return result.model_validate(answer)
        except ValidationError as cause:
            raise Error("mcp_service", "the server's answer is not the result asked for") from cause

    async def mcp_list_tools(self, params: PaginatedRequestParams | None = None) -> ListToolsResult:
        """What tools there are. `None` asks for the first page."""
        return await self._exchange("tools/list", params, ListToolsResult)

    async def mcp_list_resources(self, params: PaginatedRequestParams | None = None) -> ListResourcesResult:
        """What resources there are. `None` asks for the first page."""
        return await self._exchange("resources/list", params, ListResourcesResult)

    async def mcp_call_tool(self, params: CallToolRequestParams) -> CallToolResult:
        """Run one tool.

        A tool that failed (the caller's server refused it, or the caller
        could not serve the call at all) comes back as a result with
        `is_error` set and the failure as its text; the proxy turns every
        such failure into one. An `Error` here is the MCP link itself
        failing, and nothing else."""
        return await self._exchange("tools/call", params, CallToolResult)

    async def mcp_read_resource(self, params: ReadResourceRequestParams) -> ReadResourceResult:
        """Read one resource, by URI."""
        return await self._exchange("resources/read", params, ReadResourceResult)

    async def mcp_peer(self) -> McpPeer:
        """The MCP session itself, for whatever the four methods do not
        cover. Dials the session if none exists yet."""
        return await self._session()

    async def civilization(self) -> SocketHandle:
        """Dial the civilization through the proxy, and hold the connection.

        What comes back is a `wire.client.handle.Handle` of the civilization
        protocol's own wire, on which every endpoint's `client.execute`
        under `civilization.endpoints` runs as it would for any client: the
        program mints scopes and channels, the civilization answers, and the
        proxy carries every frame between them. No credential is presented
        and none is asked for: the connection is served under the
        permissions the container's program declared in its `register`
        answer, and the proxy is the trust boundary, so the first frame on
        the socket is the first request. The router that reads the socket
        runs on a task of its own until the socket closes. Either kind of
        container dials it: an agent container's program and a tool
        container's alike.

        A program may dial more than once; each connection is its own,
        with scopes of its own."""
        return await _civilization.dial()

    def postgres_address(self, scope: Scope) -> tuple[str, int]:
        """Where to point the Postgres driver for one of the container's
        scopes: the proxy's pgwire listener for it on the container's
        loopback. See `postgres_address`."""
        return postgres_address(scope)

    def postgres_url(self, scope: Scope) -> str:
        """The whole URL of one of the container's scopes as its owner, for
        a driver that takes one. See `postgres_url`."""
        return postgres_url(scope)

    def postgres_url_as(self, scope: Scope, role: str) -> str:
        """The whole URL of one of the container's scopes as a role. See
        `postgres_url_as`."""
        return postgres_url_as(scope, role)

    async def autonomous(self) -> None:
        """Ask the proxy for a run of the program's own: `POST /autonomous`,
        with no body, an agent container's alone. Returns on any `2xx`;
        raises `Error` of kind `autonomous` where the request could not be
        carried, and `autonomous_refused`, with the status, where the proxy
        answered anything else. The rules, which are the proxy's:

        1. **`204`: a run will begin.** At once where no run is in
           progress; where one is, right after it ends. Asks made while
           one run is in progress are one more run, not one each.
        2. **The run is the proxy's to post**: `/run` with
           `{"type":"autonomous"}`, the agent `active` before its first
           chunk and `inactive` after its last, as every run.
        3. **Messages join it**, enqueued onto it as onto a chat run; a
           structured decision waits for it to end, as for any run but
           one a decision started.
        4. **A structured decision the proxy holds goes first** where both
           are waiting for the agent to be inactive.
        5. **`404` in a tool container**, which runs no loop."""
        await _autonomous.autonomous()

    async def close(self) -> None:
        """End the MCP session, if one was made: what letting go of the
        Rust's client does. The next MCP method dials a new one."""
        dial, self._mcp = self._mcp, None
        if dial is None:
            return
        try:
            peer = await dial
        except Exception:
            return
        await peer.close()

    async def __aenter__(self) -> Client:
        return self

    async def __aexit__(
        self,
        exc_type: type[BaseException] | None,
        exc: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        await self.close()
