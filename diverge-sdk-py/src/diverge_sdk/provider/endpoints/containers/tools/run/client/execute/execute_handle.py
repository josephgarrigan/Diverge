"""A running tool container, and everything a caller can do with it."""

from __future__ import annotations

from typing import Literal

from mcp_types import (
    CallToolRequestParams,
    CallToolResult,
    ListResourcesResult,
    ListToolsResult,
    PaginatedRequestParams,
    ReadResourceRequestParams,
    ReadResourceResult,
)

from diverge_sdk.shared.containers.api import request as api_request
from diverge_sdk.shared.containers.authorizer.request import request as authorizer_request
from diverge_sdk.shared.containers.authorizer.response import answer as authorizer_answer
from diverge_sdk.shared.containers.exec.request import request as exec_request
from diverge_sdk.shared.containers.frontend import output as frontend_output
from diverge_sdk.shared.containers.frontend import request as frontend_request
from diverge_sdk.shared.containers.read.request import request as read_request
from diverge_sdk.shared.containers.terminal import output as terminal_output
from diverge_sdk.shared.containers.terminal import session
from diverge_sdk.shared.containers.terminal.open import Open
from diverge_sdk.shared.containers.transfer.request import request as transfer_request
from diverge_sdk.shared.containers.usage.response import frame as usage_response
from diverge_sdk.shared.containers.write_path.request import request as write_path_request
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.mcp.attestation.caller import Caller
from diverge_sdk.shared.mcp.notifications.response.notification import Notification
from diverge_sdk.shared.mcp.session import Sessioned

from mcp_types import ErrorData

from .....client.answered import (
    ApiOutput,
    Authorizer,
    FrontendOutput,
    McpCallTool,
    McpCloseSession,
    McpListResources,
    McpListTools,
    McpNotifications,
    McpReadResource,
    TerminalDone,
    TerminalOpened,
    TerminalOutput,
    Usage,
)
from .....client.open_error import OpenError
from .....client.scoped import Scoped
from .....client.streams.channel_stream import ChannelStream
from .....client.unary import UnaryError
from .....client.writes import Content
from ..channel_request import frame as channel_request
from .exec import Exec, ExecStream
from .filetree import Filetree, FiletreeStream
from .read import Read, ReadStream
from .transfer import Transfer
from .write_path import WritePath

__all__ = ["ExecuteHandle", "McpNotificationsStream"]

McpNotificationsStream = ChannelStream[Notification | Literal["too_large"], ErrorData]
"""The servers' notifications, for as long as the channel lives."""


def _payload(frame: channel_request.Frame) -> bytes:
    """One channel request of this family, as its bytes."""
    return channel_request.encode(frame)


def _opening(frame: channel_request.Frame) -> bytes:
    """A channel request for a stream: one that would not encode is the
    `request` `OpenError`."""
    try:
        return _payload(frame)
    except Exception as cause:
        raise OpenError("request") from cause


def _asking(frame: channel_request.Frame) -> bytes:
    """A channel request for one answer: one that would not encode is the
    `request` `UnaryError`."""
    try:
        return _payload(frame)
    except Exception as cause:
        raise UnaryError[object]("request") from cause


