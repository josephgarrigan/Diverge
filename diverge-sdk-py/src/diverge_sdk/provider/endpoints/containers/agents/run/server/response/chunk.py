"""The agentic loop chunk: the unit of a streaming response."""

from __future__ import annotations

from typing import TYPE_CHECKING, Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk.shared.mcp import meta as mcp_meta

from .assistant_audio_content_chunk import AssistantAudioContentChunk
from .assistant_image_content_chunk import AssistantImageContentChunk
from .assistant_reasoning_chunk import AssistantReasoningChunk
from .assistant_refusal_chunk import AssistantRefusalChunk
from .assistant_text_content_chunk import AssistantTextContentChunk
from .assistant_tool_call_chunk import AssistantToolCallChunk
from .notification_chunk import NotificationChunk
from .structured_decisions_response_chunk import StructuredDecisionsResponseChunk
from .tool_response_chunk import ToolResponseChunk
from .user_audio_content_chunk import UserAudioContentChunk
from .user_image_content_chunk import UserImageContentChunk
from .user_resource_chunk import UserResourceChunk
from .user_resource_link_chunk import UserResourceLinkChunk
from .user_structured_decisions_chunk import UserStructuredDecisionsChunk
from .user_text_content_chunk import UserTextContentChunk

if TYPE_CHECKING:
    from diverge_sdk.shared.mcp.attestation.caller import Caller

__all__ = ["AgenticLoopChunk", "AGENTIC_LOOP_CHUNK", "attest"]

AgenticLoopChunk = Annotated[
    AssistantReasoningChunk
    | AssistantTextContentChunk
    | AssistantImageContentChunk
    | AssistantAudioContentChunk
    | AssistantToolCallChunk
    | AssistantRefusalChunk
    | ToolResponseChunk
    | UserTextContentChunk
    | UserImageContentChunk
    | UserAudioContentChunk
    | UserResourceChunk
    | UserResourceLinkChunk
    | UserStructuredDecisionsChunk
    | StructuredDecisionsResponseChunk
    | NotificationChunk,
    Field(discriminator="type"),
]
"""One chunk of a streaming agentic loop.

Each chunk is ONE event, not a struct of mostly-absent optionals. A
consumer learns what happened by matching, rather than by inspecting
which fields happen to be set.

Untagged, discriminated by payload. serde adds no tag of its own;
instead every variant's payload carries a `type` member whose value no
other variant can produce, so a wrong value fails to read instead of
arriving as data nobody checks. So the wire shape is the event itself
rather than a wrapper around one, and reading is still unambiguous: the
`type` constants do the work a tag would, without a level of nesting.

Sub-agents. An upstream that delegates to sub-agents produces chunks on
more than one thread. The six assistant chunks and the tool response
carry `parent_tool_call_id` for that: absent, the chunk is the main
thread's; present, it is the id of the tool call whose sub-agent
produced it. A nested sub-agent names its IMMEDIATE spawner, so depth is
a chain of ids. The other chunks are the run's, not any thread's.

User parts. A message of the caller's is not one chunk but its parts:
one chunk per content block, in the message's order, each carrying the
message's `key`; see `user_parts`.

Structured decisions. A run a structured decision starts is not a
conversation's turn but questions and answers: its first chunk is the
decision as it landed, one `UserStructuredDecisionsChunk`, each decision
enqueued onto it is one more as the program takes it, and each is
answered in one `StructuredDecisionsResponseChunk` carrying the
decision's key, several open at once where the program can, and
answered in any order.

Who spoke, under `_meta`. Every kind of chunk has a `_meta` at its top
level, and the civilization sets the key of `shared.mcp` on each as it keeps
the stream, by `attest`: the speaking agent, with its image."""

AGENTIC_LOOP_CHUNK: TypeAdapter[AgenticLoopChunk] = TypeAdapter(AgenticLoopChunk)


def attest(chunk: AgenticLoopChunk, agent: Caller) -> None:
    """Set the key of `shared.mcp` on this chunk's `_meta`, whichever
    kind it is (made when the chunk carried none): the speaking agent,
    as the caller it is, with its image, in place of whatever was under
    the key and beside everything else. The Rust's
    `AgenticLoopChunk::attest`."""
    if chunk.meta is None:
        chunk.meta = {}
    mcp_meta.attest(chunk.meta, agent)
