"""What a server's response frame carries for accounts delete."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error

from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "DELETED", "NOT_FOUND", "FORBIDDEN", "ADMINISTRATOR", "ERROR", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    Nothing changed. See
    `shared.error.Error` for why it
    says so little."""

    error: shared_error.Error


Frame = Literal["deleted", "not_found", "forbidden", "administrator"] | ErrorVariant
"""A delete's answer: the account is gone, no account is the one named,
forbidden, or a failure.

A delete is one question and one reply, so there is exactly one of
these per scope, before the finish that ends it. A payload leads
with one byte saying which - `0` for `Deleted`, `1`
for `NotFound`, `2` for
`Forbidden`, `3` for `Error` - and
only the error carries anything after it.

# Answers, and one failure

`NotFound` is an ANSWER: the civilization looked, and no
account is the one named; nothing changed and nothing is retried. An
`Error` is the absence of an answer: the civilization could
not delete it, for whatever reason it knows.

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



DELETED = 0
"""Tag for `deleted`."""
NOT_FOUND = 1
"""Tag for `not_found`."""
FORBIDDEN = 2
"""Tag for `forbidden`."""
ADMINISTRATOR = 4
"""Tag for `administrator`."""
ERROR = 3
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"deleted": DELETED, "not_found": NOT_FOUND, "forbidden": FORBIDDEN, "administrator": ADMINISTRATOR}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == DELETED:
        return "deleted"
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ADMINISTRATOR:
        return "administrator"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
