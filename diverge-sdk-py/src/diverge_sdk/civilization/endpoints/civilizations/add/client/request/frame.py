"""What a client's request frame carries for a civilizations add."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the civilization to record a remote civilization, the account of ours it is
    reached as, and the address it is dialled at. The record's ID is
    the hash of the two identities — see `CivilizationId.of` — and the answer
    carries it. A record of that ID already there is answered with it
    and left as it is, its address with it: an address is changed by an
    edit. The civilization dials the address from the moment the record is
    kept, and keeps connections to it open for whatever uses the record:
    the answer waits for none."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    description: str | None = Field(default=None, exclude_if=is_none)
    """What it is, in the caller's words. Absent, none."""
    civilization: Identity
    """The remote civilization, by the identity it answers a handshake as."""
    identity: Identity
    """The identity this civilization presents to it, one of the host's, from
    whatever issuer: it need not be the remote's."""
    address: str
    """Where the remote is dialled: `host:port`, or a URL with a scheme
    of its own. Required, and not checked here: see the rules of
    `civilizations`."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The tags to put on it. Absent, none."""


TAG = 130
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
