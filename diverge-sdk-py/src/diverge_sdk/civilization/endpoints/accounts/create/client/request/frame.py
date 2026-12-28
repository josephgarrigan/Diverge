"""What a client's request frame carries for accounts create."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the civilization to create an account: an identity it admits from now
    on, with `description` and `roles` beside. An identity that is an
    account's already is refused; so is a role the civilization does not
    have."""

    identity: Identity
    """The identity the account is: the `(issuer, subject)` a client's
    token must establish to be served as it."""
    description: str | None = Field(default=None, exclude_if=is_none)
    """What the account is for, in words of the caller's; compared by
    nobody and read by people. Absent, none."""
    roles: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The roles it holds, by name, each one the civilization has and the
    caller holds the `grant` grant over. Empty, an account that may
    do nothing, which is not a failure."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""


TAG = 45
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
