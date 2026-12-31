"""The kinds of item a log holds, by name, across every book."""

from __future__ import annotations

from typing import Literal

__all__ = ["ItemType", "name"]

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
    "deployed",
    "active",
    "inactive",
    "undeployed",
    "call",
    "call_result",
    "call_error",
    "call_interrupted",
    "read",
    "read_result",
    "read_error",
    "read_interrupted",
    "command",
]
"""One kind of item, by the name its `type` carries: every name an
`agent_log`, a `tool_log` or a `command_log` item has. A name both
books have — `deployed`, `active`, `inactive`, `undeployed`, `error`,
`notification`, `command` — picks that kind in whichever book is read;
a name the book read does not have matches nothing."""


def name(kind: ItemType) -> str:
    """The kind's name, as `type` carries it on the wire: the kind
    itself, which is its name."""
    return kind
