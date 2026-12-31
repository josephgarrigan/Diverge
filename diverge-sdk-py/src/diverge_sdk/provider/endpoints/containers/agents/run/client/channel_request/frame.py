"""What a client's channel request frame carries for an agent container
run."""

from __future__ import annotations

from typing import Annotated, Any, Literal

from pydantic import BeforeValidator, Field, PlainSerializer, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.civilization.request import civilization as civilization_req
from diverge_sdk.shared.containers.enqueue.request import request as enqueue_req
from diverge_sdk.shared.containers.exec.request import request as exec_req
from diverge_sdk.shared.containers.postgres.request import postgres as postgres_req
from diverge_sdk.shared.containers.read.request import request as read_req
from diverge_sdk.shared.containers.terminal import open as terminal_open
from diverge_sdk.shared.containers.terminal import session
from diverge_sdk.shared.containers.transfer.request import request as transfer_req
from diverge_sdk.shared.containers.write_path.request import request as write_path_req
from diverge_sdk.wire import cancel
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = [
    "Frame",
    "FRAME",
    "Read",
    "Write",
    "Transfer",
    "Postgres",
    "Enqueue",
    "Exec",
    "TerminalOpen",
    "TerminalAttach",
    "TerminalStdinBody",
    "TerminalStdin",
    "TerminalResize",
    "TerminalClose",
    "Civilization",
    "FiletreeCancel",
    "ReadCancel",
    "ExecCancel",
    "TerminalDetach",
    "WriteCancel",
    "TransferCancel",
    "CANCELS",
    "encode",
    "decode",
]

U32 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]


def _octets(value: Any) -> Any:
    """A list of byte values, as serde writes a `Vec<u8>`, read back as
    bytes; anything else as it is."""
    if isinstance(value, list):
        return bytes(value)  # type: ignore[arg-type]
    return value


Octets = Annotated[bytes, BeforeValidator(_octets), PlainSerializer(list, when_used="json")]
"""Bytes whose JSON form is serde's for a `Vec<u8>`: an array of
numbers."""


class Read(Strict):
    """One file, read out of the container. Tag `2`.

    See `shared.containers.read` for why this is one file and never a
    directory."""

    read: read_req.Request


class Write(Strict):
    """One file, written into the container. Tag `3`.

    Carries no content. The provider answers by opening a channel of its
    own asking for it: see `shared.containers.write_path` for why it
    travels that direction, and `shared.containers.write_bytes` for what
    comes back."""

    write: write_path_req.Request


class Transfer(Strict):
    """One file, copied into another container. Tag `4`.

    The other container by its id, and the caller must be running it.
    The provider reads the file out of this container and writes it into
    that one on its own connections to the two proxies, and nothing of
    the file comes back here: one answer does. See
    `shared.containers.transfer` for the rule."""

    transfer: transfer_req.Request


class Postgres(Strict):
    """The caller's half of a database connection. Tag `5`.

    Opened once the caller has taken the provider's half, quoting the
    same connection; what comes back is everything the container wrote.
    See `shared.containers.postgres` for the pair."""

    postgres: postgres_req.Postgres


class Enqueue(Strict):
    """A batch of messages for the agent, in order. Tag `7`.

    The one way into it: a batch with no loop running starts one, on its
    messages, and a batch while one runs joins its queue. Answered once,
    by an `enqueue.response.Frame` naming the batch's fate whenever that
    is known, and then the finish. What the agent says in reply is the
    scope's main stream. See `shared.containers.enqueue`."""

    enqueue: enqueue_req.Request


class Exec(Strict):
    """Run one command in the container, its output streamed: the
    provider opens an exec scope on the proxy and relays the stream, as
    `shared.containers.exec` states it. Tag `11`. The channel's cancel,
    `ExecCancel`, kills the command."""

    exec: exec_req.Request


class TerminalOpen(Strict):
    """Start a terminal the provider holds, answered by its id (see
    `shared.containers.terminal.session`). Tag `12`."""

    terminal_open: terminal_open.Open


class TerminalAttach(Strict):
    """Stream a held terminal's output: its scrollback, then live.
    Tag `13`."""

    terminal_attach: session.Id


class TerminalStdinBody(Strict):
    """What `TerminalStdin` carries: the terminal, and what is written.
    The Rust's struct variant's members; on the wire, the id as a `u32`
    big-endian, then the bytes."""

    id: U32
    """The terminal."""
    bytes: Octets
    """What is written."""


