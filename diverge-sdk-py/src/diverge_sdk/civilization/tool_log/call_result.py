"""A tool call's result, as the tool's log keeps it."""

from __future__ import annotations

from typing import Annotated

from mcp_types import CallToolResult
from pydantic import Field, PlainSerializer

from diverge_sdk._model import Model
from diverge_sdk.shared.mcp._json import plain

__all__ = ["CallResult"]


class CallResult(Model):
    """The tool's answer to a `Call`, whole, as the tool gave it (an
    answer the tool marked an error among them, since that is the tool's
    word and not a failure to answer)."""

    call: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The call's `logs_index`."""
    result: Annotated[CallToolResult, PlainSerializer(plain)]
    """The result, as rmcp writes it."""
