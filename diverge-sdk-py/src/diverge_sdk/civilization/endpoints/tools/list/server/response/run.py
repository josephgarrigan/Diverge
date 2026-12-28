"""A tool's run."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.civilization.agent_log import Provider

__all__ = ["Run"]


class Run(Model):
    """The tool's container, while it runs: where, and under what id. A
    tool has at most one run (a lazy tool's while it is used, an eager
    tool's for as long as the civilization keeps it up) and none while its
    container is down."""

    provider: Provider
    """The provider the container runs on. See `Provider`."""
    id: str
    """The container's id, as the provider's run answered it."""
