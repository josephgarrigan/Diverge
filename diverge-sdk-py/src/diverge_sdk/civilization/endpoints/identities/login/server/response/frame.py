"""What a server's response frame carries for identities login."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.identity import Identity
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .pending import Pending

__all__ = ["Frame", "FRAME", "PendingVariant", "SignedIn", "OtherSubject", "ErrorVariant", "PENDING", "SIGNED_IN", "HELD", "DENIED", "EXPIRED", "OTHER_SUBJECT", "FORBIDDEN", "ERROR", "encode", "decode"]


class PendingVariant(Strict):
    """The login begun: what a person needs to approve it. Tag `0`,
    once, first."""

    pending: Pending


class SignedIn(Strict):
    """Approved as the identity named, and written to the civilization's database,
    replacing one already there. Tag `1`."""

    signed_in: Identity


class OtherSubject(Strict):
    """Approved as another identity, the one carried; nothing was
    written. Tag `5`."""

    other_subject: Identity


class ErrorVariant(Strict):
    """A failure: the issuer could not be reached, refused, or the
    identity could not be written. Tag `7`.

    See `shared.error.Error`
    for why it says so little."""

    error: shared_error.Error


Frame = PendingVariant | SignedIn | Literal["held", "denied", "expired", "forbidden"] | OtherSubject | ErrorVariant
"""A login's answers: the code a person approves, then how the login
ended; or why it did not begin.

A device login begun is exactly one `Pending`, then
exactly one of `SignedIn`,
`Denied`, `Expired`,
`OtherSubject` or `Error`, then
the finish. A login refused is exactly one of
`Held`, `Forbidden` or
`Error`, then the finish. A payload leads with one
byte saying which - `0` to `7`, in the order of the variants - and
the rest is that variant's own JSON, or nothing for a bare one. No
answer carries a token.

# A finish with nothing after `Pending`

The client cancelled, or its connection ended, before the person
decided: the login ended, and nothing was written.

# Forbidden

`Forbidden` is an answer every endpoint has: the
account the request is served for - the connection's - or the tool
the request came from holds no grant allowing what the request
asks, and nothing changed. Nothing is retried. See
`grant`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"pending":...}`, `{"signed_in":...}` -
and a bare variant the string alone - `"denied"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_PENDING: TypeAdapter[Pending] = TypeAdapter(Pending)
_SIGNED_IN: TypeAdapter[Identity] = TypeAdapter(Identity)
_OTHER_SUBJECT: TypeAdapter[Identity] = TypeAdapter(Identity)

PENDING = 0
"""Tag for `pending`."""
SIGNED_IN = 1
"""Tag for `signed_in`."""
HELD = 2
"""Tag for `held`."""
DENIED = 3
"""Tag for `denied`."""
EXPIRED = 4
"""Tag for `expired`."""
OTHER_SUBJECT = 5
"""Tag for `other_subject`."""
FORBIDDEN = 6
"""Tag for `forbidden`."""
ERROR = 7
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, PendingVariant):
        return tagged(PENDING, json(frame.pending, _PENDING))
    if isinstance(frame, SignedIn):
        return tagged(SIGNED_IN, json(frame.signed_in, _SIGNED_IN))
    if isinstance(frame, OtherSubject):
        return tagged(OTHER_SUBJECT, json(frame.other_subject, _OTHER_SUBJECT))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"held": HELD, "denied": DENIED, "expired": EXPIRED, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == PENDING:
        return PendingVariant(pending=parse(_PENDING, rest))
    if tag == SIGNED_IN:
        return SignedIn(signed_in=parse(_SIGNED_IN, rest))
    if tag == HELD:
        return "held"
    if tag == DENIED:
        return "denied"
    if tag == EXPIRED:
        return "expired"
    if tag == OTHER_SUBJECT:
        return OtherSubject(other_subject=parse(_OTHER_SUBJECT, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
