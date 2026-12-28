"""The agent's container down, as the log keeps it."""

from __future__ import annotations

from typing import Literal

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization.lifecycle.reason import Reason
from diverge_sdk.shared.identity import Identity

__all__ = ["Undeployed", "UndeployedType"]

UndeployedType = Literal["undeployed"]
"""`Undeployed`'s discriminator: always `undeployed`."""


class Undeployed(Model):
    """The agent's container went down, on any ending. `type` is the
    string `undeployed`, and the members of `lifecycle.Undeployed` lie
    beside it. Nothing between an `undeployed` and the next `Deployed`
    was said by the agent."""

    type: UndeployedType = "undeployed"
    """Always `undeployed`."""
    identity: Identity
    """See `lifecycle.Provider.identity`."""
    reason: Reason | None = Field(default=None, exclude_if=is_none)
    """See `lifecycle.Undeployed.reason`."""
    interrupted: bool
    """See `lifecycle.Undeployed.interrupted`."""
