"""What a server's response frame carries for a logs read."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .entry import ENTRY, Entry

__all__ = ["Frame", "FRAME", "Item", "ErrorVariant", "encode", "decode"]


class Item(Strict):
    """One matching entry of the log: its index, its time, and the item. Tag
    `0`."""

    item: Entry


class ErrorVariant(Strict):
    """A failure. Tag `2`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Item | Literal["forbidden"] | ErrorVariant | Literal["watch"]
"""A logs read's answer: one item, the mark that the read is live,
forbidden, or a failure.

A read is a stream: zero or more items, each one that matches as the
log holds it, in the log's order oldest first, then the finish; or
exactly one `Forbidden`, then the finish; or items and then exactly
one error, then the finish. A count on the request caps the items,
watching or not. Watching, the items go on as they land, and the
finish comes when the count is met, when the filter can never match
again, on a cancel, or on the subject's deletion — the request frame
says exactly when. A payload leads with one byte saying which — `0`
for `Item`, `1` for `Forbidden`, `2` for `Error`, `3` for `Watch` —
and the rest is that variant's own JSON: one `Entry` for the first,
nothing for the second, the error for the third, nothing for the
fourth.

# Watch

A request that watches is answered with exactly one `Watch` once the
log as it stood is sent: every item before it is history, and every
item after it landed after the read began. A watch that ends with the
history — the count met, `logs_index_to` reached, an item past
`created_to` — sends none, and a request that does not watch never
sees one.

# An item sent again

An error is the one item that changes once kept: the same error kept
again, with nothing between, is counted on it (see the agent log's
`Error`). A read that watches sends such an item again, whole, under
the same `logs_index`, each time it is counted, before any item kept
after it: a client keeps the later in the earlier's place. An item sent
again counts toward no `count`. A read that does not watch sends each
item once, as it stands when read.

# A finish with nothing is an answer

Nothing matched, or the log holds nothing at all: a scope that
finishes with no response before it is that answer, not a failure. An
`Error` is a failure: no subject is the one named, or the civilization could
not read, in its own words. Items sent before the failure precede the
error; none follow it.

# Forbidden

`Forbidden` is an answer every endpoint has: the account the request
is served for — the connection's — or the tool the request came from
holds no grant allowing what the request asks over what it names, and
nothing changed. Where the answer is a stream it comes as an error
does: exactly one, with nothing before it, then the finish. Nothing is
retried. See `grant`.

# As JSON

For a client that prints what the civilization answered: the variant, snake
case, over its payload — `{"found":…}`, `{"error":…}` — and a bare
variant the string alone — `"not_found"`. The wire is the tag byte and
the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

ITEM = 0
FORBIDDEN = 1
ERROR = 2
WATCH = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, Item):
        return tagged(ITEM, json(frame.item, ENTRY))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "forbidden":
        return tagged(FORBIDDEN)
    return tagged(WATCH)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == ITEM:
        return Item(item=parse(ENTRY, rest))
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == WATCH:
        return "watch"
    raise DecodeError("unexpected_tag", tag)
