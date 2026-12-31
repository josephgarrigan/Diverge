"""What a client's request frame carries for logs agents delete."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Strict, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.reference.agent import Agent
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Strict):
    """Ask the civilization to delete the oldest entries of agents' logs,
    or every entry. The rules:

    1. **Oldest first, always.** Each log is deleted from its first entry
       on, and never past the first entry past a limit, so there is no
       first entry to name.
    2. **Both limits hold**, where both are given; with neither, the whole
       of each log goes.
    3. **What came before the request.** An entry kept once the request
       was let through stays, this request's own among them: an agent
       that deletes its own log leaves the record that it did.
    4. **What reads as one is never parted.** A log is deleted up to, and
       not including, the first entry of a block that does not go whole:
       one that goes on past a limit, or past where the delete stops for
       another. A block is a tool call with its response; a structured
       decision with its answers; a text, a reasoning or a refusal, as many
       entries as it came in; all the parts, one after another, of what one
       sender said; or any other entry alone. A response or answers are of
       what they answer only with no `inactive` and no `undeployed` between
       the two, and are otherwise an entry alone. What is drawn elsewhere
       or not at all does not end a text or what a sender said: `active`,
       `inactive`, and a response or answers to what they are a block with.
    5. **Nor is one that may still go on.** While the agent has not ceased
       since, a block stays that is a call or a decision with no answer, or
       a text or what a sender said with nothing after it. Once it has, an
       `inactive` or an `undeployed` after the block, it goes as any other.
    6. **A run goes whole, or its start stays.** Of the entries up to
       there, an `active` stays where its `inactive` does not go, and a
       `deployed` where its `undeployed` does not. At most one of each
       stays, and goes with its end in a later delete. Nothing else ever
       stays before an entry that went.
    7. **What stays within the limits is counted**, as `skipped`.
    8. **All or nothing.** Every agent's entries go, in one transaction,
       or none do. An agent goes on meanwhile, and its log is written: what
       is kept there during a delete never fails it, nor waits for it.
    9. **Numbers are never given again.** The next entry of a log is
       numbered past every one it has held, deleted or not, and so is the
       `id` of its next structured decision.
    10. **A member this request does not name does not decode**, so a limit
        misnamed is never a log deleted whole.

    A log being read or watched is read and watched on: nothing says that
    entries of it went."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    agents: list[Agent]
    """Whose logs: see `civilization.reference.Agent`. At least one, and one
    written twice is one. None at all is an `Error`."""
    logs_index_to: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """The last `logs_index` to delete, inclusive, in each agent's own
    log; absent, no last."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest time to delete, inclusive; absent, no latest. An
    entry's time is its `created`, and an error's, counted again, its
    `latest`."""


TAG = 197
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
