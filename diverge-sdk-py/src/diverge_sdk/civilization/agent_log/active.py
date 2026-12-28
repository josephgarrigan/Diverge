"""The agent beginning to work, as the log keeps it."""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Model

__all__ = ["Active", "ActiveType"]

ActiveType = Literal["active"]
"""`Active`'s discriminator: always `active`."""


class Active(Model):
    """The agent began working: a loop runs in it, or an MCP exchange its own container asked for is in flight. An exchange run as it through `agents connect` is neither. Kept only between the run's `Deployed` and its `Undeployed`, and only on a change. `type` is the string `active`, and nothing lies
    beside it."""

    type: ActiveType = "active"
    """Always `active`."""
