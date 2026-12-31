"""What a server's response frame carries for a tool container begin."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, over, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from .registered import Registered

__all__ = ["Frame", "FRAME", "Begun", "ErrorVariant", "ACTIVE", "INACTIVE", "encode", "decode"]


class Begun(Strict):
    """The connection has begun, the container holds its arguments for its
    life, and this is the name its server gives itself. Tag `0`.

    Arrives once, when the container's server has taken the arguments,
    answered its registration and named itself: as JSON, a `Registered`.
    A channel on this scope is opened only after it."""

    begun: Registered


class ErrorVariant(Strict):
    """A failure. Tag `1`. A second begin on a connection that had one,
    arguments the container refused, in the container's server's own
    words: a value the image will not take; or a server that gives itself
    no name, or one with nothing left of it once folded: see
    `Registered`. It is the one variant that ends the scope rather than
    adding to it."""

    error: shared_error.Error


Frame = Begun | ErrorVariant | Literal["active", "inactive", "too_large"]
"""A begin's answer: that the connection has begun, then the proxy's word
whenever the container goes active and inactive, for as long as the
connection lives; or a failure.

A payload leads with one byte saying which (`0` `Begun`, `1`
`ErrorVariant`, `2` `"active"`, `3` `"inactive"`) and the rest is that
variant's own JSON, or nothing: the two bare words carry nothing after
the byte.

| the scope | means |
|-----------|-------|
| a begun, then quiet, and stays open | the connection has begun, its server has named itself, and no exchange has been in flight |
| a begun, an active, and stays open | one or more MCP exchanges are in flight: the container is serving |
| ...an active, an inactive, and stays open | the last in flight has been answered; the container is idle until the next |
| an error, then a finish | it has not begun: this connection had already begun, the arguments were refused, or its server gave itself no name |
| a finish, with no error | the proxy is ending |

# The proxy marks the activity, and only the proxy can

An exchange is one of the four MCP calls the server opens into the
container: `tools/list`, `resources/list`, `tools/call`,
`resources/read`; notifications are no exchange. The proxy counts them
in flight: the count going from none to one is `"active"`, sent before
that exchange is delivered, never twice without an `"inactive"` between;
and the count going from one to none is `"inactive"`, sent after the
last is answered, never without an `"active"` before it. Nothing the
program says is read as either word.

Everything else the server reads from the container (the family's own
exchange, the asks the container makes) is a channel, not this stream.
It carries no readiness signal beyond `Begun`: the proxy is here, the
arguments are held, and channels may be opened.

`"too_large"` (tag `4`, nothing after it): what the program registered with,
or the error it gave, is over `MAX_VALUE_SIZE`, and it has not begun: the
finish follows. One sent over the limit all the same is read as this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_BEGUN = 0
_ERROR = 1
ACTIVE = 2
"""Tag for `"active"`. Public, so the proxy writes the one byte that is
the whole frame."""
INACTIVE = 3
"""Tag for `"inactive"`. Public, so the proxy writes the one byte that is
the whole frame."""
_TOO_LARGE = 4


def encode(frame: Frame) -> bytes:
    """A tag, and that variant's own JSON, or the tag alone."""
    if frame == "too_large":
        return tagged(_TOO_LARGE)
    if frame == "active":
        return tagged(ACTIVE)
    if frame == "inactive":
        return tagged(INACTIVE)
    if isinstance(frame, Begun):
        return tagged(_BEGUN, json(frame.begun))
    return tagged(_ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Frame:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == _BEGUN:
        return Begun(begun=value_of(Registered, rest))
    if tag == _ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == ACTIVE:
        return "active"
    if tag == INACTIVE:
        return "inactive"
    if tag == _TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
