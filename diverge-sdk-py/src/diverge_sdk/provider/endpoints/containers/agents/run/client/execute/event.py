"""One thing the agent's main stream says: a chunk, or the proxy's word
that a loop began or ended."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, TypeAlias

from ...server.response.chunk import AgenticLoopChunk

__all__ = ["Event", "ChunkEvent"]


@dataclass(frozen=True, slots=True)
class ChunkEvent:
    """One chunk of the agent's conversation, within a loop: the Rust's
    `Event::Chunk`."""

    chunk: AgenticLoopChunk


Event: TypeAlias = ChunkEvent | Literal["active", "inactive", "too_large"]
"""What a reader of an agent's conversation gets, one at a time: the
four things the main stream carries after its opening, as the response
`Frame` carries them: a chunk the agent produced (`ChunkEvent`), or the
proxy's own `"active"` before a loop's first chunk and `"inactive"` after
its last, or `"too_large"` in the place of a chunk that was not sent.

`"active"`: a loop began, the agent's server took the message and is
working; every chunk until the matching `"inactive"` is this loop's.
`"inactive"`: a loop ended, however it ended; the agent is quiet until
the next message. `"too_large"`: one chunk over `MAX_VALUE_SIZE`, which
was not sent; the conversation goes on.

One type for both layers: the provider reads it off the proxy's begin
stream, and the caller reads it off the run's, so a relay between the two
is a match with four arms and no translation."""
