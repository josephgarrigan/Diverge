"""What one enqueue hands the agent: chat messages, or one decision."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model

from ..._content import ContentBlocks
from ...structured_decisions.decision import Decision
from ...structured_decisions.question import Question
from .message import Message

__all__ = ["Item", "ITEM", "Chat", "StructuredDecisions"]


class Chat(Model):
    """Chat: a batch of messages, in order, each under its key."""

    type: Literal["chat"] = "chat"
    messages: list[Message]
    """The batch's messages, in order."""


class StructuredDecisions(Model):
    """One structured decision: see `Decision`, whose members are these,
    beside the tag."""

    type: Literal["structured_decisions"] = "structured_decisions"
    key: str
    """See `Decision.key`."""
    content: ContentBlocks
    """See `Decision.content`."""
    questions: list[Question]
    """See `Decision.questions`."""

    def decision(self) -> Decision:
        """The decision this carries."""
        return Decision(key=self.key, content=self.content, questions=self.questions)

    @staticmethod
    def of(decision: Decision) -> StructuredDecisions:
        """The item that carries `decision`."""
        return StructuredDecisions(key=decision.key, content=decision.content, questions=decision.questions)


Item = Annotated[Chat | StructuredDecisions, Field(discriminator="type")]
"""What an enqueue hands the agent, what a run inside the container is
started with, and what the program's own enqueue is handed: one or more
chat messages, or exactly one structured decision. Internally tagged by
`type`, snake case:
`{"type":"chat","messages":[...]}`,
`{"type":"structured_decisions","key":...,"content":[...],"questions":[...]}`.

The two are handed over differently, and the container proxy is what
tells them apart: see `Request`."""

ITEM: TypeAdapter[Chat | StructuredDecisions] = TypeAdapter(Item)
