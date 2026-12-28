"""A resource read's result, as the tool's log keeps it."""

from __future__ import annotations

from typing import Annotated

from mcp_types import ReadResourceResult
from pydantic import Field, PlainSerializer

from diverge_sdk._model import Model
from diverge_sdk.shared.mcp._json import plain

__all__ = ["ReadResult"]


class ReadResult(Model):
    """The tool's answer to a `Read`, whole."""

    read: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The read's `logs_index`."""
    result: Annotated[ReadResourceResult, PlainSerializer(plain)]
    """The result, as rmcp writes it."""
