"""A run's container down."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import is_none

from .provider import Provider
from .reason import Reason

__all__ = ["Undeployed"]


class Undeployed(Provider):
    """The run's container went down: the last item of every run (rule 3
    of `lifecycle`). The provider is the one its `Deployed` named, and
    its members (`Provider`, flattened) lie beside the item's own."""

    reason: Reason | None = Field(default=None, exclude_if=is_none)
    """Why the run ended unexpectedly; absent when it ended because it
    was asked to (rule 4 of `lifecycle`)."""
    interrupted: bool
    """Whether the run was working when it ended. When true, an
    `inactive` precedes this item."""
