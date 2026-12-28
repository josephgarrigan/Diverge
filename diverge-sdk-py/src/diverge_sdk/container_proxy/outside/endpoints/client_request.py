"""Every request the server can open a scope with."""

from __future__ import annotations

from collections.abc import Callable
from diverge_sdk._model import Strict
from diverge_sdk.wire import cancel as wire_cancel

from .agents.begin.client.request import frame as agents_begin
from .api.client.channel_request import frame as api_channel
from .api.client.request import frame as api
from .exec.client.channel_request import frame as exec_channel
from .exec.client.request import frame as exec_
from .filesystem.read.client.channel_request import frame as read_channel
from .filesystem.read.client.request import frame as read
from .filesystem.tree.client.channel_request import frame as tree_channel
from .filesystem.tree.client.request import frame as tree
from .filesystem.write.client.channel_request import frame as write_channel
from .filesystem.write.client.request import frame as write
from .frontend.client.channel_request import frame as frontend_channel
from .frontend.client.request import frame as frontend
from .terminal.client.channel_request import frame as terminal_channel
from .terminal.client.request import frame as terminal
from .tools.begin.client.channel_request import frame as tools_channel
from .tools.begin.client.request import frame as tools_begin

__all__ = [
    "ClientRequest",
    "AgentsBegin",
    "ToolsBegin",
    "FilesystemTree",
    "FilesystemRead",
    "FilesystemWrite",
    "Exec",
    "Terminal",
    "Frontend",
    "Api",
    "Invalid",
    "encode",
    "decode",
    "cancels",
]


class AgentsBegin(Strict):
    """Tag `0`. Begin the server's work on an agent container."""

    agents_begin: agents_begin.Frame


class ToolsBegin(Strict):
    """Tag `1`. Begin the server's work on a tool container."""

    tools_begin: tools_begin.Frame


class FilesystemTree(Strict):
    """Tag `3`. Watch the container's tree."""

    filesystem_tree: tree.Frame


class FilesystemRead(Strict):
    """Tag `4`. Read one file out of the container."""

    filesystem_read: read.Frame


class FilesystemWrite(Strict):
    """Tag `5`. Write one file into the container."""

    filesystem_write: write.Frame


class Exec(Strict):
    """Tag `7`. Run one command in the container, its output streamed."""

    exec: exec_.Frame


class Terminal(Strict):
    """Tag `8`. An interactive shell in the container, on a terminal."""

    terminal: terminal.Frame


class Frontend(Strict):
    """Tag `9`. One HTTP request to the program's frontend."""

    frontend: frontend.Frame


class Api(Strict):
    """Tag `10`. One HTTP request to the program's API."""

    api: api.Frame


class Invalid(Strict):
    """Something this version cannot read, kept as it arrived.

    No tag of its own. It is not a request the server sends: it is what a
    request BECOMES when the proxy cannot make one of the others out of
    it, so it carries the payload verbatim and encodes back to exactly
    those bytes.

    It is answered, not dropped: the proxy finishes the scope over it,
    with nothing in front. Eleven scopes have eleven error vocabularies,
    and an invalid request names none of them, where a finish with
    nothing before it is already what the wire means by a request that
    could not be served. A server that sent something wrong learns so,
    in the scope it opened, and its other work carries on.

    It carries no reason: the proxy has the bytes and can ask the
    specific request to decode them, which answers precisely. Storing a
    reason here would mean this type choosing which of nine error vocabularies to speak, and choosing wrong for eight of them."""

    invalid: bytes


