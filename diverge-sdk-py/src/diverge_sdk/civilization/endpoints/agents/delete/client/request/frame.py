"""What a client's request frame carries for an agents delete."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization import reference
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the civilization to delete an agent.

    The agent is named by its name, as a `create` gave it, compared as
    the civilization compares names and not read, or by its template and its
    index. An agent that is active (one with a loop running) is not
    deleted, and the civilization says so with a variant of its own, because a
    caller acts on it differently from a failure: wait for the loop to
    end, and ask again."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    agent: reference.Agent
    """The agent: by its name, as its create gave it, or by its template
    and its index, which name it once and for all. See
    `reference.Agent`."""


TAG = 2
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
