"""One entry of an agent's log, with its place and time."""

from __future__ import annotations

from typing import Annotated, ClassVar

from pydantic import Field

from diverge_sdk.civilization._flat import Flat
from diverge_sdk.civilization._time import UtcDateTime

from .item import Item

__all__ = ["ItemWrapper"]


class ItemWrapper(Flat):
    """One entry: its place in the log, when it was kept, and the `Item`
    it holds, the item's own members flattened beside the two of the
    log's, so an entry reads as the chunk or error it is with
    `logs_index` and `created` added.

    `logs_index` rather than `id`, because a tool call and a tool
    response carry an `id` of their own. `created` is nobody else's."""

    flattened: ClassVar[str] = "item"

    logs_index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The item's index: counts up by one per item of the agent's log,
    from `1`, and never repeats, whatever of the log was deleted. What
    the request's `logs_index_from` and `logs_index_to` span."""
    created: UtcDateTime
    """When the civilization kept the item. On the wire an RFC 3339 timestamp
    in UTC, `2026-09-21T15:04:05.123456Z`. What the request's
    `created_from` and `created_to` span."""
    item: Item
    """The item, its members beside these."""