ClientRequest = (
    AgentsBegin
    | ToolsBegin
    | FilesystemTree
    | FilesystemRead
    | FilesystemWrite
    | Exec
    | Terminal
    | Frontend
    | Api
    | Invalid
)
"""The payload of a client `Request` frame: one variant per scope, in tag
order, plus `Invalid`. This is the only place the tag values meet: each
request states its own in its own module, and nothing else can see all
of them at once, so this is what the table in `outside.endpoints` is a
table OF.

# Decoding cannot fail

A payload this does not understand (an unknown tag, a body that will not
parse, no bytes at all) becomes `Invalid` rather than a failure, so the
proxy always has a request to answer and a malformed one is a scope like
any other. The alternative was refusing to decode, which would leave the
proxy holding bytes it could not name and no scope to complain in; the
only thing left would be closing the connection, which is the
container's whole life over one bad frame."""


def encode(request: ClientRequest) -> bytes:
    """The request's own payload, its tag first; `Invalid` its bytes as
    they arrived. Every request is JSON after its tag, and fails as JSON
    does."""
    if isinstance(request, AgentsBegin):
        return agents_begin.encode(request.agents_begin)
    if isinstance(request, ToolsBegin):
        return tools_begin.encode(request.tools_begin)
    if isinstance(request, FilesystemTree):
        return tree.encode(request.filesystem_tree)
    if isinstance(request, FilesystemRead):
        return read.encode(request.filesystem_read)
    if isinstance(request, FilesystemWrite):
        return write.encode(request.filesystem_write)
    if isinstance(request, Exec):
        return exec_.encode(request.exec)
    if isinstance(request, Terminal):
        return terminal.encode(request.terminal)
    if isinstance(request, Frontend):
        return frontend.encode(request.frontend)
    if isinstance(request, Api):
        return api.encode(request.api)
    return request.invalid


_DECODERS: dict[int, Callable[[bytes], ClientRequest]] = {
    0: lambda data: AgentsBegin(agents_begin=agents_begin.decode(data)),
    1: lambda data: ToolsBegin(tools_begin=tools_begin.decode(data)),
    3: lambda data: FilesystemTree(filesystem_tree=tree.decode(data)),
    4: lambda data: FilesystemRead(filesystem_read=read.decode(data)),
    5: lambda data: FilesystemWrite(filesystem_write=write.decode(data)),
    7: lambda data: Exec(exec=exec_.decode(data)),
    8: lambda data: Terminal(terminal=terminal.decode(data)),
    9: lambda data: Frontend(frontend=frontend.decode(data)),
    10: lambda data: Api(api=api.decode(data)),
}
"""Each request's decoder, by its tag."""


def decode(data: bytes) -> ClientRequest:
    """Dispatch on the tag, and fall back to `Invalid` rather than
    refusing. Each request is handed the WHOLE payload, tag included,
    because each checks its own tag: this reads the byte to choose a
    decoder and does not strip it."""
    if not data:
        return Invalid(invalid=data)
    decoder = _DECODERS.get(data[0])
    if decoder is None:
        return Invalid(invalid=data)
    try:
        return decoder(data)
    except Exception:
        return Invalid(invalid=data)


_CANCELS: dict[int, wire_cancel.Cancels] = {
    1: tools_channel.CANCELS,
    3: tree_channel.CANCELS,
    4: read_channel.CANCELS,
    5: write_channel.CANCELS,
    7: exec_channel.CANCELS,
    8: terminal_channel.CANCELS,
    9: frontend_channel.CANCELS,
    10: api_channel.CANCELS,
}


def cancels(payload: bytes) -> wire_cancel.Cancels:
    """What each request says of cancels, by its payload: the table a
    connection carrying a container proxy's requests is opened with, at
    either end (`wire.server.session.Session` and
    `wire.client.socket_handle.SocketHandle.open`). See `wire.cancel`.

    The rules:

    1. A request is known by the tag its payload leads with, the one
       `ClientRequest` is decoded by; nothing else of it is read.
    2. A request that has a `client.channel_request` says so itself, in
       the `CANCELS` beside its frame, and this names it.
    3. Every other request (one that answers once, an unknown tag, an
       empty payload) has nothing that is cancelled."""
    if not payload:
        return wire_cancel.NONE
    return _CANCELS.get(payload[0], wire_cancel.NONE)
