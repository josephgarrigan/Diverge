"""One role, as the civilization holds it."""

from __future__ import annotations


from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.civilization.endpoints.accounts.reference import Reference
from diverge_sdk.civilization.grant.grant import Grant

__all__ = ["Role", "key"]


class Role(Model):
    """One role: its name, what it is for, its grants, the accounts that
    hold it, its tags, when it was created and by whom. A list sends them
    oldest created first."""

    name: str
    """The name."""
    description: str | None = Field(default=None, exclude_if=is_none)
    """What the role is for, as its create or edit said. Absent, none."""
    grants: list[Grant] = Field(default_factory=list[Grant], exclude_if=is_empty)
    """The grants, as the create or the last edit gave them, in that
    order: see `Grant`. Absent when empty, and then the role allows
    nothing."""
    accounts: list[Reference] = Field(default_factory=list[Reference], exclude_if=is_empty)
    """The accounts that hold it, in no order: see `accounts.Reference`.
    Absent when empty."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Its tags, sorted bytewise: what `tag` put on it and `untag` has
    not taken off. Absent when empty."""
    created: UtcDateTime
    """When the create made it, an RFC 3339 timestamp in UTC."""
    creator: Creator
    """Who created it: one `Creator`, the direct maker."""


def key(role: Role) -> str:
    """Keyed by the name: see `shared.listing.Keyed`."""
    return role.name
