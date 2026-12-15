"""What a server's response frame carries for an edit."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .tool_failure import ToolFailure

__all__ = ["Frame", "FRAME", "ErrorVariant", "Partly", "PartlyEdited", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `5`: nothing changed. See `shared.error.Error`
    for why it says so little."""

    error: shared_error.Error


class Partly(Model):
    """What follows the `partly_edited` tag, as JSON: `{"failed":[...]}`."""

    failed: list[ToolFailure]
    """The changes to the agent's `tools` that were not made, in the
    order they were tried."""


class PartlyEdited(Strict):
    """The agent is as the request states but for the tools named here,
    each as it was: at least one, and each with why. Tag `6`, then
    `{"failed":[...]}`. See `ToolFailure`."""

    partly_edited: Partly


Frame = Literal["edited", "not_found", "active", "in_use", "forbidden"] | ErrorVariant | PartlyEdited
"""An edit's answer: the agent is as the request states, no agent is the one
named, the agent is active, the name is another's, forbidden, or a
failure.

One question and one reply, so there is exactly one of these per scope,
before the finish that ends it. A payload leads with one byte saying
which (`0` edited, `1` not_found, `2` active, `3` in_use, `4` forbidden,
`5` error, `6` partly_edited) and only the last two carry anything after
it.

`not_found`, `active` and `in_use` are ANSWERS: the daemon looked, and
no agent of the caller's is the one named, or one is and its container is
running while the result differs in anything but FUSE mounts added, or
the name requested is another's, and in each case nothing changed and
nothing is retried. An `error` is the absence of an answer: the daemon
could not make the change, and the agent is as it was. The request is
applied whole or not at all, but for its changes to the agent's `tools`.

# Each tool stands alone

A patch may add tools and take tools, and each such change is made or
not by itself. The rules:

1. **Everything else first, whole.** What the patch changes besides
   `tools` is judged and made as one: where it is refused (any of the
   answers above) nothing of the request is made, its tools included.
2. **Then each tool, in turn**: every entry taken, then every entry
   added or replaced. One that is refused, or fails, is left as it was
   and named in the answer; the rest are made, and stay made.
3. **`edited` says every one was made**; `partly_edited` says which were
   not, and why, and that the rest of the request was.

`forbidden` is an answer every endpoint has (see `daemon.grant`). As
JSON: `"edited"`, `"not_found"`, `"active"`, `"in_use"`, `"forbidden"`,
`{"error":...}`, `{"partly_edited":{"failed":[...]}}`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

EDITED = 0
NOT_FOUND = 1
ACTIVE = 2
IN_USE = 3
FORBIDDEN = 4
ERROR = 5
PARTLY_EDITED = 6


def encode(frame: Frame) -> bytes:
    """A tag, and, for the error and the failed tools alone, that
    variant's own JSON."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if isinstance(frame, PartlyEdited):
        return tagged(PARTLY_EDITED, json(frame.partly_edited))
    if frame == "edited":
        return tagged(EDITED)
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "active":
        return tagged(ACTIVE)
    if frame == "in_use":
        return tagged(IN_USE)
    if frame == "forbidden":
        return tagged(FORBIDDEN)
    raise ValueError(f"not a frame: {frame!r}")


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then, for the error and the
    failed tools, their JSON."""
    tag, rest = split_tag(data)
    if tag == EDITED:
        return "edited"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == ACTIVE:
        return "active"
    if tag == IN_USE:
        return "in_use"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == PARTLY_EDITED:
        return PartlyEdited(partly_edited=parse(Partly, rest))
    raise DecodeError("unexpected_tag", tag)
