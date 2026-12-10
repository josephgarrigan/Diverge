"""Coalescing a stream of chunks."""

from __future__ import annotations

from .assistant_reasoning_chunk import AssistantReasoningChunk
from .assistant_refusal_chunk import AssistantRefusalChunk
from .assistant_text_content_chunk import AssistantTextContentChunk
from .assistant_tool_call_chunk import AssistantToolCallChunk
from .chunk import AgenticLoopChunk

__all__ = ["push"]


def push(chunks: list[AgenticLoopChunk], chunk: AgenticLoopChunk) -> None:
    """Push one chunk onto `chunks`, coalescing the streamed kinds.

    A stream delivers reasoning, text, refusals and tool-call arguments
    in fragments; a record of the stream does not have to keep the
    fragment boundaries. The text kinds merge by ADJACENCY: a chunk
    arriving directly behind one of the same kind is pushed onto it, so
    consecutive fragments become one chunk and a run broken by any other
    kind stays broken, as it was on the wire.

    Tool calls merge by IDENTITY, searched backwards through the whole
    record: a fragment's home is the most recent chunk with the same `id`
    on the same thread, wherever it is. A model streaming several calls
    at once interleaves their fragments, so the home may not be the last
    element, and there is no boundary to stop at, because ids are unique
    across a run: an id seen again IS the same call.

    Nothing merges across threads: every merge also requires equal
    `parent_tool_call_id`. Nothing else merges at all: images, audio,
    tool results, notifications, and a message's user parts, each
    part whole."""
    last = chunks[-1] if chunks else None
    if (
        (isinstance(last, AssistantReasoningChunk) and isinstance(chunk, AssistantReasoningChunk))
        or (isinstance(last, AssistantTextContentChunk) and isinstance(chunk, AssistantTextContentChunk))
        or (isinstance(last, AssistantRefusalChunk) and isinstance(chunk, AssistantRefusalChunk))
    ) and last.parent_tool_call_id == chunk.parent_tool_call_id:
        last.push(chunk)  # type: ignore[arg-type]
        return
    if isinstance(chunk, AssistantToolCallChunk):
        _push_tool_call(chunks, chunk)
        return
    chunks.append(chunk)


def _push_tool_call(chunks: list[AgenticLoopChunk], chunk: AssistantToolCallChunk) -> None:
    """The tool-call merge: backwards through everything, onto the most
    recent fragment with the same `id` on the same thread; a new chunk if
    there is none."""
    for existing in reversed(chunks):
        if (
            isinstance(existing, AssistantToolCallChunk)
            and existing.id == chunk.id
            and existing.parent_tool_call_id == chunk.parent_tool_call_id
        ):
            existing.push(chunk)
            return
    chunks.append(chunk)
