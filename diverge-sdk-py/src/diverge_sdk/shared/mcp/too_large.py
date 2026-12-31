"""The MCP error for what is over the limit."""

from __future__ import annotations

from mcp_types import ErrorData

from diverge_sdk import MAX_VALUE_SIZE

__all__ = ["too_large"]


def too_large(what: str) -> ErrorData:
    """What an exchange is answered with where what it carries is over
    `MAX_VALUE_SIZE`, `what` being that: the tool's answer, the
    arguments. The same words whoever finds it."""
    return ErrorData(code=-32603, message=f"{what} is over {MAX_VALUE_SIZE} bytes")