class TerminalStdin(Strict):
    """Write bytes to a held terminal's stdin. Tag `14`."""

    terminal_stdin: TerminalStdinBody


class TerminalResize(Strict):
    """Set a held terminal's size. Tag `15`."""

    terminal_resize: session.Resize


class TerminalClose(Strict):
    """Kill a held terminal's shell. Tag `16`."""

    terminal_close: session.Id


class Civilization(Strict):
    """A civilization connection the container's program opened, by the id the
    provider announced: this end's half of it. Tag `18`.

    What comes back on it is everything the PROGRAM sends, as
    `shared.containers.civilization.client.Frame`s; its finish is the
    program's socket ended. See `shared.containers.civilization` for the
    pair."""

    civilization: civilization_req.Civilization


class FiletreeCancel(Strict):
    """Stop a file tree. Tag `19`.

    Carries the number of the channel it stops, as this end chose it
    when it opened that channel with `"filetree"`: a `u32`, big-endian.
    It is that channel's cancel, as `wire.cancel` states one:

    1. It needs no room, and never waits.
    2. The provider acts on it where it arrives: it sends nothing more
       on the channel named but its finish, and answers this one with a
       bare finish.
    3. A cancel that names a channel already finished, or one never
       opened, is answered with its finish and changes nothing.
    4. A client that lets go of that channel's answer before its finish
       sends it by itself."""

    filetree_cancel: U32


class ReadCancel(Strict):
    """Stop a read. Tag `20`. The channel's cancel for `Read`, as
    `FiletreeCancel` is for a file tree."""

    read_cancel: U32


class ExecCancel(Strict):
    """Stop a command: it is killed, as its process group. Tag `21`. The
    channel's cancel for `Exec`, as `FiletreeCancel` is for a file
    tree."""

    exec_cancel: U32


class TerminalDetach(Strict):
    """Stop following a terminal's output: the session, and its shell,
    live on, to be attached to again or closed by `TerminalClose`. Tag
    `22`. The channel's cancel for `TerminalOpen` or `TerminalAttach`, as
    `FiletreeCancel` is for a file tree."""

    terminal_detach: U32


class WriteCancel(Strict):
    """Stop a write: the content is asked for no further, and the file
    is as it was. Tag `23`. The channel's cancel for `Write`, as
    `FiletreeCancel` is for a file tree."""

    write_cancel: U32


class TransferCancel(Strict):
    """Stop a transfer: the file is read and written no further, and the
    destination is as it was. Tag `24`. The channel's cancel for
    `Transfer`, as `FiletreeCancel` is for a file tree."""

    transfer_cancel: U32


