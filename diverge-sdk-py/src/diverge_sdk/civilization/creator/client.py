"""The client as a creator."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.shared.identity import Identity

__all__ = ["Client"]


class Client(Model):
    """The client itself: what made a thing over an endpoint, and what
    every agent and tool of the client's descends from, one maker at a
    time."""

    identity: Identity
    """The account the create was served for: its identity, see
    `accounts`."""
