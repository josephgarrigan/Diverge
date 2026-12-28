"""The agent ceasing to work, as the log keeps it."""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Model

__all__ = ["Inactive", "InactiveType"]

InactiveType = Literal["inactive"]
"""`Inactive`'s discriminator: always `inactive`."""


class Inactive(Model):
    """The agent ceased working: no loop runs in it and no exchange is in flight for it. Kept only after an `Active` of the same run, and never after the run's `Undeployed`. The agent's idle clock runs from here. `type` is the string `inactive`, and nothing lies
    beside it."""

    type: InactiveType = "inactive"
    """Always `inactive`."""