class ExecuteHandle:
    """The scope a run opened, held for the container's life.

    Every channel a caller may open into a tool container is a method
    here: the tree watched, a file read or written, the five MCP
    exchanges into the server the container runs, and the cancel. What the
    proxy says of the container's activity is not: it is the
    `ExecuteStream` `execute` handed back beside this. Each opens its own
    channel, so several may be in flight at once. Every holder of one
    handle shares the scope, and `ended` reports the same end to all.

    # Letting go of it does nothing; letting go of the run's stream cancels

    A handle is a way in: forgetting it sends nothing. What holds the run
    is its `ExecuteStream`: closed before the run's finish, it sends the
    run's cancel, which stops the container (see `wire.cancel`). So
    ending a run is `cancel`, closing its stream, or the connection
    going. A channel's stream (a file tree, a read, a command, a
    terminal's output, a frontend or API request, a stream of
    notifications) closed before its finish sends that channel's own
    cancel, and the run goes on."""

    __slots__ = ("_scoped",)

    def __init__(self, scoped: Scoped) -> None:
        self._scoped = scoped

    @property
    def scope(self) -> int:
        """The scope's number, as this end minted it."""
        return self._scoped.scope

    async def ended(self) -> None:
        """The run's end: returns when the scope finishes as it should (a
        cancel, or the container's own end) and raises the `WaitError` it
        ended with otherwise, the provider's error among them. Answers the
        same way every time after.

        It reads nothing: the main stream is the container's activity, and
        the `ExecuteStream` `execute` handed back is its reader. This waits
        for that reader to reach the end, so that no word is lost to a
        caller who only wanted to know the run is over; a caller that wants
        the end and not the activity drains the stream."""
        await self._scoped.ended()

    async def cancel(self) -> None:
        """Cancel the run: stop the container. The channel this opens is
        answered with a bare finish; what follows is the scope's own
        finish, on `ended`."""
        await self._scoped.bare(_opening("cancel"))

    async def filetree(self) -> FiletreeStream:
        """Watch the container's tree: a snapshot, then every change."""
        return await self._scoped.open(_opening("filetree"), Filetree)

    async def read(self, path: list[str]) -> ReadStream:
        """Read one file out of the container, as path components from its
        root."""
        return await self._scoped.open(
            _opening(channel_request.Read(read=read_request.Request(path=path))), Read
        )

    async def exec(self, command: exec_request.Request) -> ExecStream:
        """Run one command in the container, its output streamed (see
        `shared.containers.exec`). Closing the stream before its finish
        sends the channel's cancel, which kills the command."""
        return await self._scoped.open(_opening(channel_request.Exec(exec=command)), Exec)

    async def terminal_open(self, size: Open) -> int:
        """Start a terminal the provider holds, and answer its id (see
        `shared.containers.terminal.session`)."""
        return await self._scoped.unary(_asking(channel_request.TerminalOpen(terminal_open=size)), TerminalOpened)

    async def terminal_attach(self, id: int) -> ChannelStream[terminal_output.Owned, shared_error.Error]:
        """Stream a held terminal's output: its scrollback, then live.
        Closing the stream before its finish sends the detach; the
        terminal goes on."""
        return await self._scoped.open(
            _opening(channel_request.TerminalAttach(terminal_attach=session.Id(id=id))), TerminalOutput
        )

    async def terminal_stdin(self, id: int, bytes: bytes) -> None:
        """Write bytes to a held terminal's stdin; returns once written."""
        frame = channel_request.TerminalStdin(terminal_stdin=session.Stdin(id=id, bytes=bytes))
        await self._scoped.unary(_asking(frame), TerminalDone)

    async def terminal_resize(self, id: int, cols: int, rows: int) -> None:
        """Set a held terminal's size."""
        frame = channel_request.TerminalResize(terminal_resize=session.Resize(id=id, cols=cols, rows=rows))
        await self._scoped.unary(_asking(frame), TerminalDone)

    async def terminal_close(self, id: int) -> None:
        """Kill a held terminal's shell."""
        await self._scoped.unary(_asking(channel_request.TerminalClose(terminal_close=session.Id(id=id))), TerminalDone)

    async def memory_usage(self) -> usage_response.Frame:
        """How much memory the container is using, as the provider measures
        it now: the count, `"unsupported"`, or its error."""
        return await self._scoped.unary(_asking("memory_usage"), Usage)

    async def disk_usage(self) -> usage_response.Frame:
        """How much of its own disk the container is using, as the provider
        measures it now: the count, `"unsupported"`, or its error."""
        return await self._scoped.unary(_asking("disk_usage"), Usage)

    async def frontend(
        self, head: frontend_request.Head, body: Content
    ) -> tuple[ChannelStream[frontend_output.Owned, shared_error.Error], int]:
        """One HTTP request to the program's frontend: `head`, its body
        `body`'s pieces, which the provider asks for; its answer as a
        stream, and the write id the body is kept under until `forget`
        takes it back. Closing the stream before its finish sends the
        channel's cancel, which drops the request."""

        def encode(write_id: int) -> bytes:
            request = frontend_request.Request(
                write_id=write_id, method=head.method, path=head.path, headers=head.headers
            )
            return _payload(channel_request.Frontend(frontend=request))

        return await self._scoped.open_writing(encode, body, FrontendOutput)

    async def api(
        self, head: api_request.Head, body: Content
    ) -> tuple[ChannelStream[frontend_output.Owned, shared_error.Error], int]:
        """One HTTP request to the program's API: `head`, its body `body`'s
        pieces, which the provider asks for; its answer as a stream, and
        the write id the body is kept under until `forget` takes it back.
        Closing the stream before its finish sends the channel's cancel,
        which drops the request. A `frontend` request's twin, under the
        channel's other tag."""

        def encode(write_id: int) -> bytes:
            request = api_request.Request(write_id=write_id, method=head.method, path=head.path, headers=head.headers)
            return _payload(channel_request.Api(api=request))

        return await self._scoped.open_writing(encode, body, ApiOutput)

    def forget(self, write_id: int) -> None:
        """Take back a body kept for a request whose provider never asked
        for it: called once the request's stream is done."""
        self._scoped.forget(write_id)

    async def write(self, path: list[str], content: Content) -> None:
        """Write one file into the container, whole, from `content`'s
        pieces; returns when it is at the path. Cancelled before its answer, the
        write is let go of: see `Scoped.write`."""

        def encode(write_id: int) -> bytes:
            return _payload(channel_request.Write(write=write_path_request.Request(write_id=write_id, path=path)))

        await self._scoped.write(encode, content, WritePath)

    async def transfer(self, path: list[str], id: str, destination: list[str]) -> None:
        """Copy one file out of this container into the container under
        `id`, at `destination`, without the bytes passing through here;
        returns when it is at the destination. The caller must be running
        both containers, or the provider refuses."""
        frame = channel_request.Transfer(
            transfer=transfer_request.Request(path=path, id=id, destination=destination)
        )
        await self._scoped.unary(_asking(frame), Transfer)

    async def list_tools(self, session: Caller, params: PaginatedRequestParams | None) -> ListToolsResult:
        """`tools/list` against the server inside the container, on
        `session`'s MCP session."""
        frame = channel_request.McpListTools(mcp_list_tools=Sessioned(session=session, request=params))
        return await self._scoped.unary(_asking(frame), McpListTools)

    async def list_resources(self, session: Caller, params: PaginatedRequestParams | None) -> ListResourcesResult:
        """`resources/list` against the server inside the container, on
        `session`'s MCP session."""
        frame = channel_request.McpListResources(mcp_list_resources=Sessioned(session=session, request=params))
        return await self._scoped.unary(_asking(frame), McpListResources)

    async def authorize(self, request: authorizer_request.Request) -> authorizer_answer.Answer:
        """Ask the program whether a request is authorized. Returns once it
        has answered, however long that takes; why it gave no answer is the
        `refused` `UnaryError`."""
        return await self._scoped.unary(_asking(channel_request.Authorizer(authorizer=request)), Authorizer)

    async def call_tool(self, session: Caller, params: CallToolRequestParams) -> CallToolResult:
        """`tools/call` against the server inside the container, on
        `session`'s MCP session."""
        frame = channel_request.McpCallTool(mcp_call_tool=Sessioned(session=session, request=params))
        return await self._scoped.unary(_asking(frame), McpCallTool)

    async def read_resource(self, session: Caller, params: ReadResourceRequestParams) -> ReadResourceResult:
        """`resources/read` against the server inside the container, on
        `session`'s MCP session."""
        frame = channel_request.McpReadResource(mcp_read_resource=Sessioned(session=session, request=params))
        return await self._scoped.unary(_asking(frame), McpReadResource)

    async def notifications(self, session: Caller) -> McpNotificationsStream:
        """Everything the server inside the container says on its own
        account on `session`'s MCP session, for as long as the channel
        lives."""
        frame = channel_request.McpNotifications(mcp_notifications=Sessioned(session=session, request=None))
        return await self._scoped.open(_opening(frame), McpNotifications)

    async def close_session(self, session: Caller) -> None:
        """Close `session`'s MCP session in the container, relayed through
        the provider to the proxy: returns once the proxy has removed it,
        or found none open, which is closed all the same. The caller's side
        asks it when the session is over on its side; the proxy's error is
        the `refused` `UnaryError`."""
        frame = channel_request.McpCloseSession(mcp_close_session=Sessioned(session=session, request=None))
        await self._scoped.unary(_asking(frame), McpCloseSession)

    def __repr__(self) -> str:
        return f"ExecuteHandle({self._scoped!r})"
