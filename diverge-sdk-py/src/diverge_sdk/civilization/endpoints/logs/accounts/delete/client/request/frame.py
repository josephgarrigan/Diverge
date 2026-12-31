"""What a client's request frame carries for logs accounts delete."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Strict, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.endpoints.accounts.reference import Reference
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Strict):
    """Ask the civilization to delete the oldest entries of accounts' logs,
    or every entry. The rules:

    1. **Oldest first, always.** Each log is deleted from its first entry
       up to, and not including, the first entry past a limit. Nothing is
       deleted from between two entries that stay, so there is no first
       entry to name.
    2. **Both limits hold**, where both are given; with neither, the whole
       of each log goes.
    3. **What came before the request.** An entry kept once the request
       was let through stays, this request's own among them: an account
       that deletes its own log leaves the record that it did.
    4. **All or nothing.** Every account's entries go, in one transaction,
       or none do.
    5. **Numbers are never given again.** The next entry of a log is
       numbered past every one it has held, deleted or not.
    6. **A member this request does not name does not decode**, so a limit
       misnamed is never a log deleted whole.

    A log being read or watched is read and watched on: nothing says that
    entries of it went."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    accounts: list[Reference]
    """Whose logs: see `Reference`. At least one, and one written twice is
    one. None at all is an `Error`."""
    logs_index_to: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """The last `logs_index` to delete, inclusive, in each account's own
    log; absent, no last."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest `created` to delete, inclusive; absent, no latest."""


TAG = 195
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
