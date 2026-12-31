"""What a server's response frame carries for an agent container run."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.response import (
    Id,
)
from diverge_sdk.wire.decode import DecodeError, over, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from .chunk import AGENTIC_LOOP_CHUNK, AgenticLoopChunk

__all__ = [
    "Frame",
    "FRAME",
    "IdVariant",
    "ErrorVariant",
    "Chunk",
    "CHUNK",
    "ACTIVE",
    "INACTIVE",
    "encode",
    "decode",
]


class IdVariant(Strict):
    """The container's id. Tag `0`. Arrives once, whenever the provider
    has it. See `Id`."""

    id: Id


class ErrorVariant(Strict):
    """A failure. Tag `6`.

    The container is not running and will not be: the image would not
    pull, the container would not start, whatever the provider knows. It
    is the one variant that ends the scope rather than adding to it. See
    `shared.error.Error` for why it says so little. This is not a
    `NotificationChunk` with `is_fatal` set: that is part of the agent's
    OUTPUT, a loop saying it is over and why, and the scope goes on."""

    error: shared_error.Error


class Chunk(Strict):
    """One chunk of the agent's conversation. Tag `7`.

    After the id, zero or more, for as long as the scope lives, in the
    order the agent produced them and exactly as the proxy sent them;
    never before the id, never outside an `"active"` and its
    `"inactive"`, and never after a finish. See `AgenticLoopChunk` for
    what one is."""

    chunk: AgenticLoopChunk


Frame = (
    IdVariant
    | ErrorVariant
    | Chunk
    | Literal["active"]
    | Literal["inactive"]
    | Literal["unsupported"]
    | Literal["proof_failed"]
    | Literal["too_large"]
)
"""A run's answer: the container's id, then the agent's conversation for
as long as the scope lives, each loop of it bracketed by the proxy's own
word that it began and that it ended;  a refusal, or a failure.

A payload leads with one byte saying which (`0` id, `6` error, `7` chunk, `8`
active, `9` inactive, `10` unsupported, `11` proof failed, `12` too large; `1` through
`5` are unused) and the rest is that variant's own JSON, or nothing: the five
bare words carry nothing after the byte.

| the scope | means |
|-----------|-------|
| an id, then quiet, and stays open | the container is running, and no loop has run |
| an id, an active, then chunks, and stays open | a loop is running, and the agent is speaking |
| ...an active, chunks, an inactive, and stays open | that loop ran and ended; the agent is quiet until the next message |
| unsupported, then a finish | it never started: the provider runs no containers |
| proof failed, then a finish | it never started: the caller supplied the image and did not prove it holds it |
| an error, then a finish | it never came up, or it is gone |
| a finish, with no error | the run is over: a cancel, or the container's own end |

`"active"` (tag `8`, nothing after it) is the proxy's word that the
agent's server took a message and is working: every chunk until the
matching `"inactive"` is this loop's; never twice without an
`"inactive"` between. `"inactive"` (tag `9`) is the proxy's word that
the loop's stream ended, cleanly or by dying; a loop that failed said
so in a fatal notification chunk before this. `"unsupported"` (tag
`10`) refuses the run: the provider runs no containers. `"proof_failed"`
(tag `11`) refuses it: the provider took the image from the caller, and
the caller did not prove that it holds it; nothing was run, and the
provider removed what the attempt brought in.

The conversation is this stream: nothing opens a loop; an `enqueue`
with no loop running starts one on its message, an enqueue while one
runs joins the queue, and either way what the agent says arrives here,
chunk by chunk, in order, as the proxy sent it. The proxy marks the
loop, and only the proxy can: it makes the agent server's `POST /run`,
so it is the one party that knows both moments. Between an `"inactive"`
and the next `"active"` the agent says nothing; quiet between an
`"active"` and its `"inactive"` is an agent still working.

The tag is not decoration: `AgenticLoopChunk` is untagged and tells its
own variants apart by a `type` constant inside each one, while an
`Error` is an arbitrary JSON value, including, legitimately, an object
with a `type` member. The byte in front is what keeps a provider's
error text from being read as a chunk, and what keeps `"active"` and
`"inactive"` the proxy's alone.

`"too_large"` (tag `12`, nothing after it): in the place of the id, the
error there was to answer with is over `MAX_VALUE_SIZE`, and the run failed:
the finish follows. After the id, one chunk is, and is not sent: the
conversation goes on. One sent over the limit all the same is read as this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_ID = 0
_ERROR = 6

CHUNK = 7
"""Tag of `Chunk`. Public, so a relay that carries a chunk's JSON
without reading it can frame it."""

ACTIVE = 8
"""Tag of `"active"`. Public, so a relay writes the one byte that is the
whole frame."""

INACTIVE = 9
"""Tag of `"inactive"`. Public, so a relay writes the one byte that is
the whole frame."""

_UNSUPPORTED = 10
_PROOF_FAILED = 11

_TOO_LARGE = 12

_BARE: dict[str, int] = {
    "active": ACTIVE,
    "inactive": INACTIVE,
    "unsupported": _UNSUPPORTED,
    "proof_failed": _PROOF_FAILED,
    "too_large": _TOO_LARGE,
}


def encode(frame: Frame) -> bytes:
    """The tag, then the variant's JSON, or the tag alone for the five
    bare words."""
    if isinstance(frame, str):
        return tagged(_BARE[frame])
    if isinstance(frame, IdVariant):
        return tagged(_ID, json(frame.id))
    if isinstance(frame, ErrorVariant):
        return tagged(_ERROR, shared_error.encode(frame.error))
    return tagged(CHUNK, json(frame.chunk, AGENTIC_LOOP_CHUNK))


def decode(data: bytes) -> Frame:
    """The frame out of its payload, each variant's JSON parsed by its
    model; a tag that names no variant is the `unexpected_tag` error."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == _ID:
        return IdVariant(id=value_of(Id, rest))
    if tag == _ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == CHUNK:
        return Chunk(chunk=value_of(AGENTIC_LOOP_CHUNK, rest))
    if tag == ACTIVE:
        return "active"
    if tag == INACTIVE:
        return "inactive"
    if tag == _UNSUPPORTED:
        return "unsupported"
    if tag == _PROOF_FAILED:
        return "proof_failed"
    if tag == _TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
