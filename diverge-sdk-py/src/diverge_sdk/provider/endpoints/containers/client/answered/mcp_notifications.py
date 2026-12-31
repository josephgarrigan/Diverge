"""The servers' notifications, streamed."""

from __future__ import annotations

from typing import Literal

from mcp_types import ErrorData

from diverge_sdk.shared.mcp.notifications.response import frame
from diverge_sdk.shared.mcp.notifications.response.notification import Notification

from .answered import Item, Refusal

__all__ = ["McpNotifications"]


def McpNotifications(payload: bytes) -> Item[Notification | Literal["too_large"]] | Refusal[ErrorData]:
    """One notification per frame for as long as the channel lives; an
    MCP error is the last thing said. `"too_large"` is one over
    `MAX_VALUE_SIZE`, which was not sent; the stream goes on."""
    answer = frame.decode(payload)
    if answer == "too_large":
        return Item("too_large")
    if isinstance(answer, frame.NotificationVariant):
        return Item(answer.notification)
    return Refusal(answer.error)
