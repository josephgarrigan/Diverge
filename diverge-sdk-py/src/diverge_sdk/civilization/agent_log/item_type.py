"""The kinds of item a log holds, by name."""

from __future__ import annotations

from typing import Any, Literal, cast

from pydantic import BaseModel

__all__ = ["ItemType", "of", "name"]

ItemType = Literal[
    "user_text_content",
    "user_image_content",
    "user_audio_content",
    "user_resource",
    "user_resource_link",
    "user_structured_decisions",
    "structured_decisions_response",
    "assistant_reasoning",
    "assistant_text_content",
    "assistant_image_content",
    "assistant_audio_content",
    "assistant_tool_call",
    "assistant_refusal",
    "tool_response",
    "notification",
    "error",
    "command",
    "deployed",
    "active",
    "inactive",
    "undeployed",
]
"""One kind of log item, as the `type` member of an `ItemWrapper` names
it: one per chunk the agent's run can stream, one for the errors, one
for the requests the agent's container put to the civilization, and four for
the run's life. What a request's `type` picks by."""


def of(item: BaseModel) -> ItemType:
    """The kind of `item`, one `Item`: its `type`, which every kind
    carries, a user part and a structured decision their chunk's. The
    Rust's `ItemType::of`."""
    chunk = getattr(item, "chunk", None)
    held = chunk if isinstance(chunk, BaseModel) else item
    return cast("ItemType", cast("Any", held).type)


def name(item_type: ItemType) -> str:
    """The kind's name, as `type` carries it on the wire. The Rust's
    `ItemType::name`: the word is the kind."""
    return item_type
