"""What the proxy answers the provider's half of a civilization connection
with."""

from __future__ import annotations

from typing import Never

from diverge_sdk.shared.containers.civilization.client import frame as client

from .answered import Item, Refusal

__all__ = ["Civilization"]


def Civilization(payload: bytes) -> Item[client.Frame] | Refusal[Never]:
    """One client frame the program sent on the connection, owned: what
    the provider's half of the pair carries, in the order the program
    sent them. Nothing refuses."""
    return Item(client.decode(payload))
