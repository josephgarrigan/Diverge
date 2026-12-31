"""What a listing tells."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Generic, TypeVar

from typing_extensions import TypeAliasType

__all__ = ["Change", "Added", "Changed", "Removed", "Listed"]

T = TypeVar("T")


@dataclass(frozen=True)
class Added(Generic[T]):
    """The item is listed now, and was not."""

    item: T


@dataclass(frozen=True)
class Changed(Generic[T]):
    """The item is listed still, and differs from what was last sent."""

    item: T


@dataclass(frozen=True)
class Removed(Generic[T]):
    """The item is listed no more: as it was last sent."""

    item: T


@dataclass(frozen=True)
class Listed:
    """Every item listed when the scope opened has been sent."""


Change = TypeAliasType("Change", "Added[T] | Changed[T] | Removed[T] | Listed", type_params=(T,))
"""One thing a listing tells: an item come to be listed, one listed
that differs from what was last sent, one that ceased to be
listed, or the word that the listing as it stood is sent. A list
stream's frames are these, each over the family's own record,
beside the two answers that end a scope - unauthorized, and a
failure - which tell a listing nothing; every list `Frame` turns
itself into one by its `change`, and the server side of a list
diffs a listing into them."""
