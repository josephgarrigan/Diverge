"""What the civilization knows about a provider."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.shared.identity import Identity

__all__ = ["Provider"]


class Provider(Model):
    """A provider, as the civilization knows it: who it is.

    The provider protocol carries no provider identity on its wire; who
    a provider is is a fact of the CONNECTION, and `Identity` is that
    fact. Flattened into the items that say where a run was deployed,
    `Deployed` and `Undeployed`, so that its members lie beside the
    item's own."""

    identity: Identity
    """Who the provider is. See `Identity`."""
