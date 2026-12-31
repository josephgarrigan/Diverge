"""The tool response chunk."""

from __future__ import annotations

from typing import Any, Literal

from mcp_types import ContentBlock
from pydantic import Field, SerializerFunctionWrapHandler, model_serializer

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.containers._content import ContentBlocks
from diverge_sdk.shared.error import JsonValue

from ._mcp import Meta

__all__ = ["ToolResponseChunk", "ToolResponseChunkType"]

ToolResponseChunkType = Literal["tool_response"]
"""`ToolResponseChunk`'s discriminator."""


def _no_content() -> list[ContentBlock]:
    return []


class ToolResponseChunk(Model):
    """The result of one tool call.

    Arrives whole, unlike the assistant chunks: a tool either returned or
    it did not, so there is nothing to stream in pieces. It is said in the
    run its call was made in, and in no later one.

    The result is MCP's own `CallToolResult`, flattened, so what an MCP
    server returned passes through verbatim (content blocks, structured
    content, `isError` and `_meta` included) rather than being
    re-encoded into a shape of ours that would lose some of it. Its
    members follow the chunk's own, in rmcp's order: `resultType`,
    `content`, `structuredContent`, `isError`, `_meta`."""

    type: ToolResponseChunkType = "tool_response"
    """The discriminator. See `AgenticLoopChunk`."""
    parent_tool_call_id: str | None = Field(default=None, exclude_if=is_none)
    """The tool call whose sub-agent produced this chunk; absent on the
    main thread. A nested sub-agent names its IMMEDIATE spawning call,
    so depth is a chain of ids a caller can follow."""
    id: str
    """The call this answers.

    Ours, not MCP's: a `CallToolResult` carries no id at all, because in
    MCP it is the payload of a JSON-RPC response and the request id does
    the correlating from the envelope. A stream has no envelope, and
    results may arrive in a different order than the calls were made, so
    the link has to be here."""
    result_type: str | None = Field(default=None, alias="resultType", exclude_if=is_none)
    """MCP's result type discriminator: absent on results from protocol
    versions that do not carry it, which read as `"complete"`."""
    content: ContentBlocks = Field(default_factory=_no_content)
    """The content the tool returned: text, images and the rest."""
    structured_content: JsonValue = Field(default=None, alias="structuredContent")
    """The structured result, any JSON value. An explicit `null` is kept
    distinct from an absent member: absent unless it was given."""
    is_error: bool | None = Field(default=None, alias="isError", exclude_if=is_none)
    """Whether the result is an error."""
    meta: Meta | None = Field(default=None, alias="_meta", exclude_if=is_none)
    """MCP's `_meta`, of the result."""

    @model_serializer(mode="wrap")
    def _serialize(self, handler: SerializerFunctionWrapHandler) -> Any:
        """`structuredContent` written only where it was given."""
        out = handler(self)
        if isinstance(out, dict) and "structured_content" not in self.model_fields_set:
            out.pop("structuredContent", None)  # type: ignore[union-attr]
            out.pop("structured_content", None)  # type: ignore[union-attr]
        return out  # type: ignore[no-any-return]
