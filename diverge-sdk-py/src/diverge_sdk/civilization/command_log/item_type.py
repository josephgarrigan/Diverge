"""The kinds of item a command log holds, by name."""

from __future__ import annotations

from typing import Literal

from .item import Item

__all__ = ["ItemType", "of", "name"]

ItemType = Literal["command"]
"""One kind of `Item`, as its `type` names it. Snake case on the wire."""


def of(item: Item) -> ItemType:
    """The kind of `item`. The Rust's `ItemType::of`."""
    return item.type


def name(item_type: ItemType) -> str:
    """The kind's name, as `type` carries it on the wire. The Rust's
    `ItemType::name`: the word is the kind."""
    return item_type
