"""A run's container up on a provider."""

from __future__ import annotations

from .cause import Cause
from .provider import Provider

__all__ = ["Deployed"]


class Deployed(Provider):
    """The run's container came up on the provider named: the first item
    of every run, before anything the run did (rule 1 of `lifecycle`).
    The provider's members (`Provider`, flattened) lie beside the item's
    own, and so does what deployed it."""

    cause: Cause
    """What deployed the run: the one thing that found its container
    down and started it. See `Cause`."""
