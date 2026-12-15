"""What a client's request frame carries for an edit."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.daemon.patch.operation import Patch
from diverge_sdk.daemon import reference
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the daemon to change an agent: a patch to its editable members,
    its name, its own provider, its own mounts and its tools.

    The agent is named by its name or by its template and its index, as
    `daemon.reference` states. The patch is applied to the agent's
    `Editable` document, and the result is the agent from then on:
    everything but the tools whole or not at all, and then each tool by
    itself, as `agents.edit` states. Its tools apart, an agent whose
    container is running takes one kind of change: FUSE mounts appended to either list, each mounted into the
    running container before the edit persists (the edit answers once the
    provider has mounted them, and what the provider mounted is what
    persists); a result differing in anything else is answered `active`,
    and nothing changed. What the agent's template says is not edited: it
    is the agent's for its life."""

    agent: reference.Agent
    """The agent: by its name, as its create gave it, or by what names it
    once and for all. See `reference.Agent`."""
    patch: Patch
    """The patch: see `Patch`, and `Editable` for the document it is
    applied to. Empty, nothing changes."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another daemon: see `Relay`. Absent, served here."""


TAG = 6
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `daemon.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(Frame, rest)
