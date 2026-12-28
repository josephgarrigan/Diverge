"""A resource read, as the tool's log keeps it."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.shared.mcp.attestation.caller import Caller

__all__ = ["Read"]


class Read(Model):
    """A `resources/read` the civilization routed into the tool: who asked and
    which resource."""

    caller: Caller
    """Who asked: an agent, from its container or over a connect run as
    it."""
    uri: str
    """The resource's URI."""
