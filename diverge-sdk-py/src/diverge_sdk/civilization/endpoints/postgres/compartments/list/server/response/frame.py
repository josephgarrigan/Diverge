"""What a server's response frame carries for a list."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.listing import change as listing
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .listed import Listed

__all__ = ["Frame", "FRAME", "AddedVariant", "ChangedVariant", "RemovedVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode", "change", "from_change"]


class AddedVariant(Strict):
    """One compartment that matches, listed now and not before. Tag `0`."""

    added: Listed


class ChangedVariant(Strict):
    """One compartment listed already, as it is now, differing from what was
    last sent. Tag `1`."""

    changed: Listed


class RemovedVariant(Strict):
    """One compartment listed already, matching no more: as it was last sent.
    Tag `2`."""

    removed: Listed


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `6`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `7`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `5`.

    Nothing changed. See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = AddedVariant | ChangedVariant | RemovedVariant | Literal["listed"] | Literal["unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A list's answer: a compartment added, changed or removed, the word
that the list is whole, unauthorized, or a failure.

A list is a stream kept open. First every compartment that matches as
the civilization holds it, oldest first, the first `count` of them, each
as `Added`; then exactly one `Listed`;
then, for the scope's life, one come to match as `Added`, one that
matches still and differs from what was last sent as
`Changed`, one that matches no more as
`Removed`. The finish follows the client's cancel, the
client's connection ending, or exactly one `Error`; or
the scope is exactly one `Unauthorized`, then the
finish. A payload leads with one byte saying which - `0` for `Added`,
`1` for `Changed`, `2` for `Removed`, `3` for `Listed`, `4` for
`Unauthorized`, `6` for `UnauthorizedWithError`, `7` for
`UnauthorizedWithMessage`, `5` for `Error` - and
the rest is that variant's own JSON: one `Listed` for
the first three, the error for the last, nothing for the others.

# Unauthorized

`Unauthorized`,
`UnauthorizedWithMessage` and
`UnauthorizedWithError` are answers
every endpoint has: the authorizer of whoever the request is served
for refused it, saying more or not,
or gave no answer, and nothing was done. Each
comes alone, with nothing before it, then the finish. Nothing is
retried. See `authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"found":...}`, `{"error":...}` - and
a bare variant the string alone - `"not_found"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_LISTED: TypeAdapter[Listed] = TypeAdapter(Listed)

ADDED = 0
CHANGED = 1
REMOVED = 2
LISTED = 3
UNAUTHORIZED = 4
UNAUTHORIZED_WITH_ERROR = 6
UNAUTHORIZED_WITH_MESSAGE = 7
ERROR = 5


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, AddedVariant):
        return tagged(ADDED, json(frame.added, _LISTED))
    if isinstance(frame, ChangedVariant):
        return tagged(CHANGED, json(frame.changed, _LISTED))
    if isinstance(frame, RemovedVariant):
        return tagged(REMOVED, json(frame.removed, _LISTED))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "listed":
        return tagged(LISTED)
    return tagged(UNAUTHORIZED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == ADDED:
        return AddedVariant(added=parse(_LISTED, rest))
    if tag == CHANGED:
        return ChangedVariant(changed=parse(_LISTED, rest))
    if tag == REMOVED:
        return RemovedVariant(removed=parse(_LISTED, rest))
    if tag == LISTED:
        return "listed"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)


def change(frame: Frame) -> listing.Change[Listed] | None:
    """What this frame tells a listing (a `Change`, for `Listing.push`),
    or `None` where it tells a listing nothing: unauthorized, or a
    failure, the answers that end the scope."""
    if isinstance(frame, AddedVariant):
        return listing.Added(frame.added)
    if isinstance(frame, ChangedVariant):
        return listing.Changed(frame.changed)
    if isinstance(frame, RemovedVariant):
        return listing.Removed(frame.removed)
    if frame == "listed":
        return listing.Listed()
    return None


def from_change(told: listing.Added[Listed] | listing.Changed[Listed] | listing.Removed[Listed] | listing.Listed) -> Frame:
    """Every change has a frame: what a server sends for what its
    listing tells."""
    if isinstance(told, listing.Added):
        return AddedVariant(added=told.item)
    if isinstance(told, listing.Changed):
        return ChangedVariant(changed=told.item)
    if isinstance(told, listing.Removed):
        return RemovedVariant(removed=told.item)
    return "listed"
