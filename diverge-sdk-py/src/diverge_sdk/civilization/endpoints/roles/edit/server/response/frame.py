"""What a server's response frame carries for roles edit."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error

from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "EDITED", "NOT_FOUND", "FORBIDDEN", "ERROR", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    Nothing changed. See
    `shared.error.Error` for why it
    says so little."""

    error: shared_error.Error


Frame = Literal["edited", "not_found", "forbidden"] | ErrorVariant
"""An edit's answer: the role is as the request states, no role has the
name, forbidden, or a failure.

An edit is one question and one reply, so there is exactly one of
these per scope, before the finish that ends it. A payload leads
with one byte saying which - `0` for `Edited`, `1`
for `NotFound`, `2` for
`Forbidden`, `3` for `Error` - and
only the error carries anything after it.

# Answers, and one failure

`NotFound` is an ANSWER: the civilization looked, and no
role has the name, and nothing changed and nothing is retried. An
`Error` is the absence of an answer: the civilization could
not make the change, for whatever reason it knows, and the role is
as it was. The request is applied whole or not at all.

# Forbidden

`Forbidden` is an answer every endpoint has: the
account the request is served for - the connection's - or the tool
the request came from holds no grant allowing
what the request asks over what it names, and nothing changed. Where
the answer is a stream it comes as an error does: exactly one, with
nothing before it, then the finish. Nothing is retried. See
`grant`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"found":...}`, `{"error":...}` - and
a bare variant the string alone - `"not_found"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)



EDITED = 0
"""Tag for `edited`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
FORBIDDEN = 2
"""Tag for `forbidden`."""
ERROR = 3
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"edited": EDITED, "not_found": NOT_FOUND, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == EDITED:
        return "edited"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
