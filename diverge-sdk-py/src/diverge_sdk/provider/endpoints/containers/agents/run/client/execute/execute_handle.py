"""A running agent container, and everything a caller can do with it."""

from __future__ import annotations

from diverge_sdk.shared.containers.enqueue.request import request as enqueue_request
from diverge_sdk.shared.containers.enqueue.response import frame as enqueue_response
from diverge_sdk.shared.containers.exec.request import request as exec_request
from diverge_sdk.shared.containers.read.request import request as read_request
from diverge_sdk.shared.containers.terminal import output as terminal_output
from diverge_sdk.shared.containers.terminal import session
from diverge_sdk.shared.containers.terminal.open import Open
from diverge_sdk.shared.containers.transfer.request import request as transfer_request
from diverge_sdk.shared.containers.usage.response import frame as usage_response
from diverge_sdk.shared.containers.write_path.request import request as write_path_request
from diverge_sdk.shared import error as shared_error

from .....client.answered import Enqueue, TerminalDone, TerminalOpened, TerminalOutput, Usage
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

__all__ = ["ExecuteHandle"]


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

    Every channel a caller may open into an agent container is a method here:
    the tree watched, a file read or written, the queue's one verb, and the
    cancel. What the agent says is not: it is the `ExecuteStream` `execute`
    handed back beside this. Each opens its own channel, so several may be in
    flight at once. Every holder of one handle shares the scope, and `wait`
    reports the same end to all.

    # Letting go of it does nothing; letting go of the run's stream cancels

    A handle is a way in: forgetting it sends nothing. What holds the run
    is its `ExecuteStream`: closed before the run's finish, it sends the
    run's cancel, which stops the container (see `wire.cancel`). So
    ending a run is `cancel`, closing its stream, or the connection
    going. A channel's stream (a file tree, a read, a command, a
    terminal's output) closed before its finish sends that channel's own
    cancel, and the run goes on."""

    __slots__ = ("_scoped",)

    def __init__(self, scoped: Scoped) -> None:
        self._scoped = scoped

    @property
    def scope(self) -> int:
        """The scope's number, as this end minted it."""
        return self._scoped.scope

    async def wait(self) -> None:
        """The run's end: returns when the scope finishes as it should (a
        cancel, or the container's own end) and raises the `WaitError` it
        ended with otherwise, the provider's error among them. Answers the
        same way every time after.

        It reads nothing: the main stream is the conversation, and the
        `ExecuteStream` `execute` handed back is its reader. This waits for
        that reader to reach the end, so that no chunk is lost to a caller
        who only wanted to know the run is over; a caller that wants the
        end and not the conversation drains the chunks."""
        await self._scoped.ended()

    async def cancel(self) -> None:
        """Cancel the run: stop the container. The channel this opens is
        answered with a bare finish; what follows is the scope's own
        finish, on `wait`."""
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
        frame = channel_request.TerminalStdin(terminal_stdin=channel_request.TerminalStdinBody(id=id, bytes=bytes))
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

    async def write(self, path: list[str], content: Content) -> None:
        """Write one file into the container, whole, from `content`'s
        pieces; returns when it is at the path. A piece that raises ends
        the content with an error the provider sees, and the provider's
        own answer is what comes back. Cancelled before its answer, the
        write is let go of: see `Scoped.write`."""

        def encode(write_id: int) -> bytes:
            return _payload(channel_request.Write(write=write_path_request.Request(write_id=write_id, path=path)))

        await self._scoped.write(encode, content, WritePath)

    async def transfer(self, path: list[str], id: str, destination: list[str]) -> None:
        """Copy one file out of this container into the container under
        `id`, at `destination`, without the bytes passing through here;
        returns when it is at the destination. The caller must be running,
        or connected to, both containers, or the provider refuses."""
        frame = channel_request.Transfer(
            transfer=transfer_request.Request(path=path, id=id, destination=destination)
        )
        await self._scoped.unary(_asking(frame), Transfer)

    async def enqueue(self, request: enqueue_request.Request) -> enqueue_response.Frame:
        """A batch of messages for the agent, in order (starting a loop when
        none runs, queued when one does) answered with its fate, every
        message's alike, whenever that is known, which may be long after
        the ask; nothing times it out. What the agent says arrives on the
        scope's main stream. The order is the batch's, and a caller that
        sends the next only once this is answered has its messages taken
        in the order it sent them: see `enqueue.request.Request`.

        The request is whole: its `index` among the scope's enqueues, and
        its item: a batch of chat messages, which the lines above are
        about, or one structured decision, which starts a run of its own
        or joins an open one a decision started, and waits for any other
        run to end."""
        return await self._scoped.unary(_asking(channel_request.Enqueue(enqueue=request)), Enqueue)

    def __repr__(self) -> str:
        return f"ExecuteHandle({self._scoped!r})"
