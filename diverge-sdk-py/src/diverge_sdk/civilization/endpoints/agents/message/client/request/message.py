"""What is asked of the agent: a chat message, or a structured
decision."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model
from diverge_sdk.shared.containers._content import ContentBlocks
from diverge_sdk.shared.containers.structured_decisions.question import Question

__all__ = ["Message", "MESSAGE", "Chat", "StructuredDecisions"]


class Chat(Model):
    """A chat message, which joins the agent's conversation."""

    type: Literal["chat"] = "chat"
    content: ContentBlocks
    """The message's content, in order."""


class StructuredDecisions(Model):
    """A structured decision: a prompt, and the questions asked of it.
    The agent's answers are no part of an unwatched request's answer:
    they are said in its run, and read in its log."""

    type: Literal["structured_decisions"] = "structured_decisions"
    content: ContentBlocks
    """The prompt's content, in order."""
    questions: list[Question]
    """The questions, in order: see `Question`."""


Message = Annotated[Chat | StructuredDecisions, Field(discriminator="type")]
"""What is asked, by its `type`, snake case.

The content of either is a list of MCP content blocks, in order, which
the civilization relays to the agent's container verbatim. The civilization reads
it first, and holds it to rules before anything is sent on; a request
that breaks one reaches nothing (see the response):

1. The agent's image declares the kind: `chat`, or
   `structured_decisions`.
2. A structured decision's questions are valid, as
   `shared.containers.structured_decisions.validate` states.
3. The content carries only what the image says it takes: a chat
   message's as `Modalities.lacking` states of the image's
   `chat.prompt_modalities`; a structured decision's content,
   instructions, options' descriptions and levels as
   `StructuredDecisions.lacking` states."""

MESSAGE: TypeAdapter[Chat | StructuredDecisions] = TypeAdapter(Message)
