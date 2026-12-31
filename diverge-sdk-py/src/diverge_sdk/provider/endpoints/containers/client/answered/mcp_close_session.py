"""A session's close, answered."""

from __future__ import annotations

from typing import Literal

from mcp_types import ErrorData

from diverge_sdk.shared.mcp.close_session.response import frame

from .answered import Item, Refusal

__all__ = ["McpCloseSession"]


def McpCloseSession(payload: bytes) -> Item[None] | Refusal[ErrorData] | Literal["too_large"]:
    """The session closed, once; or the MCP error that kept it open."""
    answer = frame.decode(payload)
    if answer == "too_large":
        return "too_large"
    if isinstance(answer, frame.ErrorVariant):
        return Refusal(answer.error)
    return Item(None)
