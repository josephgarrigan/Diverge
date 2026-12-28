"""One edge of the graph: who sent, who received, how often."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model

from .party import Party

__all__ = ["Event", "key"]

_U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class Event(Model):
    """One event, as a list reports it: the sender, the receiver, and how
    many times something has passed between them. One per sender and
    receiver, as `events` states; the id is the civilization's, given once when
    the edge is added and never again, so the latest edges are the
    highest, and a list's window is cut by it."""

    id: _U64
    """The civilization's number for this edge, given when it was added: a
    later edge has a higher id, and nothing else is read into it."""
    sender: Party
    """Who sent: the account over an endpoint, or the agent or the tool
    that acted."""
    receiver: Party
    """Who received: the agent a message was enqueued to, or the tool an
    MCP call or read went into."""
    count: _U64
    """How many times it has passed: `1` when the edge is added, and one
    more at every occurrence since. Never `0`."""


def key(event: Event) -> int:
    """Keyed by the id: a `changed` event is the whole record with its
    count raised, and a `removed` one the record as it was last sent;
    each lands on the one with its id. See `shared.listing.Keyed`."""
    return event.id
