"""What tells one listed item from another."""

from __future__ import annotations

from collections.abc import Callable
from typing import Any, TypeVar

from typing_extensions import TypeAliasType

__all__ = ["Keyed", "Key"]

T = TypeVar("T")

Key = Any
"""A key: anything compared by value with `==` (a string, a number, a
tuple of keys, a model), so that a composite key such as a template and
an index is written as the pair it is."""

Keyed = TypeAliasType("Keyed", Callable[[T], Any], type_params=(T,))
"""A listed record's key, as a function of the record: what tells it
from every other item of its list, as the record carries it on the
wire, and the one thing a `Listing` matches by, so that a `Changed`
lands on the item it is about and a `Removed` takes out the right one.
A key is the members that never change while the item is listed; a
member an edit may change is not in it. Each record states its own,
beside its definition:

- an account: its credential's identity, else its name (an account
  has one or the other);
- a role, a daemon record, a provider's volume, an image: its name;
- a provider: its identity;
- an agent: its template and its index; an agent template or a tool
  template: its id;
- a tool: its template's id and its owner;
- a volume: its provider and its name, as `reference.Volume`;
- a postgres connection, an event: the daemon's number for it;
- a postgres compartment: itself, as its `Compartment` names it."""
