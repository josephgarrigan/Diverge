"""What a client's request frame carries for a create."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import is_none
from diverge_sdk.daemon.create.inner import Inner
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Inner):
    """Ask the daemon to create an agent under a name, from a template.

    What every agent made from the template shares (the image, the
    limits, the arguments, and a provider and mounts where the template
    names them) is the `template`, named by its id; what is this agent's
    own is here: a provider where the template names none, mounts beside
    the template's, and the name the agent is held under from then on.
    The `Inner` is flattened in, so its members are this object's own. No
    account: an agent container holds none. The tools its program
    declares are deployed by the daemon when its container starts, and
    the tools its record lists are given it by an `edit`: nothing of
    either is named here. What a
    caller may not choose (the container's name, its ports, its
    entrypoint, its environment) is not here at all rather than here and
    ignored: the mounts are the caller's only provisioning channel.

    The name is optional: a string of the caller's choosing, unique among
    the caller's agents. The daemon refuses a request whose name is an
    agent's already, with `in_use`; a request with no name is never
    refused for one, the agent being reached by its template and its
    index. The daemon compares the name and does not read it."""

    name: str | None = Field(default=None, exclude_if=is_none)
    """The name, if any, unique among the caller's agents, by which the
    agent is reached afterwards beside its template and its index.
    Absent, the agent has none, and is reached once and for all only."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another daemon: see `Relay`. Absent, served here."""


TAG = 0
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
