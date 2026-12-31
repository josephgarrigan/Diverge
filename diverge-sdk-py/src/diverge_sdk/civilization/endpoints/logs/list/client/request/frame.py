"""What a client's request frame carries for a logs read."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from . import types
from diverge_sdk.civilization.endpoints.logs.subject import Subject

__all__ = ["Frame", "FRAME", "IncludeFrame", "ExcludeFrame", "EveryFrame", "TAG", "encode", "decode"]


class _Head(Strict):
    """The members before the kinds."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    of: Subject
    """Whose log: an agent's or a tool's, or an account's
    commands."""
    logs_index_from: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """The first `logs_index` to read, inclusive; absent, the log's first."""
    logs_index_to: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """The last `logs_index` to read, inclusive; absent, the log's last —
    and, watching, no last at all."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The earliest `created` to read, inclusive; absent, the log's first."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest `created` to read, inclusive; absent, the log's last — and,
    watching, no last at all."""


class _Tail(Strict):
    """The members after the kinds."""

    last: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """Begin at the last this-many items the filter lets through, counted
    from the newest: see "The last of a log" above. Absent, the read
    begins at the first the spans hold."""
    count: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """How many items to send at most, counting what comes back and not what
    the filter reads; once that many have been sent the scope finishes,
    whether or not more would have matched. `0` sends nothing and finishes
    at once. Absent, no cap."""
    watch: bool | None = Field(default=None, exclude_if=is_none)
    """Whether to watch: `true`, the civilization sends what matches now and then
    runs the filter over each item as it lands, until the count is met,
    the filter can never match again, a cancel, or the subject's deletion,
    with one `Watch` between what matched then and what lands after;
    `false` or absent, the civilization sends what matches now and finishes."""


class IncludeFrame(_Tail, types.Include, _Head):
    """A logs request narrowed to the kinds listed: the frame's own
    members, with `include` among them."""


class ExcludeFrame(_Tail, types.Exclude, _Head):
    """A logs request narrowed to every kind but those listed: the frame's
    own members, with `exclude` among them."""


class EveryFrame(_Tail, types.Every, _Head):
    """A logs request of every kind: the frame's own members, neither
    `include` nor `exclude` among them."""


Frame = Annotated[IncludeFrame | ExcludeFrame | EveryFrame, Field(union_mode="left_to_right")]
"""Ask the civilization for a log, narrowed, and perhaps watched.

The `Subject` names whose. Everything else is optional. The spans and
the kinds together are the filter, and a request with none of them is
the whole log; the count caps what the filter yields. The spans are
inclusive at both ends. The civilization applies the spans and the kinds,
oldest first, and sends each `Entry` they let through.

# The last of a log

`last` begins the read at the last items of the log and not at its
first. The rules:

1. **It counts what the filter lets through.** The read begins at the
   `last`-th item, counted from the newest backwards, among those the
   spans and the kinds let through: an item they rule out is not
   counted.
2. **As the log stands.** The newest is the log's latest when the
   request is served, or the item at `logs_index_to` where that is
   given and the log has reached it.
3. **Oldest first, as ever.** What it begins at is sent in the order
   of the log. Nothing is sent backwards.
4. **Fewer is all there is.** A filter that lets through fewer than
   `last` items begins at the first of them: every one is sent. So
   fewer than `last` items coming back, with `logs_index_to` given,
   says the start of the log was reached.
5. **A watch goes on from there**, as from any read: the `Watch`
   follows the history, and an item that lands while the civilization is
   counting back is sent after it, never left out.
6. **`0` begins past the newest**: no history is sent, and a watch
   sends what lands from then on.
7. **`count` caps what is sent**, as without `last`, counting from
   where the read begins.

# Historical, then live

The civilization runs the filter over the log as it stands at the request,
oldest first, and sends every value. Without `watch` that is the read,
and the scope finishes. With `watch` the civilization then runs the same
filter over each item as it lands, sends what it yields as it yields
it, and keeps the scope open. The civilization marks where the historical
read ended and the live one began with one `Watch`, sent once the
history is; an item kept as the one gives way to the other is sent
once, not twice and not never — that is the civilization's to get right, and
the index says whether it did.

# When a watch ends

A watch ends on its own only when nothing more can come back: the
count is met, or the filter can never match again, which the civilization
decides from the spans alone — the kinds never rule an item out before
it is seen — and from the fact that the log's indexes and times only
go up: a later item never has a smaller `logs_index` or an earlier
`created`. So:

- `count` given: the watch ends once that many values have been sent,
  and the scope finishes after the last of them.
- `logs_index_to` given: the watch ends once the log holds an item
  whose `logs_index` is `logs_index_to` or greater. That item is sent
  first if it matches, and the scope finishes after it.
- `created_to` given: the watch ends once the log holds an item whose
  `created` is later than `created_to`, or once the civilization's clock
  passes `created_to` with no such item: both mean nothing later can
  be in the span. An item at the bound is in the span and is sent
  first if it matches.
- Several given: whichever comes first.
- None given: the watch never ends on its own. It ends when the client
  cancels, closes the scope, or the subject is deleted.

Every watch also ends on a cancel, on the subject's deletion, and on
an error. `logs_index_from` and `created_from` never end one: an item
before them is skipped, and one after can always come."""

FRAME: TypeAdapter[IncludeFrame | ExcludeFrame | EveryFrame] = TypeAdapter(Frame)
"""The frame's adapter. The Rust's `types` member is flattened: see
`Types`. Its members lie after `created_to`, so the frame is one class
per shape, each the frame's own members and the shape's, in the Rust's
order; and since no shape admits a member it does not name, no frame
does either (`Types`, rule 6)."""


TAG = 114
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: IncludeFrame | ExcludeFrame | EveryFrame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> IncludeFrame | ExcludeFrame | EveryFrame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(FRAME, rest)
