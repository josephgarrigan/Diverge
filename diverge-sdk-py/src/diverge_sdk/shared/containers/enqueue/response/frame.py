"""The answer to an enqueue: the batch's fate."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, over, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """The agent refused the batch, or no run could start on it. Tag
    `2`. The one way a batch is lost, in the agent's server's own words,
    in the protocol's one error shape. A loop that merely ends with the
    batch waiting does not give this; the batch starts the next."""

    error: shared_error.Error


Frame = Literal["delivered", "too_large"] | ErrorVariant
"""One frame, then the finish: what became of the enqueued batch,
every message in it alike. A payload leads with one byte saying which
(`0` delivered, `2` error; `1` is retired); only the error carries
anything after it. The fate is data-free deliberately: the fate IS the
answer.

`delivered`: the agent's program has every message of the batch (the
loop it started took it, or the loop in flight's program accepted it
onto its own queue). WHERE it landed is visible in the scope's main
stream.

The channel stays open until there is a fate. Nothing times it out,
and every enqueued batch gets exactly one of these eventually.

`"too_large"` (tag `3`, nothing after it): the agent refused the batch, and
the error it gave is over `MAX_VALUE_SIZE` and is not sent. The batch is
lost, as with an error. One sent over the limit all the same is read as
this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

DELIVERED = 0
ERROR = 2
TOO_LARGE = 3
"""Tag for `"too_large"`."""


def encode(frame: Frame) -> bytes:
    """A tag, and, for the error alone, that variant's own JSON."""
    if frame == "too_large":
        return tagged(TOO_LARGE)
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(DELIVERED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == DELIVERED:
        return "delivered"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
