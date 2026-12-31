"""What a client's request frame carries for a message."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, is_none
from diverge_sdk.civilization import reference
from diverge_sdk.shared.containers._content import ContentBlocks
from diverge_sdk.shared.containers.structured_decisions.question import Question
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .message import Chat, Message, StructuredDecisions

__all__ = ["Frame", "FRAME", "ChatFrame", "StructuredDecisionsFrame", "of", "TAG", "encode", "decode"]


class ChatFrame(Model):
    """A message request whose `Message` is a chat message: the agent,
    then the message's `type` and members, flattened, then the frame's
    own."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    agent: reference.Agent
    """The agent: one of this civilization's, by its name, as its create
    gave it, or by its template and its index, which name it once and
    for all. See `reference.Agent`."""
    type: Literal["chat"] = "chat"
    content: ContentBlocks
    """The message's content, in order."""
    watch: bool | None = Field(default=None, exclude_if=is_none)
    """Whether to watch: `True` has the answer be the part of the
    agent's log that is the request's, as the response states. Absent
    or `False`, the answer is the request's fate alone."""

    @property
    def message(self) -> Chat:
        """What is asked, as the `Message` it is."""
        return Chat(content=self.content)


class StructuredDecisionsFrame(Model):
    """A message request whose `Message` is a structured decision: the
    agent, then the message's `type` and members, flattened, then the
    frame's own."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    agent: reference.Agent
    """The agent: see `ChatFrame.agent`."""
    type: Literal["structured_decisions"] = "structured_decisions"
    content: ContentBlocks
    """The prompt's content, in order."""
    questions: list[Question]
    """The questions, in order: see `Question`."""
    watch: bool | None = Field(default=None, exclude_if=is_none)
    """Whether to watch: see `ChatFrame.watch`."""

    @property
    def message(self) -> StructuredDecisions:
        """What is asked, as the `Message` it is."""
        return StructuredDecisions(content=self.content, questions=self.questions)


Frame = Annotated[ChatFrame | StructuredDecisionsFrame, Field(discriminator="type")]
"""Ask the civilization to ask an agent something.

The agent is named as `reference.Agent` states. What is asked is the
frame's `type` and the members of that kind, beside its own: see
`Message`, flattened in. What the agent makes of a block it is sent is
its image's; an image that cannot take one refuses the whole request,
and the scope's error carries its words. Unwatched, the one answer comes
when the request's fate is known, which may be long after the ask;
watched, the answer is the items of the agent's log that are the
request's. Nothing times it out, and nothing takes the request back."""

FRAME: TypeAdapter[ChatFrame | StructuredDecisionsFrame] = TypeAdapter(Frame)


def of(
    agent: reference.Agent,
    message: Message,
    watch: bool | None = None,
    relay: Relay | None = None,
    justification: str | None = None,
) -> ChatFrame | StructuredDecisionsFrame:
    """The frame that asks `agent` `message`: the Rust's struct, built
    from its members."""
    if isinstance(message, Chat):
        return ChatFrame(justification=justification, relay=relay, agent=agent, content=message.content, watch=watch)
    return StructuredDecisionsFrame(
        justification=justification,
        relay=relay,
        agent=agent,
        content=message.content,
        questions=message.questions,
        watch=watch,
    )


TAG = 3
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: ChatFrame | StructuredDecisionsFrame) -> bytes:
    """The tag, then the frame as JSON, as the enqueue is on the
    provider's wire: the content is MCP's, and MCP is JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> ChatFrame | StructuredDecisionsFrame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(FRAME, rest)
