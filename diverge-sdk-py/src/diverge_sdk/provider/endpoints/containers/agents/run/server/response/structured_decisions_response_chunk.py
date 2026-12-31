"""The structured decisions response chunk."""

from __future__ import annotations

from typing import Literal

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.containers.structured_decisions.answer import Answer

from ._mcp import Meta

__all__ = ["StructuredDecisionsResponseChunk", "StructuredDecisionsResponseChunkType"]

StructuredDecisionsResponseChunkType = Literal["structured_decisions_response"]
"""`StructuredDecisionsResponseChunk`'s discriminator."""


class StructuredDecisionsResponseChunk(Model):
    """The agent's answers to a structured decision: one `Answer` for
    each question, keyed by the question's id, each of the kind its
    question is. Whole, never a delta: a decision is answered at once.

    Its `key` is the decision's it answers, as the decision carried it:
    what ties the two, since a run a decision started takes more
    decisions, and the program answers them in any order. It is said
    before that run ends, and in no later one. With no `key`,
    or one no unanswered decision of its run carried, it answers none, and the
    civilization's log keeps it as answers no decision asked for."""

    type: StructuredDecisionsResponseChunkType = "structured_decisions_response"
    """The discriminator. See `AgenticLoopChunk`."""
    key: str | None = Field(default=None, exclude_if=is_none)
    """The key of the decision answered. Absent, it answers none."""
    decisions: dict[str, Answer]
    """Each question's answer, by the question's id."""
    meta: Meta | None = Field(default=None, alias="_meta", exclude_if=is_none)
    """MCP's `_meta` extension bag."""