Frame = (
    Literal["cancel"]
    | Literal["filetree"]
    | Read
    | Write
    | Transfer
    | Postgres
    | Enqueue
    | Exec
    | TerminalOpen
    | TerminalAttach
    | TerminalStdin
    | TerminalResize
    | TerminalClose
    | Civilization
    | FiletreeCancel
    | ReadCancel
    | ExecCancel
    | TerminalDetach
    | WriteCancel
    | TransferCancel
    | Literal["memory_usage"]
    | Literal["disk_usage"]
)
"""What a caller asks a provider for while an agent container runs.

A payload leads with one byte saying which, and the rest is that
variant's own bytes.

| tag | asks for |
|-----|----------|
| `0` | `"cancel"`: the run cancelled, the container stopped |
| `1` | `"filetree"`: the container's filesystem, watched |
| `2` | `Read` |
| `3` | `Write` |
| `4` | `Transfer` |
| `5` | `Postgres` |
| `6` | unused |
| `7` | `Enqueue` |
| `8` | unused |
| `9` | unused |
| `10` | unused |
| `11` | `Exec` |
| `12` | `TerminalOpen` |
| `13` | `TerminalAttach` |
| `14` | `TerminalStdin` |
| `15` | `TerminalResize` |
| `16` | `TerminalClose` |
| `17` | unused |
| `18` | `Civilization` |
| `19` | `FiletreeCancel` |
| `20` | `ReadCancel` |
| `21` | `ExecCancel` |
| `22` | `TerminalDetach` |
| `23` | `WriteCancel` |
| `24` | `TransferCancel` |
| `25` | `"memory_usage"` |
| `26` | `"disk_usage"` |

`"cancel"` is the scope's cancel, as `wire.cancel` states one: it needs
no room, and is acted on where it arrives. Its channel is answered with
a bare finish, and then comes the end of the SCOPE, after which nothing
bearing this scope follows on any channel. The scope IS the container's
life, so dropping the connection stops it too; the difference is that a
provider cannot tell a deliberate exit from a network that stopped
answering, and this is unambiguous and immediate.

`"filetree"` carries nothing, and the provider answers with a snapshot
and then every change, for as long as the channel lives. See
`shared.filetree`.

`"memory_usage"` asks how much memory the container is using, and
`"disk_usage"` how much of its own writable layer it has written. No
body: each is answered with exactly one `usage.response.Frame` (the
count in bytes, `unsupported` where the provider does not hold that
capability out, or its error) and the channel's finish. Neither has a
cancel: each is one answer, and soon. See `shared.containers.usage`.

The first seven tags are the same in every container scope (the seventh unused
in each, where an image's document was once asked for and is now read on the
image's own scope) in the same order, so a reader of one is a reader of all;
what follows is this family's own exchange, and last this end's half of a
civilization connection, which a tool container's scope has under a tag of its
own. Tag `9` is unused: it once carried a mount made while the container ran,
and it is never given to another request. Tag `10` is unused: it once carried a
feed of values to the program, and it is never given to another request. Tag
`17` is unused: it once carried a request to a frontend of the program's, which
an agent container has none of, and it is never given to another request. All of
them but the first reach INTO the container, which is the thing a caller cannot
dial: it runs on the provider. That is the whole reason these channels open
outward from the client rather than the other way. What comes OUT of the agent
(its
conversation) is no channel: it rides the scope's own main stream."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_CANCEL = 0
_FILETREE = 1
_READ = 2
_WRITE = 3
_TRANSFER = 4
_POSTGRES = 5
_ENQUEUE = 7
_EXEC = 11
_TERMINAL_OPEN = 12
_TERMINAL_ATTACH = 13
_TERMINAL_STDIN = 14
_TERMINAL_RESIZE = 15
_TERMINAL_CLOSE = 16
_CIVILIZATION = 18
_FILETREE_CANCEL = 19
_READ_CANCEL = 20
_EXEC_CANCEL = 21
_TERMINAL_DETACH = 22
_WRITE_CANCEL = 23
_TRANSFER_CANCEL = 24
_MEMORY_USAGE = 25
_DISK_USAGE = 26

CANCELS = cancel.scope(_CANCEL).with_channels(
    (
        (_WRITE, _WRITE_CANCEL),
        (_TRANSFER, _TRANSFER_CANCEL),
        (_FILETREE, _FILETREE_CANCEL),
        (_READ, _READ_CANCEL),
        (_EXEC, _EXEC_CANCEL),
        (_TERMINAL_OPEN, _TERMINAL_DETACH),
        (_TERMINAL_ATTACH, _TERMINAL_DETACH),
    )
)
"""What the request says of cancels: `"cancel"` ends its scope, and
each of these channels is stopped by a cancel of its own: a write, a
transfer, a file tree, a read, a command, and a terminal's output,
opened or attached."""

_BARE: dict[str, int] = {
    "cancel": _CANCEL,
    "filetree": _FILETREE,
    "memory_usage": _MEMORY_USAGE,
    "disk_usage": _DISK_USAGE,
}


def encode(frame: Frame) -> bytes:
    """One byte of tag, then the variant's own bytes: JSON, a connection
    id's four bytes, a stdin's id and bytes, a cancelled channel's
    number, or nothing."""
    if isinstance(frame, str):
        return tagged(_BARE[frame])
    if isinstance(frame, Read):
        return tagged(_READ, read_req.encode(frame.read))
    if isinstance(frame, Write):
        return tagged(_WRITE, write_path_req.encode(frame.write))
    if isinstance(frame, Transfer):
        return tagged(_TRANSFER, transfer_req.encode(frame.transfer))
    if isinstance(frame, Postgres):
        return tagged(_POSTGRES, postgres_req.encode(frame.postgres))
    if isinstance(frame, Enqueue):
        return tagged(_ENQUEUE, enqueue_req.encode(frame.enqueue))
    if isinstance(frame, Exec):
        return tagged(_EXEC, exec_req.encode(frame.exec))
    if isinstance(frame, TerminalOpen):
        return tagged(_TERMINAL_OPEN, terminal_open.encode(frame.terminal_open))
    if isinstance(frame, TerminalAttach):
        return tagged(_TERMINAL_ATTACH, json(frame.terminal_attach))
    if isinstance(frame, TerminalStdin):
        stdin = session.Stdin(id=frame.terminal_stdin.id, bytes=frame.terminal_stdin.bytes)
        return tagged(_TERMINAL_STDIN, session.encode_stdin(stdin))
    if isinstance(frame, TerminalResize):
        return tagged(_TERMINAL_RESIZE, json(frame.terminal_resize))
    if isinstance(frame, TerminalClose):
        return tagged(_TERMINAL_CLOSE, json(frame.terminal_close))
    if isinstance(frame, Civilization):
        return tagged(_CIVILIZATION, civilization_req.encode(frame.civilization))
    if isinstance(frame, FiletreeCancel):
        return cancel.channel_cancel(_FILETREE_CANCEL, frame.filetree_cancel)
    if isinstance(frame, ReadCancel):
        return cancel.channel_cancel(_READ_CANCEL, frame.read_cancel)
    if isinstance(frame, ExecCancel):
        return cancel.channel_cancel(_EXEC_CANCEL, frame.exec_cancel)
    if isinstance(frame, TerminalDetach):
        return cancel.channel_cancel(_TERMINAL_DETACH, frame.terminal_detach)
    if isinstance(frame, WriteCancel):
        return cancel.channel_cancel(_WRITE_CANCEL, frame.write_cancel)
    return cancel.channel_cancel(_TRANSFER_CANCEL, frame.transfer_cancel)


def _cancelled(data: bytes) -> int:
    """A channel cancel's number; one too short to hold it is the `body`
    error."""
    channel = cancel.channel_of(data)
    if channel is None:
        raise DecodeError("body")
    return channel


def decode(data: bytes) -> Frame:
    """The frame out of its payload; a tag that names no variant is the
    `unexpected_tag` error, a body that will not read the `body` error
    or the body's own."""
    tag, rest = split_tag(data)
    if tag == _CANCEL:
        return "cancel"
    if tag == _FILETREE:
        return "filetree"
    if tag == _READ:
        return Read(read=read_req.decode(rest))
    if tag == _WRITE:
        return Write(write=write_path_req.decode(rest))
    if tag == _TRANSFER:
        return Transfer(transfer=transfer_req.decode(rest))
    if tag == _POSTGRES:
        return Postgres(postgres=postgres_req.decode(rest))
    if tag == _ENQUEUE:
        return Enqueue(enqueue=enqueue_req.decode(rest))
    if tag == _EXEC:
        return Exec(exec=exec_req.decode(rest))
    if tag == _TERMINAL_OPEN:
        return TerminalOpen(terminal_open=terminal_open.decode(rest))
    if tag == _TERMINAL_ATTACH:
        return TerminalAttach(terminal_attach=value_of(session.Id, rest))
    if tag == _TERMINAL_STDIN:
        stdin = session.decode_stdin(rest)
        return TerminalStdin(terminal_stdin=TerminalStdinBody(id=stdin.id, bytes=stdin.bytes))
    if tag == _TERMINAL_RESIZE:
        return TerminalResize(terminal_resize=value_of(session.Resize, rest))
    if tag == _TERMINAL_CLOSE:
        return TerminalClose(terminal_close=value_of(session.Id, rest))
    if tag == _CIVILIZATION:
        return Civilization(civilization=civilization_req.decode(rest))
    if tag == _FILETREE_CANCEL:
        return FiletreeCancel(filetree_cancel=_cancelled(data))
    if tag == _READ_CANCEL:
        return ReadCancel(read_cancel=_cancelled(data))
    if tag == _EXEC_CANCEL:
        return ExecCancel(exec_cancel=_cancelled(data))
    if tag == _TERMINAL_DETACH:
        return TerminalDetach(terminal_detach=_cancelled(data))
    if tag == _WRITE_CANCEL:
        return WriteCancel(write_cancel=_cancelled(data))
    if tag == _TRANSFER_CANCEL:
        return TransferCancel(transfer_cancel=_cancelled(data))
    if tag == _MEMORY_USAGE:
        return "memory_usage"
    if tag == _DISK_USAGE:
        return "disk_usage"
    raise DecodeError("unexpected_tag", tag)
