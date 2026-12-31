"""`tools/list`, answered."""

from __future__ import annotations

from typing import Literal

from mcp_types import ListToolsResult, ErrorData

from diverge_sdk.shared.mcp.list_tools.response import frame

from .answered import Item, Refusal

__all__ = ["McpListTools"]


def McpListTools(payload: bytes) -> Item[ListToolsResult] | Refusal[ErrorData] | Literal["too_large"]:
    """The tool list, once; or the server's MCP error."""
    answer = frame.decode(payload)
    if answer == "too_large":
        return "too_large"
    if isinstance(answer, frame.ResultVariant):
        return Item(answer.result)
    return Refusal(answer.error)
