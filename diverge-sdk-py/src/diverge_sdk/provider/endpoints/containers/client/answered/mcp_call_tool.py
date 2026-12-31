"""`tools/call`, answered."""

from __future__ import annotations

from typing import Literal

from mcp_types import CallToolResult, ErrorData

from diverge_sdk.shared.mcp.call_tool.response import frame

from .answered import Item, Refusal

__all__ = ["McpCallTool"]


def McpCallTool(payload: bytes) -> Item[CallToolResult] | Refusal[ErrorData] | Literal["too_large"]:
    """The tool's result, once; or the server's MCP error."""
    answer = frame.decode(payload)
    if answer == "too_large":
        return "too_large"
    if isinstance(answer, frame.ResultVariant):
        return Item(answer.result)
    return Refusal(answer.error)
