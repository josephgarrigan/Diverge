"""A notification a tool sent, as the tool's log keeps it."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.shared.error import JsonValue
from diverge_sdk.shared.mcp.attestation.caller import Caller

__all__ = ["Notification"]


class Notification(Model):
    """One notification the tool sent, whole, as the tool sent it (MCP's
    own JSON, `method` and `params`, kept as it came, so a notification
    this package does not know is kept as well as one it does) and whom
    it reached: the caller whose MCP session the tool sent it on."""

    to: Caller
    """The caller whose session it was sent on."""
    notification: JsonValue
    """The notification."""
