"""What a client's request frame carries for a daemons add."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.daemon.endpoints.providers.ip import Ip
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Ask the daemon to record a remote daemon, the account of ours it is
    reached as, and the routes it may be reached by. The record's ID is
    the hash of those — see `DaemonId.of` — and the answer carries it.
    Nothing is connected now: the first relay that names it connects, or
    the first start of a tool of its that an agent lists."""

    description: str | None = Field(default=None, exclude_if=is_none)
    """What it is, in the caller's words. Absent, none."""
    daemon: Identity
    """The remote daemon, by the identity it answers a handshake as."""
    identity: Identity
    """The identity this daemon presents to it, one of the host's, from
    whatever issuer: it need not be the remote's."""
    # The routes (`Routes`), flattened: their members beside the frame's own.
    providers: list[Identity] | None = Field(default=None, exclude_if=is_none)
    """The providers it may be reached through, by identity. Absent, or
    empty, any."""
    ips: list[Ip] | None = Field(default=None, exclude_if=is_none)
    """The IPs, or blocks, its connection to that provider may be at. Absent,
    or empty, any."""
    addresses: list[str] | None = Field(default=None, exclude_if=is_none)
    """The dial targets that provider may have dialled it at — each a
    `host:port` or a URL, as the provider's configuration writes it.
    Absent, or empty, any, a route the provider did not dial among them."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The tags to put on it. Absent, none."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another daemon: see `Relay`. Absent, served here."""


TAG = 130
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
