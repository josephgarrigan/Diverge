"""What a client's channel request frame carries for a tool container
run."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.api import request as api_request
from diverge_sdk.shared.containers.authorizer.request import request as authorizer_request
from diverge_sdk.shared.containers.civilization.request import civilization as civilization_request
from diverge_sdk.shared.containers.exec.request import request as exec_request
from diverge_sdk.shared.containers.frontend import request as frontend_request
from diverge_sdk.shared.containers.postgres.request import postgres as postgres_request
from diverge_sdk.shared.containers.read.request import request as read_request
from diverge_sdk.shared.containers.terminal import open as terminal_open_request
from diverge_sdk.shared.containers.terminal import session as terminal_session
from diverge_sdk.shared.containers.transfer.request import request as transfer_request
from diverge_sdk.shared.containers.write_path.request import request as write_path_request
from diverge_sdk.shared.mcp import session as mcp_session
from diverge_sdk.shared.mcp.call_tool.request import request as call_tool
from diverge_sdk.shared.mcp.list_resources.request import request as list_resources
from diverge_sdk.shared.mcp.list_tools.request import request as list_tools
from diverge_sdk.shared.mcp.read_resource.request import request as read_resource
from diverge_sdk.wire import cancel as wire_cancel
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Read",
    "Write",
    "Transfer",
    "Postgres",
    "Civilization",
    "McpListTools",
    "McpListResources",
    "McpCallTool",
    "McpReadResource",
    "McpNotifications",
    "Exec",
    "TerminalOpen",
    "TerminalAttach",
    "TerminalStdin",
    "TerminalResize",
    "TerminalClose",
    "Frontend",
    "McpCloseSession",
    "Api",
    "Authorizer",
    "FiletreeCancel",
    "ReadCancel",
    "ExecCancel",
    "TerminalDetach",
    "FrontendCancel",
    "ApiCancel",
    "McpNotificationsCancel",
    "WriteCancel",
    "TransferCancel",
    "CANCELS",
    "encode",
    "decode",
]

U32 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]


class Read(Strict):
    """One file, read out of the container. Tag `2`. See
    `shared.containers.read` for why this is one file and never a
    directory."""

    read: read_request.Request


class Write(Strict):
    """One file, written into the container. Tag `3`.

    Carries no content. The provider answers by opening a channel of its
    own asking for it: see `shared.containers.write_path` for why it
    travels that direction, and `shared.containers.write_bytes` for what
    comes back."""

    write: write_path_request.Request


class Transfer(Strict):
    """One file, copied into another container. Tag `4`.

    The other container by its id, and the caller must be running it.
    The provider reads the file out of this container and writes it
    into that one on its own connections to the two proxies, and nothing
    of the file comes back here: one answer does. See
    `shared.containers.transfer` for the rule."""

    transfer: transfer_request.Request


class Postgres(Strict):
    """The caller's half of a database connection. Tag `5`.

    Opened once the caller has taken the provider's half, quoting the
    same connection; what comes back is everything the container wrote.
    See `shared.containers.postgres` for the pair."""

    postgres: postgres_request.Postgres


class Civilization(Strict):
    """A civilization connection the container's program opened, by the id the
    provider announced: this end's half of it. Tag `7`.

    What comes back on it is everything the PROGRAM sends, as
    `shared.containers.civilization.client.Frame`s; its finish is the program's
    socket ended. See `shared.containers.civilization` for the pair."""

    civilization: civilization_request.Civilization


class McpListTools(Strict):
    """What tools are there. Tag `8`.

    One of the five exchanges `shared.mcp` defines, each `Sessioned`: the
    caller whose MCP session it belongs to, carried through to the
    container's proxy, as `shared.mcp.session` states. See
    `shared.mcp.list_tools` for what it asks and what answers it."""

    mcp_list_tools: mcp_session.Sessioned[list_tools.Request]


class McpListResources(Strict):
    """What resources are there. Tag `9`. See `shared.mcp.list_resources`."""

    mcp_list_resources: mcp_session.Sessioned[list_resources.Request]


class McpCallTool(Strict):
    """Run one tool. Tag `10`. See `shared.mcp.call_tool`."""

    mcp_call_tool: mcp_session.Sessioned[call_tool.Request]


class McpReadResource(Strict):
    """Read one resource. Tag `11`. See `shared.mcp.read_resource`."""

    mcp_read_resource: mcp_session.Sessioned[read_resource.Request]


class McpNotifications(Strict):
    """Everything the server says on its own account. Tag `12`. See
    `shared.mcp.notifications`."""

    mcp_notifications: mcp_session.Sessioned[None]


class Exec(Strict):
    """Run one command in the container, its output streamed: the
    provider opens an exec scope on the proxy and relays the stream, as
    `shared.containers.exec` states it. Tag `15`. The channel's cancel,
    `ExecCancel`, kills the command."""

    exec: exec_request.Request


class TerminalOpen(Strict):
    """Start a terminal the provider holds, answered by its id (see
    `shared.containers.terminal.session`). Tag `16`."""

    terminal_open: terminal_open_request.Open


class TerminalAttach(Strict):
    """Stream a held terminal's output: its scrollback, then live. Tag
    `17`."""

    terminal_attach: terminal_session.Id


class TerminalStdin(Strict):
    """Write bytes to a held terminal's stdin: the terminal's id and what
    is written. Tag `18`."""

    terminal_stdin: terminal_session.Stdin


class TerminalResize(Strict):
    """Set a held terminal's size. Tag `19`."""

    terminal_resize: terminal_session.Resize


