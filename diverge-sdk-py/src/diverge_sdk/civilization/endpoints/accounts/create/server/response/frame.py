"""What a server's response frame carries for accounts create."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error

from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ErrorVariant", "CREATED", "EXISTS", "NO_ROLE", "FORBIDDEN", "ERROR", "encode", "decode"]


class ErrorVariant(Strict):
    """A failure. Tag `4`.

    See `shared.error.Error` for
    why it says so little."""

    error: shared_error.Error


Frame = Literal["created", "exists", "no_role", "forbidden"] | ErrorVariant
"""A create's answer: the account exists, one with its identity exists
already, no such role, forbidden, or a failure.

A create is one question and one reply, so there is exactly one of
these per scope, before the finish that ends it. A payload leads
with one byte saying which - `0` for `Created`, `1`
for `Exists`, `2` for `NoRole`, `3`
for `Forbidden`, `4` for `Error` -
and the rest is that variant's own JSON: nothing for the bare
answers, the error for the last.

# Answers, and one failure

`Exists` and `NoRole` are ANSWERS:
the civilization looked, and the name or the identity is an account's
already, or a role named is none it has, and in either case nothing
was created and nothing is retried. An `Error` is the
absence of an answer: the civilization could not create the account, for
whatever reason it knows.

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



CREATED = 0
"""Tag for `created`."""
EXISTS = 1
"""Tag for `exists`."""
NO_ROLE = 2
"""Tag for `no_role`."""
FORBIDDEN = 3
"""Tag for `forbidden`."""
ERROR = 4
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"created": CREATED, "exists": EXISTS, "no_role": NO_ROLE, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == CREATED:
        return "created"
    if tag == EXISTS:
        return "exists"
    if tag == NO_ROLE:
        return "no_role"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
