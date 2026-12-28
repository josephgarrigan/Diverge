"""The agent's container up on a provider, as the log keeps it."""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Model
from diverge_sdk.civilization.lifecycle.cause import Cause
from diverge_sdk.shared.identity import Identity

__all__ = ["Deployed", "DeployedType"]

DeployedType = Literal["deployed"]
"""`Deployed`'s discriminator: always `deployed`."""


class Deployed(Model):
    """The agent's container came up on the provider named. `type` is the
    string `deployed`, and the members of `lifecycle.Deployed` lie beside
    it. A run that never came up keeps an `Error` and no `deployed`."""

    type: DeployedType = "deployed"
    """Always `deployed`."""
    identity: Identity
    """See `lifecycle.Provider.identity`."""
    cause: Cause
    """See `lifecycle.Deployed.cause`."""
