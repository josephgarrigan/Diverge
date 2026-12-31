"""What a server's response frame carries for an agent container
begin."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.provider.endpoints.containers.agents.run.server.response import AgenticLoopChunk
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, over, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "Chunk", "BEGUN", "CHUNK", "ACTIVE", "INACTIVE", "TOO_LARGE", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `1`.

    A second begin on a connection that had one, or arguments the
    container refused, in the container's server's own words: a value the
    image will not take. It is the one variant that ends the scope rather
    than adding to it. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


class Chunk(Strict):
    """One chunk of the agent's conversation. Tag `2`.

    After `"begun"`, zero or more, for as long as the connection lives, each
    as the agent's server streamed it (the proxy sets nothing under its
    `_meta`; the civilization that keeps it does, see `shared.mcp`); never
    before `"begun"`, never outside an `"active"` and its `"inactive"`, and
    never after a finish. See `AgenticLoopChunk` for what one is."""

    chunk: AgenticLoopChunk


Frame = Literal["begun", "active", "inactive", "too_large"] | ErrorVariant | Chunk
"""A begin's answer: that the connection has begun, then the agent's
conversation for as long as the connection lives, each loop of it
bracketed by the proxy's own word that it began and that it ended; or a
failure.

A payload leads with one byte saying which (`0` `"begun"`, `1`
`ErrorVariant`, `2` `Chunk`, `3` `"active"`, `4` `"inactive"`) and the
rest is that variant's own JSON, or nothing: a begun and the two bare
words carry nothing after the byte. `"begun"` is the connection begun,
the container holding its arguments for its life: it arrives once, when
the container's server has taken them, and a channel on this scope is
opened only after it.

| the scope | means |
|-----------|-------|
| a begun, then quiet, and stays open | the container holds its arguments, and no loop has run |
| a begun, an active, then chunks, and stays open | a loop is running, and the agent is speaking |
| ...an active, chunks, an inactive, and stays open | that loop ran and ended; the agent is quiet until the next message |
| an error, then a finish | it has not begun: this connection had already begun, or the arguments were refused |
| a finish, with no error | the proxy is ending |

# The conversation is this stream

What the agent says arrives here, chunk by chunk, in the order the
agent's server streams them, and the server carries each one on to the
caller as the run scope's own chunk. Nothing opens a loop: an enqueue
with no loop running starts one on its message, and one while a loop
runs joins the queue.

# The proxy marks the loop, and only the proxy can

A loop is one `POST /run` on the agent's server: it begins when that
call answers `2xx`, and it ends when the event stream of that answer
ends, however it ends. The proxy makes the call, so the proxy is the one
party that knows both moments, and it says them here as `"active"`
(tag `3`, sent by the proxy, never relayed from the program) before the
loop's first chunk and `"inactive"` (tag `4`: the stream ended, cleanly
or by dying; a loop that failed said so in a fatal notification chunk
before this) after its last. The program's stream is chunks and only
chunks, every one of them a `Chunk` here, so nothing a program writes is
read as either word. Between an `"inactive"` and the next `"active"` the
agent says nothing; quiet between an `"active"` and its `"inactive"` is
an agent still working.

The asks the container makes, and the family's other exchanges, are
channels, not this stream. It carries no readiness signal beyond
`"begun"`: the proxy is here, the arguments are held, and channels may be
opened.

`"too_large"` (tag `5`, nothing after it): in the place of `"begun"`, the
error there was to answer with is over `MAX_VALUE_SIZE`, and it has not
begun: the finish follows. After `"begun"`, one chunk is, and is not sent:
the conversation goes on. One sent over the limit all the same is read as
this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

BEGUN = 0
"""Tag for `"begun"`. Public, so the proxy writes the one byte that is
the whole frame."""
_ERROR = 1
CHUNK = 2
"""Tag for `Chunk`. Public, so a relay that carries a chunk's JSON
without reading it can frame it."""
ACTIVE = 3
"""Tag for `"active"`. Public, so the proxy writes the one byte that is
the whole frame."""
INACTIVE = 4
"""Tag for `"inactive"`. Public, so the proxy writes the one byte that is
the whole frame."""
TOO_LARGE = 5
"""Tag for `"too_large"`. Public, so the proxy writes the one byte that is
the whole frame."""


def encode(frame: Frame) -> bytes:
    """A tag, and that variant's own JSON, or the tag alone."""
    if frame == "too_large":
        return tagged(TOO_LARGE)
    if frame == "begun":
        return tagged(BEGUN)
    if frame == "active":
        return tagged(ACTIVE)
    if frame == "inactive":
        return tagged(INACTIVE)
    if isinstance(frame, ErrorVariant):
        return tagged(_ERROR, shared_error.encode(frame.error))
    return tagged(CHUNK, json(frame.chunk))


def decode(data: bytes) -> Frame:
    """A frame out of its payload: a tag none of the six is
    `unexpected_tag`, what a proxy newer than its server produces, which
    is the case the tag exists to make survivable."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == BEGUN:
        return "begun"
    if tag == _ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == CHUNK:
        return Chunk(chunk=value_of(_CHUNK, rest))
    if tag == ACTIVE:
        return "active"
    if tag == INACTIVE:
        return "inactive"
    if tag == TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)


_CHUNK: TypeAdapter[AgenticLoopChunk] = TypeAdapter(AgenticLoopChunk)
