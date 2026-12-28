"""A tool call, as the tool's log keeps it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.error import JsonValue
from diverge_sdk.shared.mcp.attestation.caller import Caller

__all__ = ["Call"]


class Call(Model):
    """A `tools/call` the civilization routed into the tool: who asked, as the
    civilization established it, the tool's own name for what was called
    (never the prefixed name the caller saw), and the arguments, as they
    came."""

    caller: Caller
    """Who asked: an agent, from its container or over a connect run as
    it."""
    name: str
    """The tool's own name for what was called."""
    arguments: dict[str, JsonValue] | None = Field(default=None, exclude_if=is_none)
    """The arguments, as they came; absent when the call carried none."""
