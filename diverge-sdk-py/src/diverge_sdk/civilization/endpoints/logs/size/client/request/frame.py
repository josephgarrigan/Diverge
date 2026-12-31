"""What a client's request frame carries for logs size."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Strict, is_none
from diverge_sdk.civilization.endpoints.logs.subject import Subject
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Strict):
    """Ask the civilization how much disk logs take up, in bytes, in its
    database. The rules:

    1. **With nobody named, everything.** All the database keeps for every
       log together: the entries, their indexes, and the space entries
       deleted have left, which the database fills again with later ones.
       So a delete need not make it smaller at once.
    2. **With some named, their entries.** What the entries of those logs
       take up as they are stored, compressed where the database
       compressed them, all of them together. Indexes and space left by
       what was deleted are nobody's, and are not in it: the sizes of
       every log named one by one come to less than rule 1's.
    3. **One named twice is counted once**, and an empty list is `0`.
    4. **What is kept, as it stands.** What is not yet written to the
       database is not counted.
    5. **A member this request does not name does not decode.**"""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    of: list[Subject] | None = Field(default=None, exclude_if=is_none)
    """Whose logs, each named as `logs list` names one: see `Subject`.
    Agents, tools and accounts may be named together. Absent, every
    log."""


TAG = 198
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
