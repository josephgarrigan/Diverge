"""One tool an edit did not add, or did not take."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.shared import error as shared_error

__all__ = ["ToolFailure", "ToolRefusal", "TOOL_REFUSAL", "ToolRefusalError"]


class ToolRefusalError(Strict):
    """The change could not be made: a tool the daemon could not make or
    could not deploy, in the daemon's own words. Nothing of this entry
    was kept. `{"error":...}`: the Rust's `ToolRefusal::Error`."""

    error: shared_error.Error


ToolRefusal = Literal["active", "forbidden", "not_found"] | ToolRefusalError
"""Why one change to an agent's `tools` was not made. Snake case on the
wire, a bare word or `{"error":...}`.

- `active`: The entry was to be taken, and the agent has a tool call or a resource read into that tool unanswered: its own program's, or one made as it on a connect. The tool is the agent's still.
- `forbidden`: No grant the caller holds allows the change over this template and this agent together.
- `not_found`: The entry was to be added, and its key is no tool template the daemon has; or, for another daemon's tool, the daemon named is no record of this one's.
- `{"error":...}`: see `ToolRefusalError`."""

TOOL_REFUSAL: TypeAdapter[ToolRefusal] = TypeAdapter(ToolRefusal)


class ToolFailure(Model):
    """One change to an agent's `tools` that was not made: the template
    the entry is keyed by, and why. Every other change the edit asked was
    made."""

    template: str
    """The tool template, by id: the key of the entry the patch added,
    replaced or took."""
    reason: ToolRefusal
    """Why the entry is as it was: see `ToolRefusal`."""
