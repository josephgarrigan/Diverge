"""The user structured decisions chunk."""

from __future__ import annotations

from typing import Literal

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.containers._content import ContentBlocks
from diverge_sdk.shared.containers.structured_decisions.decision import Decision
from diverge_sdk.shared.containers.structured_decisions.question import Question

from ._mcp import Meta

__all__ = ["UserStructuredDecisionsChunk", "UserStructuredDecisionsChunkType"]

UserStructuredDecisionsChunkType = Literal["user_structured_decisions"]
"""`UserStructuredDecisionsChunk`'s discriminator."""


class UserStructuredDecisionsChunk(Model):
    """A structured decision of the caller's, landing: the whole
    `Decision` (its key, its content, its questions) as the program takes
    it: the first chunk of the run it starts, or said when the program
    takes one enqueued onto that run. One chunk, where a chat message is
    one per content block: a decision is asked whole. The key is what the
    log credits its sender by, as a user part's is, and what the
    decision's answer carries back.

    The decision's members are flattened in, after the `type`; `decision`
    gives them back as the `Decision` they are."""

    type: UserStructuredDecisionsChunkType = "user_structured_decisions"
    """The discriminator. See `AgenticLoopChunk`."""
    key: str
    """The decision's key. See `Decision.key`."""
    content: ContentBlocks
    """The prompt's content, in order. See `Decision.content`."""
    questions: list[Question]
    """The questions, in order. See `Decision.questions`."""
    meta: Meta | None = Field(default=None, alias="_meta", exclude_if=is_none)
    """MCP's `_meta` extension bag."""

    @property
    def decision(self) -> Decision:
        """The flattened decision, as the `Decision` it is."""
        return Decision(key=self.key, content=self.content, questions=self.questions)
