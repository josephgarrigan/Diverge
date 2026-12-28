"""What a server's response frame carries for events list."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.civilization.endpoints.events.event import Event
from diverge_sdk.shared.listing.change import Added as AddedChange
from diverge_sdk.shared.listing.change import Change, Listed
from diverge_sdk.shared.listing.change import Changed as ChangedChange
from diverge_sdk.shared.listing.change import Removed as RemovedChange
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Added", "Changed", "Removed", "ErrorVariant", "ADDED", "CHANGED", "REMOVED", "LISTED", "FORBIDDEN", "ERROR", "encode", "decode", "change", "from_change"]


class Added(Strict):
    """One event that matches, as the civilization holds it, listed now and
    not before. Tag `0`."""

    added: Event


class Changed(Strict):
    """One event listed already, as it is now: its count raised since
    it was last sent. Tag `1`."""

    changed: Event


class Removed(Strict):
    """One event listed already that is no more: its sender or its
    receiver was deleted. The record as it was last sent. Tag `2`."""

    removed: Event


class ErrorVariant(Strict):
    """A failure. Tag `5`.

    See `shared.error.Error` for
    why it says so little."""

    error: shared_error.Error


Frame = Added | Changed | Removed | Literal["listed", "forbidden"] | ErrorVariant
"""A list's answer: an event added, changed or removed, the word that
the list is whole, forbidden, or a failure.

A list is a stream kept open. First the latest `count` events that
match, by id, as the civilization holds them, in id order, each as
`Added`; then exactly one `Listed`;
then, for the scope's life and with no cap, an event come to be -
or one the window left out, now changed, which the client has not
seen - as `Added`, one sent already whose count has been raised as
`Changed`, and one sent already whose sender or
receiver was deleted as `Removed`. An edge is
removed with its parties and at no other time, as
`events` states; one never
sent goes unsaid. The finish follows the client's cancel,
the client's connection ending, or exactly one
`Error`; or the scope is exactly one
`Forbidden`, then the finish. A payload leads
with one byte saying which - `0` for `Added`, `1` for `Changed`,
`2` for `Removed`, `3` for `Listed`, `4` for `Forbidden`, `5` for
`Error` - and the rest is that variant's own JSON: one
`Event` for the first
three, the error for the last, nothing for the others.

# A finish with nothing is an answer

The client cancelled before anything was sent, or the request was
not served: a scope that finishes with no response before it is
that, not a failure; a listing with nothing that matches is
`Listed` at once, and watched. An `Error` is a
failure: the civilization could not list, for whatever reason it knows.
What was sent before the failure precedes the error; nothing
follows it.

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
snake case, over its payload - `{"added":...}`, `{"error":...}` - and
a bare variant the string alone - `"listed"`. The wire is the
tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_ADDED: TypeAdapter[Event] = TypeAdapter(Event)
_CHANGED: TypeAdapter[Event] = TypeAdapter(Event)
_REMOVED: TypeAdapter[Event] = TypeAdapter(Event)

ADDED = 0
"""Tag for `added`."""
CHANGED = 1
"""Tag for `changed`."""
REMOVED = 2
"""Tag for `removed`."""
LISTED = 3
"""Tag for `listed`."""
FORBIDDEN = 4
"""Tag for `forbidden`."""
ERROR = 5
"""Tag for `error`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Added):
        return tagged(ADDED, json(frame.added, _ADDED))
    if isinstance(frame, Changed):
        return tagged(CHANGED, json(frame.changed, _CHANGED))
    if isinstance(frame, Removed):
        return tagged(REMOVED, json(frame.removed, _REMOVED))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged({"listed": LISTED, "forbidden": FORBIDDEN}[frame])


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == ADDED:
        return Added(added=parse(_ADDED, rest))
    if tag == CHANGED:
        return Changed(changed=parse(_CHANGED, rest))
    if tag == REMOVED:
        return Removed(removed=parse(_REMOVED, rest))
    if tag == LISTED:
        return "listed"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)


def change(frame: Frame) -> Change[Event] | None:
    """What this frame tells a listing (a `Change`, for `Listing.push`),
    or `None` where it tells a listing nothing: forbidden, or a failure,
    the answers that end the scope."""
    if isinstance(frame, Added):
        return AddedChange(frame.added)
    if isinstance(frame, Changed):
        return ChangedChange(frame.changed)
    if isinstance(frame, Removed):
        return RemovedChange(frame.removed)
    if frame == "listed":
        return Listed()
    return None


def from_change(change: Change[Event]) -> Frame:
    """Every change has a frame: what a server sends for what its
    listing tells. The Rust's `From<Change>`."""
    if isinstance(change, AddedChange):
        return Added(added=change.item)
    if isinstance(change, ChangedChange):
        return Changed(changed=change.item)
    if isinstance(change, RemovedChange):
        return Removed(removed=change.item)
    return "listed"
