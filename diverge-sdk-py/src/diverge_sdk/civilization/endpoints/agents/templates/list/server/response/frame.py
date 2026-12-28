"""What a server's response frame carries for a agent templates list."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.listing.change import Added as AddedChange
from diverge_sdk.shared.listing.change import Change
from diverge_sdk.shared.listing.change import Changed as ChangedChange
from diverge_sdk.shared.listing.change import Listed as ListedChange
from diverge_sdk.shared.listing.change import Removed as RemovedChange
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .listed import Listed

__all__ = [
    "Frame",
    "FRAME",
    "Added",
    "Changed",
    "Removed",
    "ErrorVariant",
    "encode",
    "decode",
    "change",
    "from_change",
]


class Added(Strict):
    """One that matches, as the civilization holds it, listed now and not
    before. Tag `0`."""

    added: Listed


class Changed(Strict):
    """One listed already, as it is now, differing from what was last
    sent. Tag `1`."""

    changed: Listed


class Removed(Strict):
    """One listed already, matching no more: as it was last sent. Tag
    `2`."""

    removed: Listed


class ErrorVariant(Strict):
    """A failure. Tag `5`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = Added | Changed | Removed | Literal["listed", "forbidden"] | ErrorVariant
"""A list's answer: a template added, changed or removed, the word that the
list is whole, forbidden, or a failure.

A list is a stream kept open. First every template that matches, oldest
first, the first `count` of them, each as `added`; then exactly one
`listed` (a client that wants the list once cancels here; one that
watches reads on); then, for the scope's life, one come to match as
`added`, one that matches still and differs from what was last sent as
`changed` (as it is tagged, and as the agents made from it come and go), one that matches no more as `removed`, the
listing kept as the first `count` that match. The finish follows the
client's cancel, the client's connection ending, or exactly one
`error`; or the scope is exactly one `forbidden`, then the finish. A
payload leads with one byte saying which (`0` added, `1` changed, `2`
removed, `3` listed, `4` forbidden, `5` error) and the rest is that
variant's own JSON: one `Listed` for the first three, the error for the
last, nothing for the others.

A scope that finishes with no response before it is a cancel before
anything was sent, or a request not served, not a failure. `forbidden`
is an answer every endpoint has: no grant allows what the request asks
(see `civilization.grant`). As JSON: `{"added":...}`, `"listed"`,
`{"error":...}`; the wire is the tag byte and the payload, never
this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

ADDED = 0
CHANGED = 1
REMOVED = 2
LISTED = 3
FORBIDDEN = 4
ERROR = 5


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Added):
        return tagged(ADDED, json(frame.added))
    if isinstance(frame, Changed):
        return tagged(CHANGED, json(frame.changed))
    if isinstance(frame, Removed):
        return tagged(REMOVED, json(frame.removed))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(LISTED if frame == "listed" else FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == ADDED:
        return Added(added=parse(Listed, rest))
    if tag == CHANGED:
        return Changed(changed=parse(Listed, rest))
    if tag == REMOVED:
        return Removed(removed=parse(Listed, rest))
    if tag == LISTED:
        return "listed"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)


def change(frame: Frame) -> Change[Listed] | None:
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
        return ListedChange()
    return None


def from_change(change: Change[Listed]) -> Frame:
    """Every change has a frame: what a server sends for what its
    listing tells."""
    if isinstance(change, AddedChange):
        return Added(added=change.item)
    if isinstance(change, ChangedChange):
        return Changed(changed=change.item)
    if isinstance(change, RemovedChange):
        return Removed(removed=change.item)
    return "listed"
