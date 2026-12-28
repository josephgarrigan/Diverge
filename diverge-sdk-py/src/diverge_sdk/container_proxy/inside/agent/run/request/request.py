"""What one run is asked."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model
from diverge_sdk.shared.containers._content import ContentBlocks
from diverge_sdk.shared.containers.enqueue.request.item import Chat as ItemChat
from diverge_sdk.shared.containers.enqueue.request.item import StructuredDecisions as ItemStructuredDecisions
from diverge_sdk.shared.containers.enqueue.request.message import Message
from diverge_sdk.shared.containers.structured_decisions.decision import Decision
from diverge_sdk.shared.containers.structured_decisions.question import Question

__all__ = ["Request", "REQUEST", "Chat", "StructuredDecisions", "Autonomous", "from_item"]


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
        """The request that carries `decision`."""
        return StructuredDecisions(key=decision.key, content=decision.content, questions=decision.questions)


class Autonomous(Model):
    """Nothing given: the program's own run."""

    type: Literal["autonomous"] = "autonomous"


Request = Annotated[Chat | StructuredDecisions | Autonomous, Field(discriminator="type")]
"""Start one run: on chat messages, on one structured decision, or on
nothing, the program's own. Tagged by `type`, snake case; the first two
are the `Item` an enqueue carries, as it carries them:

- `{"type":"chat","messages":[...]}`: one loop on these messages. The
  arguments are not here: they were registered once, and they never
  change. The messages are each loop's, because a container runs loops
  one after another (each resuming the conversation the last one left)
  and every one is asked something: one or more messages, in the order
  their batches carried them, each under the key its enqueue carried.
  The program joins them into ONE user turn (the content of every
  message, in order) and yields each message's user parts, under its own
  key, in order, as the stream's first chunks, before anything else it
  says.
- `{"type":"structured_decisions","key":...,"content":[...],"questions":[...]}`:
  one decision, the run's first. The program yields it back as the
  stream's first chunk, one `user_structured_decisions` under its key,
  and says its answers in one `structured_decisions_response` carrying
  the same key. Further decisions are enqueued onto such a run, and chat
  never is: each is echoed and answered under its own key, as the first,
  several at once where the program can and in any order. The run's last
  look ends the stream once nothing is queued, as a chat run's does.
- `{"type":"autonomous"}`: one loop on nothing it was given: a run the
  program asked for itself, by `Client.autonomous`. The program works
  from its own state, says what it does as any loop does, and ends the
  stream when it is done. Messages that arrive while it runs are
  enqueued onto it, as onto a chat run.

A program that cannot take what it is asked (a block of a kind it does
not take, a structured decision where its image declares none) answers a
`4xx`, in its own words, and the proxy answers everything the run was to
take with them."""

REQUEST: TypeAdapter[Chat | StructuredDecisions | Autonomous] = TypeAdapter(Request)
"""The request's reader and writer."""


def from_item(queued: ItemChat | ItemStructuredDecisions) -> Chat | StructuredDecisions | Autonomous:
    """The run an enqueued `Item` starts: what the queue hands over is a
    run's first two kinds, as it is. The Rust's `From<Item> for
    Request`."""
    if isinstance(queued, ItemChat):
        return Chat(messages=queued.messages)
    return StructuredDecisions(key=queued.key, content=queued.content, questions=queued.questions)
