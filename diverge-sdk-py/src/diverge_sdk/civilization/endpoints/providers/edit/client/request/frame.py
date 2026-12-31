"""What a client's request frame carries for a providers edit."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Strict, is_none
from diverge_sdk.civilization.endpoints.providers.ip import Ip
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.nullable import MISSING, Nullable
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Strict):
    """Ask the civilization to change a provider's record, by its identity. The
    rules:

    1. **Given replaces, absent leaves.** Every member given replaces what
       the record holds, and every member absent leaves it.
    2. **Three ways for `ips`.** `ips` is named three ways: absent
       leaves the record's, `null` clears it, and a value replaces it.
       Cleared `ips` admit any IP.
    3. **Not editable.** The record's identity names it and does not
       change. Its direction — incoming or outgoing — and an outgoing
       record's `address` do not change either: a provider reached another
       way is a delete and an add. Whether it is enabled is changed only
       by `enable` and `disable`, and its tags by `tag` and `untag`.
    4. **Unknown members.** A request naming any member but these —
       `direction` and `address` among them — does not parse.
    5. **`ips` is an incoming record's.** `ips` given for an outgoing
       record, as a value or as `null`, is refused with an error, and
       nothing changes.
    6. **The live connection.** Nothing an edit changes closes the
       provider's connection, except `ips` that no longer admit the live
       connection's source address: that connection is closed then. Every
       other change is the record's alone."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    identity: Identity
    """The provider, by the identity its token establishes."""
    ips: Nullable[list[Ip]] = MISSING
    """The source IPs an incoming provider may dial from, in place of the
    record's: rules 2 and 5. `null`, any IP. Absent (`MISSING`), the
    record's is kept: see `shared.nullable`."""
    description: str | None = Field(default=None, exclude_if=is_none)
    """The description — the operator's note — in place of the record's."""


TAG = 137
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