class TerminalClose(Strict):
    """Kill a held terminal's shell. Tag `20`."""

    terminal_close: terminal_session.Id


class Frontend(Strict):
    """One HTTP request to the program's frontend, its body asked for by
    its write id as a write's content is (see
    `shared.containers.frontend`). Tag `21`."""

    frontend: frontend_request.Request


class McpCloseSession(Strict):
    """The caller's MCP session, closed. Tag `22`.

    Not one of the five: the caller's side says it is done with the
    session it names. The rules:

    1. The session closed is the one the `Sessioned` caller names, by its
       `key`; the request carries nothing else.
    2. The provider relays it to the container's proxy as it came, and
       the proxy's answer back, as it does the five.
    3. It is answered once, by a `shared.mcp.close_session.response.Frame`
       (`closed` or the error), and then the finish; a session that is
       not open is `closed` all the same.
    4. It is not the container's activity: it activates nothing."""

    mcp_close_session: mcp_session.Sessioned[None]


class Api(Strict):
    """One HTTP request to the program's API, its body asked for by its
    write id as a write's content is (see `shared.containers.api`). Tag
    `23`. A frontend request's twin beneath another prefix: the same
    request, the same answer, the same rules."""

    api: api_request.Request


class FiletreeCancel(Strict):
    """Stop a file tree. Tag `24`.

    Carries the number of the channel it stops, as this end chose it when
    it opened that channel with `"filetree"`: a `u32`, big-endian. It is
    that channel's cancel, as `wire.cancel` states one:

    1. It needs no room, and never waits.
    2. The provider acts on it where it arrives: it sends nothing more on
       the channel named but its finish, and answers this one with a
       bare finish.
    3. A cancel that names a channel already finished, or one never
       opened, is answered with its finish and changes nothing.
    4. A client that lets go of that channel's answer before its finish
       sends it by itself."""

    filetree_cancel: U32


class ReadCancel(Strict):
    """Stop a read. Tag `25`. A channel's cancel, as `FiletreeCancel`
    states, for a channel opened with `Read`."""

    read_cancel: U32


class ExecCancel(Strict):
    """Stop a command: it is killed, as its process group. Tag `26`. A
    channel's cancel, as `FiletreeCancel` states, for a channel opened
    with `Exec`."""

    exec_cancel: U32


class TerminalDetach(Strict):
    """Stop following a terminal's output: the session, and its shell,
    live on, to be attached to again or closed by `TerminalClose`. Tag
    `27`. A channel's cancel, as `FiletreeCancel` states, for a channel
    opened with `TerminalOpen` or `TerminalAttach`."""

    terminal_detach: U32


class FrontendCancel(Strict):
    """Stop a frontend request: it is dropped. Tag `28`. A channel's
    cancel, as `FiletreeCancel` states, for a channel opened with
    `Frontend`."""

    frontend_cancel: U32


class ApiCancel(Strict):
    """Stop an API request: it is dropped. Tag `29`. A channel's cancel,
    as `FiletreeCancel` states, for a channel opened with `Api`."""

    api_cancel: U32


class McpNotificationsCancel(Strict):
    """Stop a stream of notifications. Tag `30`. A channel's cancel, as
    `FiletreeCancel` states, for a channel opened with
    `McpNotifications`."""

    mcp_notifications_cancel: U32


