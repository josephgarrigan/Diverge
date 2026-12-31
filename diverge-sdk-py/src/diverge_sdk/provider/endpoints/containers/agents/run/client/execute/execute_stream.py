"""The agent's conversation, off the run's main stream."""

from __future__ import annotations

from collections.abc import AsyncIterator

from .....client.scoped import Decoded, DecodedError, DecodedItem, Scoped, WaitError
from ...server.response import frame as response
from .event import ChunkEvent, Event

__all__ = ["ExecuteStream"]


def _decode(payload: bytes) -> Decoded[Event]:
    """One main-stream frame as the run's response frame: a chunk and the
    two words are items, the provider's error is the end, and the id or
    the refusal (unauthorized after the first response) is read past."""
    frame = response.decode(payload)
    if isinstance(frame, response.Chunk):
        return DecodedItem[Event](ChunkEvent(frame.chunk))
    if frame == "active":
        return DecodedItem[Event]("active")
    if frame == "inactive":
        return DecodedItem[Event]("inactive")
    if isinstance(frame, response.ErrorVariant):
        return DecodedError(frame.error)
    return "skip"


class ExecuteStream:
    """Everything the run's main stream says after the id, for as long as
    the run lives: every chunk the agent produces, and the proxy's word
    before a loop's first chunk and after its last, each one `Event`, as
    the response `Frame` carries them.

    Zero or more events, in the order the provider relayed them; then
    either the end (the finish, the run over as it should) or exactly one
    `WaitError` and the end. Every error is terminal, and it is the same
    ending `ExecuteHandle.wait` reports. Quiet between an `"active"` and
    its `"inactive"` is an agent working, and quiet after an `"inactive"`
    is an agent with nothing to say until the next message.

    # This is the main stream's reader

    Nothing else reads the run's main stream. A run whose conversation
    nobody reads stalls its sender, and its end is never heard: `wait`
    waits for this. A caller that wants the end and not the conversation
    drains this to the end.

    # Letting go of it

    `close`, or leaving an `async for` before the run's finish, sends the
    run's cancel, which stops the container: the Rust's drop. A stream
    read to its end sends nothing."""

    __slots__ = ("_scoped", "_done")

    def __init__(self, scoped: Scoped) -> None:
        self._scoped = scoped
        self._done = False

    async def recv(self) -> Event | None:
        """The next event, or `None` at the run's end; the `WaitError`
        that ended it otherwise, after which this yields nothing."""
        if self._done:
            return None
        try:
            event = await self._scoped.read(_decode)
        except WaitError:
            self._done = True
            raise
        if event is None:
            self._done = True
        return event

    def close(self) -> None:
        """Let go of the run: where it has not finished, its cancel is
        sent, which stops the container."""
        self._done = True
        self._scoped.let_go()

    def __aiter__(self) -> AsyncIterator[Event]:
        return self._iterate()

    async def _iterate(self) -> AsyncIterator[Event]:
        """Reading to the end; leaving the loop early closes it."""
        try:
            while True:
                event = await self.recv()
                if event is None:
                    return
                yield event
        finally:
            self.close()

    def __repr__(self) -> str:
        return "ExecuteStream"
