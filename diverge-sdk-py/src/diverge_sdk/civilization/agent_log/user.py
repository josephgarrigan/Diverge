"""One user part of a message, and who sent the message."""

from __future__ import annotations

from typing import ClassVar

from diverge_sdk.civilization._flat import Flat
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.provider.endpoints.containers.agents.run.server.response import AgenticLoopChunk

__all__ = ["User"]


class User(Flat):
    """One user part the run streamed (a text, an image, an audio, a
    resource or a resource link of a message that landed) with who sent
    the message beside it. The part's own members are flattened here,
    so the item reads as the chunk it is with `sender` added; which
    message the part belongs to, its own `key` says.

    # The sender

    `sender` is one `Creator`: the client, for a message it sent with
    `agents.message`; the agent or the tool, for one sent through the
    civilization. Nothing but a user part has a sender.

    # The key

    A part kept here has its `key`, always: the civilization found its sender
    by it. A user part with no key, or under a key of no message enqueued
    on that run, is kept as any other chunk is, with no `sender`."""

    flattened: ClassVar[str] = "chunk"

    sender: Creator
    """Who sent the message this part is of."""
    chunk: AgenticLoopChunk
    """The part, as the run streamed it: one of the five `user_*`
    chunks, its members beside `sender`."""