class WriteCancel(Strict):
    """Stop a write: the content is asked for no further, and the file is
    as it was. Tag `31`. A channel's cancel, as `FiletreeCancel` states,
    for a channel opened with `Write`."""

    write_cancel: U32


class TransferCancel(Strict):
    """Stop a transfer: the file is read and written no further, and the
    destination is as it was. Tag `32`. A channel's cancel, as
    `FiletreeCancel` states, for a channel opened with `Transfer`."""

    transfer_cancel: U32


class Authorizer(Strict):
    """Whether the program authorizes a request put to the civilization. Tag
    `35`. Asked of the program on `POST /authorizer`, and answered once, by
    an `authorizer.response.Frame`, then the finish; however long that
    takes. It marks the container neither active nor inactive. See
    `shared.containers.authorizer`."""

    authorizer: authorizer_request.Request


Frame = (
    Literal["cancel", "filetree"]
    | Read
    | Write
    | Transfer
    | Postgres
    | Civilization
    | McpListTools
    | McpListResources
    | McpCallTool
    | McpReadResource
    | McpNotifications
    | Exec
    | TerminalOpen
    | TerminalAttach
    | TerminalStdin
    | TerminalResize
    | TerminalClose
    | Frontend
    | McpCloseSession
    | Api
    | FiletreeCancel
    | ReadCancel
    | ExecCancel
    | TerminalDetach
    | FrontendCancel
    | ApiCancel
    | McpNotificationsCancel
    | WriteCancel
    | TransferCancel
    | Authorizer
    | Literal["memory_usage", "disk_usage"]
)
"""What a caller asks a provider for while a tool container runs.

A payload leads with one byte saying which, and the rest is that
variant's own bytes.

| tag | asks for |
|-----|----------|
| `0` | `"cancel"`: cancel the run, stop the container. The scope's cancel, as `wire.cancel` states one: it needs no room and is acted on where it arrives; its channel is answered with a bare finish, and then comes the end of the SCOPE. The scope IS the container's life, so dropping the connection stops it too, but a provider cannot tell a deliberate exit from a network that stopped answering; this is unambiguous and immediate |
| `1` | `"filetree"`: carries nothing; the container's filesystem, watched: a snapshot and then every change, for as long as the channel lives. See `shared.filetree` |
| `2` | `Read` |
| `3` | `Write` |
| `4` | `Transfer` |
| `5` | `Postgres` |
| `6` | unused |
| `7` | `Civilization` |
| `8` | `McpListTools` |
| `9` | `McpListResources` |
| `10` | `McpCallTool` |
| `11` | `McpReadResource` |
| `12` | `McpNotifications` |
| `13` | unused |
| `14` | unused |
| `15` | `Exec` |
| `16` | `TerminalOpen` |
| `17` | `TerminalAttach` |
| `18` | `TerminalStdin` |
| `19` | `TerminalResize` |
| `20` | `TerminalClose` |
| `21` | `Frontend` |
| `22` | `McpCloseSession` |
| `23` | `Api` |
| `24` | `FiletreeCancel` |
| `25` | `ReadCancel` |
| `26` | `ExecCancel` |
| `27` | `TerminalDetach` |
| `28` | `FrontendCancel` |
| `29` | `ApiCancel` |
| `30` | `McpNotificationsCancel` |
| `31` | `WriteCancel` |
| `32` | `TransferCancel` |
| `33` | `"memory_usage"`: no body; how much memory the container is using, answered with exactly one `shared.containers.usage.response.Frame` (the count in bytes, `unsupported` where the provider does not hold `memory_usage` out, or its error) and the finish. It has no cancel: it is one answer, and soon |
| `34` | `"disk_usage"`: no body; how much of its own disk the container is using, what it has written to its own writable layer; answered as `memory_usage` is |
| `35` | `Authorizer` |

The first seven tags are the same in every container scope (the seventh unused
in each, where an image's document was once asked for and is now read on the
image's own scope) in the same order, so a reader of one is a reader of all;
what follows is this family's own exchange. Tag `13` is unused: it once carried
a mount made while the container ran, and it is never given to another request.
Tag `14` is unused: it once carried a feed of values to the program, and it is
never given to another request. All of them but the first reach INTO the
container, which is the thing a caller cannot dial: it runs on the provider.
That is the whole reason these channels
open outward from the client rather than the other way."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_CANCEL = 0
_FILETREE = 1
_READ = 2
_WRITE = 3
_TRANSFER = 4
_POSTGRES = 5
_CIVILIZATION = 7
_MCP_LIST_TOOLS = 8
_MCP_LIST_RESOURCES = 9
_MCP_CALL_TOOL = 10
_MCP_READ_RESOURCE = 11
_MCP_NOTIFICATIONS = 12
_EXEC = 15
_TERMINAL_OPEN = 16
_TERMINAL_ATTACH = 17
_TERMINAL_STDIN = 18
_TERMINAL_RESIZE = 19
_TERMINAL_CLOSE = 20
_FRONTEND = 21
_MCP_CLOSE_SESSION = 22
_API = 23
_FILETREE_CANCEL = 24
_READ_CANCEL = 25
_EXEC_CANCEL = 26
_TERMINAL_DETACH = 27
_FRONTEND_CANCEL = 28
_API_CANCEL = 29
_MCP_NOTIFICATIONS_CANCEL = 30
_WRITE_CANCEL = 31
_TRANSFER_CANCEL = 32
_MEMORY_USAGE = 33
_DISK_USAGE = 34
_AUTHORIZER = 35

CANCELS: wire_cancel.Cancels = wire_cancel.scope(_CANCEL).with_channels(
    (
        (_WRITE, _WRITE_CANCEL),
        (_TRANSFER, _TRANSFER_CANCEL),
        (_FILETREE, _FILETREE_CANCEL),
        (_READ, _READ_CANCEL),
        (_EXEC, _EXEC_CANCEL),
        (_TERMINAL_OPEN, _TERMINAL_DETACH),
        (_TERMINAL_ATTACH, _TERMINAL_DETACH),
        (_FRONTEND, _FRONTEND_CANCEL),
        (_API, _API_CANCEL),
        (_MCP_NOTIFICATIONS, _MCP_NOTIFICATIONS_CANCEL),
    )
)
"""What the request says of cancels: `"cancel"` ends its scope, and each
of these channels is stopped by a cancel of its own: a write, a
transfer, a file tree, a read, a command, a terminal's output, a
frontend request, an API request, and a stream of notifications."""

_BARE = {"cancel": _CANCEL, "filetree": _FILETREE, "memory_usage": _MEMORY_USAGE, "disk_usage": _DISK_USAGE}


def encode(frame: Frame) -> bytes:
    """One byte of tag, then the variant's own bytes: JSON, a connection
    id's four bytes, a stdin's id and bytes, a cancelled channel's
    number, or nothing."""
    if isinstance(frame, str):
        return tagged(_BARE[frame])
    if isinstance(frame, Read):
        return tagged(_READ, read_request.encode(frame.read))
    if isinstance(frame, Write):
        return tagged(_WRITE, write_path_request.encode(frame.write))
    if isinstance(frame, Transfer):
        return tagged(_TRANSFER, transfer_request.encode(frame.transfer))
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
    if isinstance(frame, Exec):
        return tagged(_EXEC, exec_request.encode(frame.exec))
    if isinstance(frame, TerminalOpen):
        return tagged(_TERMINAL_OPEN, terminal_open_request.encode(frame.terminal_open))
    if isinstance(frame, TerminalAttach):
        return tagged(_TERMINAL_ATTACH, json(frame.terminal_attach))
    if isinstance(frame, TerminalStdin):
        return tagged(_TERMINAL_STDIN, terminal_session.encode_stdin(frame.terminal_stdin))
    if isinstance(frame, TerminalResize):
        return tagged(_TERMINAL_RESIZE, json(frame.terminal_resize))
    if isinstance(frame, TerminalClose):
        return tagged(_TERMINAL_CLOSE, json(frame.terminal_close))
    if isinstance(frame, Frontend):
        return tagged(_FRONTEND, json(frame.frontend))
    if isinstance(frame, McpCloseSession):
        return tagged(_MCP_CLOSE_SESSION, mcp_session.encode(frame.mcp_close_session, mcp_session.CLOSE_SESSION))
    if isinstance(frame, Authorizer):
        return tagged(_AUTHORIZER, authorizer_request.encode(frame.authorizer))
    if isinstance(frame, Api):
        return tagged(_API, json(frame.api))
    if isinstance(frame, FiletreeCancel):
        return wire_cancel.channel_cancel(_FILETREE_CANCEL, frame.filetree_cancel)
    if isinstance(frame, ReadCancel):
        return wire_cancel.channel_cancel(_READ_CANCEL, frame.read_cancel)
    if isinstance(frame, ExecCancel):
        return wire_cancel.channel_cancel(_EXEC_CANCEL, frame.exec_cancel)
    if isinstance(frame, TerminalDetach):
        return wire_cancel.channel_cancel(_TERMINAL_DETACH, frame.terminal_detach)
    if isinstance(frame, FrontendCancel):
        return wire_cancel.channel_cancel(_FRONTEND_CANCEL, frame.frontend_cancel)
    if isinstance(frame, ApiCancel):
        return wire_cancel.channel_cancel(_API_CANCEL, frame.api_cancel)
    if isinstance(frame, McpNotificationsCancel):
        return wire_cancel.channel_cancel(_MCP_NOTIFICATIONS_CANCEL, frame.mcp_notifications_cancel)
    if isinstance(frame, WriteCancel):
        return wire_cancel.channel_cancel(_WRITE_CANCEL, frame.write_cancel)
    return wire_cancel.channel_cancel(_TRANSFER_CANCEL, frame.transfer_cancel)


def _cancelled(data: bytes) -> int:
    """A channel cancel's number; one too short to hold it is the `body`
    error."""
    channel = wire_cancel.channel_of(data)
    if channel is None:
        raise DecodeError("body")
    return channel


def decode(data: bytes) -> Frame:
    """The frame out of its payload: an empty one, a tag that is none of
    these, or a body that does not read is the `DecodeError`."""
    tag, rest = split_tag(data)
    try:
        return _decode(tag, rest, data)
    except DecodeError:
        raise
    except Exception as cause:
        raise DecodeError("body") from cause


def _decode(tag: int, rest: bytes, data: bytes) -> Frame:
    if tag == _CANCEL:
        return "cancel"
    if tag == _FILETREE:
        return "filetree"
    if tag == _READ:
        return Read(read=read_request.decode(rest))
    if tag == _WRITE:
        return Write(write=write_path_request.decode(rest))
    if tag == _TRANSFER:
        return Transfer(transfer=transfer_request.decode(rest))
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
    if tag == _EXEC:
        return Exec(exec=exec_request.decode(rest))
    if tag == _TERMINAL_OPEN:
        return TerminalOpen(terminal_open=terminal_open_request.decode(rest))
    if tag == _TERMINAL_ATTACH:
        return TerminalAttach(terminal_attach=value_of(terminal_session.Id, rest))
    if tag == _TERMINAL_STDIN:
        return TerminalStdin(terminal_stdin=terminal_session.decode_stdin(rest))
    if tag == _TERMINAL_RESIZE:
        return TerminalResize(terminal_resize=value_of(terminal_session.Resize, rest))
    if tag == _TERMINAL_CLOSE:
        return TerminalClose(terminal_close=value_of(terminal_session.Id, rest))
    if tag == _FRONTEND:
        return Frontend(frontend=value_of(frontend_request.Request, rest))
    if tag == _MCP_CLOSE_SESSION:
        return McpCloseSession(mcp_close_session=mcp_session.decode(rest, mcp_session.CLOSE_SESSION))
    if tag == _API:
        return Api(api=value_of(api_request.Request, rest))
    if tag == _FILETREE_CANCEL:
        return FiletreeCancel(filetree_cancel=_cancelled(data))
    if tag == _READ_CANCEL:
        return ReadCancel(read_cancel=_cancelled(data))
    if tag == _EXEC_CANCEL:
        return ExecCancel(exec_cancel=_cancelled(data))
    if tag == _TERMINAL_DETACH:
        return TerminalDetach(terminal_detach=_cancelled(data))
    if tag == _FRONTEND_CANCEL:
        return FrontendCancel(frontend_cancel=_cancelled(data))
    if tag == _API_CANCEL:
        return ApiCancel(api_cancel=_cancelled(data))
    if tag == _MCP_NOTIFICATIONS_CANCEL:
        return McpNotificationsCancel(mcp_notifications_cancel=_cancelled(data))
    if tag == _WRITE_CANCEL:
        return WriteCancel(write_cancel=_cancelled(data))
    if tag == _TRANSFER_CANCEL:
        return TransferCancel(transfer_cancel=_cancelled(data))
    if tag == _MEMORY_USAGE:
        return "memory_usage"
    if tag == _DISK_USAGE:
        return "disk_usage"
    if tag == _AUTHORIZER:
        return Authorizer(authorizer=authorizer_request.decode(rest))
    raise DecodeError("unexpected_tag", tag)
