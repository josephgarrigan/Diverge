"""What a client's request frame carries for a civilizations edit."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Strict, is_none
from diverge_sdk.civilization.endpoints.civilizations.id import CivilizationId
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Strict):
    """Ask the civilization to change a record's description, its address, or
    both, by its ID: each given replaces the record's; each absent is
    left. Nothing else of a record changes: what it reaches and as whom
    is its ID — see `CivilizationId` — so reaching another civilization, or as
    another account, is a delete and an add, with another ID, and its
    tags change by tag and untag. A request naming any other member
    does not parse.

    An address changed is where the next connection is dialled. A
    connection dialled at the one before carries what is open on it to
    its end, is used for something new only where there is no other,
    and is closed once nothing is open on it — or at once, where the
    `max` of the civilization's `connections` leaves no room for another
    beside it."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    id: CivilizationId
    """The record, by its ID."""
    description: str | None = Field(default=None, exclude_if=is_none)
    """The description, in place of the record's."""
    address: str | None = Field(default=None, exclude_if=is_none)
    """The address, in place of the record's: `host:port`, or a URL with
    a scheme of its own. Not checked here."""


TAG = 131
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(Frame, rest)
