"""The kinds of item a tool's log holds, by name."""

from __future__ import annotations

from typing import Literal

from .item import (
    ActiveItem,
    CallErrorItem,
    CallInterruptedItem,
    CallItem,
    CallResultItem,
    CommandItem,
    DeployedItem,
    ErrorItem,
    InactiveItem,
    NotificationItem,
    ReadErrorItem,
    ReadInterruptedItem,
    ReadItem,
    ReadResultItem,
    UndeployedItem,
)

__all__ = ["ItemType", "of", "name"]

ItemType = Literal[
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
    "notification",
    "error",
    "command",
]
"""One kind of `Item`, as its `type` names it: what a request's `type`
picks by. Snake case on the wire."""


def of(
    item: DeployedItem
    | ActiveItem
    | InactiveItem
    | UndeployedItem
    | CallItem
    | CallResultItem
    | CallErrorItem
    | CallInterruptedItem
    | ReadItem
    | ReadResultItem
    | ReadErrorItem
    | ReadInterruptedItem
    | NotificationItem
    | ErrorItem
    | CommandItem,
) -> ItemType:
    """The kind of `item`. The Rust's `ItemType::of`."""
    return item.type


def name(item_type: ItemType) -> str:
    """The kind's name, as `type` carries it on the wire. The Rust's
    `ItemType::name`: the word is the kind."""
    return item_type
