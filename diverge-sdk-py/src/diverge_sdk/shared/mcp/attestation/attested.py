"""What the stamp writes: the caller, or the tool."""

from __future__ import annotations

from typing import Any

from .caller import CALLER, AgentVariant, Client, Public, ToolVariant
from .tool import TOOL, Tool

__all__ = ["Attested", "json_value"]

Attested = AgentVariant | Client | ToolVariant | Public | Tool
"""What `attest` writes under the key: the `Caller` on a request, the
`Tool` on an answer: one or the other, never a choice, since which side
a `_meta` is on says which. Each writes its `kind`; an `Agent` alone
would not, and is written as the caller it is."""


def json_value(attestation: Attested) -> Any:
    """The attestation as the JSON value `attest` sets under the key."""
    if isinstance(attestation, Tool):
        return TOOL.dump_python(attestation, mode="json", by_alias=True)
    return CALLER.dump_python(attestation, mode="json", by_alias=True)
