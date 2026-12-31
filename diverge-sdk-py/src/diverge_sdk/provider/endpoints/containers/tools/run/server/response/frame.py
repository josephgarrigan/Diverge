"""What a server's response frame carries for a tool container run."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, over, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from .id import Id

__all__ = [
    "Frame",
    "FRAME",
    "IdVariant",
    "ErrorVariant",
    "ACTIVE",
    "INACTIVE",
    "encode",
    "decode",
]


class IdVariant(Strict):
    """The container's id, and its MCP server's name. Tag `0`. Arrives
    once, whenever the provider has it: after the container's program
    registered, since the name is read then. See `Id`."""

    id: Id


class ErrorVariant(Strict):
    """A failure. Tag `6`.

    The container is not running and will not be: the image would not
    pull, the container would not start, whatever the provider knows. It
    is the one variant that ends the scope rather than adding to it. See
    `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = (
    IdVariant
    | ErrorVariant
    | Literal["active", "inactive", "unsupported", "proof_failed", "too_large"]
)
"""A run's answer: the container's id, then the proxy's word whenever
the container goes active and inactive, for as long as the scope lives,
 a refusal, or a failure.

A payload leads with one byte saying which (`0` id, `6` error, `7` active, `8`
inactive, `9` unsupported, `10` proof failed, `11` too large; `1` through `5`
are unused) and the rest is that variant's own JSON, or nothing: the five bare
words carry nothing after the byte.

- `"active"` (tag `7`): an exchange is in flight where none was. The
  proxy's word that the container is serving until the matching
  `"inactive"`. After the id, never twice without an `"inactive"`
  between.
- `"inactive"` (tag `8`): the last exchange in flight has been
  answered: the container is idle. Never without an `"active"` before
  it.
- `"unsupported"` (tag `9`): the run was refused, the provider runs no
  containers (see `containers` of the provider's `Capabilities`). The
  first and only response of its scope; the finish follows.
- `"proof_failed"` (tag `10`): the run was refused: the provider took
  the image from the caller, and the caller did not prove that it holds
  it (the nonce check of `shared.containers.oci.prove` failed: a proof
  that differs from the provider's own, the empty finish, or a malformed
  answer). The first and only response of its scope; the finish
  follows, and the provider removed what the attempt brought in.

| the scope | means |
|-----------|-------|
| an id, then quiet, and stays open | the container is running, and no exchange has been in flight |
| an id, an active, and stays open | the container is running and serving: one or more MCP exchanges are in flight |
| ...an active, an inactive, and stays open | the last in flight has been answered; the container is idle until the next |
| unsupported, then a finish | it never started: the provider runs no containers |
| proof failed, then a finish | it never started: the caller supplied the image and did not prove it holds it |
| an error, then a finish | it never came up, or it is gone |
| a finish, with no error | the run is over: a cancel, or the container's own end |

The proxy marks the activity, and only the proxy can. An exchange is
one of the four MCP calls a caller opens into the container
(`tools/list`, `resources/list`, `tools/call`, `resources/read`);
notifications are no exchange. The proxy counts them in flight and the
provider relays `"active"` when the count goes from none to one and
`"inactive"` when it goes from one to none. Everything else a caller
reads from the container is a channel it opens. The id says that the
container's program answered its registration and that its MCP server
answered the proxy's one `server/discover` or, failing that, its one
`initialize`, since the name is read from that answer, and it says no
more: a provider knows when a CONTAINER has started, and not
what the thing inside it does after. The channels find out, one exchange
at a time.

`"too_large"` (tag `11`, nothing after it): what the program registered
with, or the error it gave, is over `MAX_VALUE_SIZE`, and the run failed:
the finish follows. One sent over the limit all the same is read as this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_ID = 0
_ERROR = 6

ACTIVE = 7
"""Tag for `"active"`. Public, so a relay writes the one byte that is
the whole frame."""

INACTIVE = 8
"""Tag for `"inactive"`. Public, so a relay writes the one byte that is
the whole frame."""

_UNSUPPORTED = 9
_PROOF_FAILED = 10

_TOO_LARGE = 11

_BARE = {"active": ACTIVE, "inactive": INACTIVE, "unsupported": _UNSUPPORTED, "proof_failed": _PROOF_FAILED, "too_large": _TOO_LARGE}


def encode(frame: Frame) -> bytes:
    """The tag, then the variant's JSON; the bare words are the tag
    alone."""
    if isinstance(frame, str):
        return tagged(_BARE[frame])
    if isinstance(frame, IdVariant):
        return tagged(_ID, json(frame.id))
    return tagged(_ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Frame:
    """The frame out of its payload, each variant parsed by its model: an
    empty one, a tag that is none of its variants', or a body that does not
    parse is the `DecodeError`."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == _ID:
        return IdVariant(id=value_of(Id, rest))
    if tag == _ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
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
