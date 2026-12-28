"""The list a consumer keeps, and the fold that keeps it current."""

from __future__ import annotations

from collections.abc import Callable
from typing import Any, Generic, TypeVar

from .change import Added, Change, Changed, Removed

__all__ = ["Listing"]

T = TypeVar("T")


class Listing(Generic[T]):
    """A list as it stands: what a consumer of a list stream holds.

    The listing IS its items: it is written as JSON as the bare list
    (`json()`), with no wrapper object naming a member that could only
    ever hold one thing. It is also the shape a consumer materializes:
    applying what the stream tells means editing this list, so what a
    consumer holds and what a stream delivers are the same type."""

    __slots__ = ("key", "items")

    key: Callable[[T], Any]
    """What tells one item from another: see `Keyed`."""
    items: list[T]
    """The items, in the order the stream listed them: the civilization's
    lists oldest first, events by id. An empty listing is an empty
    list, never absent."""

    def __init__(self, key: Callable[[T], Any], items: list[T] | None = None) -> None:
        self.key = key
        self.items = [] if items is None else items

    def push(self, change: Change[T]) -> None:
        """Fold one `Change` into this list.

        This is THE fold. Every holder of a materialized listing
        applies what a stream tells the same way, so that two consumers
        fed the same stream cannot disagree about what it meant. The
        rules:

        1. `Added` and `Changed` are one act: the item whose key
           matches is replaced in place, else the item is appended. The
           wire distinction is information for the consumer; the list
           that results is the same either way, which is what makes the
           fold indifferent to replay. An event whose count was raised
           is `Changed` with the whole record, so replacing it IS the
           increment.
        2. `Removed`: the item whose key matches is taken out; none
           matching is nothing.
        3. `Listed`: nothing. The fold keeps no word of whether the
           listing is whole, since the type is the list and nothing
           else; a consumer that waits for the word reads it off the
           stream before folding.

        Nothing here raises, and no ordering is assumed."""
        if isinstance(change, (Added, Changed)):
            self._place(change.item)
        elif isinstance(change, Removed):
            self._take(self.key(change.item))

    def json(self) -> list[T]:
        """The bare list, which is how a listing is written."""
        return self.items

    def _place(self, item: T) -> None:
        key = self.key(item)
        for at, held in enumerate(self.items):
            if self.key(held) == key:
                self.items[at] = item
                return
        self.items.append(item)

    def _take(self, key: Any) -> None:
        for at, held in enumerate(self.items):
            if self.key(held) == key:
                del self.items[at]
                return
