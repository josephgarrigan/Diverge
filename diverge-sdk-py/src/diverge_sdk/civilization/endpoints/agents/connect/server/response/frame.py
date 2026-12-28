"""What a server's response frame carries for an agents connect."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure: the civilization could not connect the agent, a container
    that would not start among the reasons. Tag `3`. See
    `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Literal["connected", "not_found", "forbidden"] | ErrorVariant
"""An agents connect's answer: connected, no agent is the one named,
forbidden, or a failure.

`connected` is first and once, and the scope stays open after it for
the channels; the finish follows the disconnect, the client's connection
ending, or the agent's container ending. Or the scope is exactly one
`not_found`, `forbidden` or `error`, then the finish. A payload leads
with one byte saying which (`0` connected, `1` not_found, `2`
forbidden, `3` error) and the error carries JSON after it.

`connected` says that the agent is the one named, that the grants reach
it, and that its container is up (started for the connect if it was
down, with every tool the agent is served) and held up by the scope from
here until the scope ends. A container that will not start is the
`error`, in the place of `connected`. The scope makes the agent neither
active nor busy. `not_found` is an ANSWER: the civilization looked, and no
agent of the caller's is the one named. `forbidden` is an answer every
endpoint has: see `civilization.grant`. As JSON: `"connected"`,
`"not_found"`, `{"error":...}`; the wire is the tag byte and the
payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CONNECTED = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3

_BARE: dict[str, int] = {"connected": CONNECTED, "not_found": NOT_FOUND, "forbidden": FORBIDDEN}


def encode(frame: Frame) -> bytes:
    """A tag, then the error's JSON, if it is one."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the error's JSON where
    the tag promised one."""
    tag, rest = split_tag(data)
    if tag == CONNECTED:
        return "connected"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
