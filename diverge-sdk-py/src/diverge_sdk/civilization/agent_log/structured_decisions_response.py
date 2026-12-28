"""An agent's answers to a structured decision, numbered and scored."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.error import JsonValue

from .answer import Answer

__all__ = ["StructuredDecisionsResponse"]


class StructuredDecisionsResponse(Model):
    """The answers the agent's program said, as the log keeps them: the
    chunk's own members, each answer with what the civilization made of it (a
    choice its `choice`, a score its `score`: see `Answer`) and the id
    the log gave them: the id of the decision they answer, where their
    `key` is one still open, by the rules `UserStructuredDecisions`
    states."""

    id: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The log's id for the response."""
    type: Literal["structured_decisions_response"] = "structured_decisions_response"
    """Always `structured_decisions_response`."""
    key: str | None = Field(default=None, exclude_if=is_none)
    """The key of the decision the program said it answers, as it said
    it. Absent where it said none."""
    decisions: dict[str, Answer]
    """Each question's answer, by the question's id, in the order the
    agent's program stated them."""
    meta: dict[str, JsonValue] | None = Field(default=None, alias="_meta", exclude_if=is_none)
    """The chunk's `_meta`, as it came."""
