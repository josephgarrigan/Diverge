"""A batch of messages for the agent."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

from ..._content import ContentBlocks
from ...structured_decisions.question import Question
from .item import Chat, StructuredDecisions
from .message import Message

__all__ = ["Request", "REQUEST", "ChatRequest", "StructuredDecisionsRequest", "item", "encode", "decode"]

U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class ChatRequest(Model):
    """A request handing over chat: the index, then `Chat`'s members."""

    index: U64
    """This request's place among the requests of its run scope: `0`
    for the first, one more for each after, shared by chat and
    decisions."""
    type: Literal["chat"] = "chat"
    messages: list[Message]
    """The batch's messages, in order."""


class StructuredDecisionsRequest(Model):
    """A request handing over one decision: the index, then
    `StructuredDecisions`' members."""

    index: U64
    """This request's place among the requests of its run scope: see
    `ChatRequest.index`."""
    type: Literal["structured_decisions"] = "structured_decisions"
    key: str
    """See `Decision.key`."""
    content: ContentBlocks
    """See `Decision.content`."""
    questions: list[Question]
    """See `Decision.questions`."""


Request = Annotated[ChatRequest | StructuredDecisionsRequest, Field(discriminator="type")]
"""Send a batch of messages to the agent, or one decision: the `index`,
then the `Item`'s members, flat beside it.

With no loop running, a chat batch starts one, and is its input. With
one running, the batch is QUEUED, not injected: the turn in flight
always runs to completion, and the agent picks the batch up at a seam
of its own choosing. Nothing about this interrupts anything, ever.

**The content is MCP's.** Each message is a list of content blocks, in
order, each as MCP's own `ContentBlock` states it. What an agent's
image makes of a block is its own; an image that cannot take one
refuses the whole batch, in its own words, and a message with no block
is refused too.

**The answer says what became of it.** One frame, then the finish, for
the whole batch: `delivered` when the agent's program has every message
of it, and an error when the agent refused the batch or no run could
start on it. Nothing withdraws a batch once sent.

**The order is the batch's.** Nothing reorders the messages: the
program joins them in order, as one user turn.

**Chat, or a decision.** The two never share a run. A decision with no
run open starts one of its own; with a run a decision started open, it
is queued onto it, as chat is onto a chat run, and the agent's program
answers it beside the others, several at once where it can and in any
order; with any other run open, it waits for that run to end. Chat
waits in the same way for a run a decision started. Neither passes what
is ahead of it.

**The index.** A caller numbers its requests on one run scope from
`0`, one more each, chat and decisions alike, and the proxy hands the
items over strictly in that order: one that arrives ahead of an index
not yet seen waits for it."""

REQUEST: TypeAdapter[ChatRequest | StructuredDecisionsRequest] = TypeAdapter(Request)


def item(request: ChatRequest | StructuredDecisionsRequest) -> Chat | StructuredDecisions:
    """What the request hands over: its `Item`, less the index."""
    if isinstance(request, ChatRequest):
        return Chat(messages=request.messages)
    return StructuredDecisions(key=request.key, content=request.content, questions=request.questions)


def encode(request: ChatRequest | StructuredDecisionsRequest) -> bytes:
    """Its JSON, and nothing in front of it. The tag that says which
    request this is belongs to whichever frame carries it."""
    return json(request, REQUEST)


def decode(data: bytes) -> ChatRequest | StructuredDecisionsRequest:
    """The request out of its JSON."""
    return value_of(REQUEST, data)
