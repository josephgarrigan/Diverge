"""What a server's response frame carries for a templates delete."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `4`.

    The template is as it was. See `shared.error.Error` for why it says
    so little."""

    error: shared_error.Error


Frame = Literal["deleted", "not_found", "in_use", "forbidden"] | ErrorVariant
"""A delete's answer: the template is deleted, no template has the id, a
tool is made from it, or a failure.

A delete is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which — `0` for `deleted`, `1` for `not_found`, `2` for `in_use`,
`3` for `forbidden`, `4` for `error` — and only the error carries
anything after it.

# Three answers, one failure

`not_found` and `in_use` are ANSWERS: the civilization looked, and either no
template of the caller's has the id, or one does and a tool is made
from it, and in either case nothing was deleted and nothing is retried —
the caller has the wrong id, or asks again once nothing has a tool of
the template. An `error` is the absence of an answer: the civilization could
not delete the template, for whatever reason it knows, and the template
is as it was.

# Forbidden

`forbidden` is an answer every endpoint has: the account the request is
served for — the connection's — or the tool the request came from holds
no grant allowing what the request asks over what it names, and nothing
changed. Where the answer is a stream it comes as an error does: exactly
one, with nothing before it, then the finish. Nothing is retried. See
`grant`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload — `{"found":…}`, `{"error":…}` — and a bare
variant the string alone — `"not_found"`. The wire is the tag byte and
the payload, never this.

The bare answers:

- `"deleted"`: The template is deleted. Tag `0`.
- `"not_found"`: No template of the caller's has the id; nothing was
  deleted. Tag `1`.
- `"in_use"`: A tool is made from the template, and it was left as it
  is; nothing was deleted. Tag `2`.
- `"forbidden"`: The account the request is served for holds no grant
  allowing it; nothing changed. Tag `3`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

DELETED = 0
"""Tag for `deleted`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
IN_USE = 2
"""Tag for `in_use`."""
FORBIDDEN = 3
"""Tag for `forbidden`."""
ERROR = 4
"""Tag for `error`."""

_BARE = {"deleted": DELETED, "not_found": NOT_FOUND, "in_use": IN_USE, "forbidden": FORBIDDEN}
"""The tag of each bare answer."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(_BARE[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == IN_USE:
        return "in_use"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
