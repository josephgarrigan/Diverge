"""What a server's response frame carries for an untag."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    The tags are as they were. See `shared.error.Error` for why it says
    so little."""

    error: shared_error.Error


Frame = Literal["untagged", "not_found", "forbidden"] | ErrorVariant
"""An untag's answer: the tags are off the template, no template has the
id, or a failure.

An untag is one question and one reply, so there is exactly one of these
per scope, before the finish that ends it. A payload leads with one byte
saying which — `0` for `untagged`, `1` for `not_found`, `2` for
`forbidden`, `3` for `error` — and only the error carries anything after
it.

# One answer, one failure

`not_found` is an ANSWER: the civilization looked, and no template of the
caller's has the id, and nothing is retried — the caller has the wrong
id. An `error` is the absence of an answer: the civilization could not change
the template's tags, for whatever reason it knows, and the tags are as
they were.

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

- `"untagged"`: The tags are off the template. Tag `0`.
- `"not_found"`: No template of the caller's has the id; nothing
  changed. Tag `1`.
- `"forbidden"`: The account the request is served for holds no grant
  allowing it; nothing changed. Tag `2`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

UNTAGGED = 0
"""Tag for `untagged`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
FORBIDDEN = 2
"""Tag for `forbidden`."""
ERROR = 3
"""Tag for `error`."""

_BARE = {"untagged": UNTAGGED, "not_found": NOT_FOUND, "forbidden": FORBIDDEN}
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
    if tag == UNTAGGED:
        return "untagged"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
