"""What narrows a list of events."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.civilization.endpoints.events.party import Party

__all__ = ["Filter"]


class Filter(Model):
    """The filter over events: every member optional, and every one given
    a condition an event passes or does not. In a list request it is
    flattened into the request and narrows what the civilization sends. A
    filter with no member given passes every event.

    # Any one of, on either side

    A member that lists candidates matches an event whose own member is
    any one of them; `parties` matches an event whose sender OR whose
    receiver is any one of them, so one member names a party's whole
    neighbourhood. Every member given holds at once. An empty list is
    absent, and matches every event."""

    parties: list[Party] = Field(default_factory=list[Party], exclude_if=is_empty)
    """Any one of these on either side, as the sender or as the receiver:
    see `Party`. Absent when empty, and then anybody on either side."""
    senders: list[Party] = Field(default_factory=list[Party], exclude_if=is_empty)
    """Sent by any one of these: see `Party`. Absent when empty, and then
    sent by anybody."""
    receivers: list[Party] = Field(default_factory=list[Party], exclude_if=is_empty)
    """Received by any one of these: see `Party`. Absent when empty, and
    then received by anybody."""
