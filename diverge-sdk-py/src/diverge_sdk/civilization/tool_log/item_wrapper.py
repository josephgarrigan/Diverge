"""One entry of a tool's log, with its place and time."""

from __future__ import annotations

from typing import Annotated, ClassVar

from pydantic import Field

from diverge_sdk.civilization._flat import Flat
from diverge_sdk.civilization._time import UtcDateTime

from .item import Item

__all__ = ["ItemWrapper"]


class ItemWrapper(Flat):
    """One entry: its place in the log, when it was kept, and the `Item`
    it holds, the item's own members, `type` among them, flattened
    beside the log's two."""

    flattened: ClassVar[str] = "item"

    logs_index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The item's index: counts up by one per item of the tool's log,
    from `1`, and never repeats, whatever of the log was deleted. What a
    request's `logs_index_from` and `logs_index_to` span, and what an answer names its ask by."""
    created: UtcDateTime
    """When the civilization kept the item, an RFC 3339 timestamp in UTC. What
    a request's `created_from` and `created_to` span."""
    item: Item
    """The item, its members beside these."""
