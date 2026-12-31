"""One account, as the civilization holds it."""

from __future__ import annotations


from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.authorizer.authorizer import Authorizer
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.shared.identity import Identity

__all__ = ["Account", "key"]


def _not(value: bool) -> bool:
    """`skip_serializing_if = "std::ops::Not::not"`: skipped when
    false."""
    return not value


class Account(Model):
    """One account: its identity, what it is for, its authorizer,
    whether a client is connected as it now, its tags, when it was
    created and by whom, and whether the civilization's configuration names it
    an administrator. A list sends them oldest created first.

    An administrator is an account like any other, but that every request
    of its is authorized, whatever its authorizer, and it is not deleted. The
    civilization settles which accounts are administrators at its start, from
    its configuration: an identity named there with no account is given
    one, its authorizer `"none"`, and an account no longer named is an
    administrator no more, and otherwise as it was: what its own
    authorizer allows is all it may do."""

    identity: Identity
    """The identity the account is: the `(issuer, subject)` a client's
    token establishes."""
    description: str | None = Field(default=None, exclude_if=is_none)
    """What the account is for, as its create or edit said. Absent,
    none."""
    authorizer: Authorizer
    """What authorizes every request it puts to the civilization: see
    `authorizer`. Of an administrator, what will once it is one no more."""
    connected: bool
    """Whether a client is connected as it now."""
    last_connected: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """When that last changed: the time the first connection now up was
    made, if one is; the time the last one ended, if not; absent for an
    account never connected as."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Its tags, sorted bytewise: what `tag` put on it and `untag` has
    not taken off. Absent when empty."""
    created: UtcDateTime
    """When it was made, an RFC 3339 timestamp in UTC."""
    creator: Creator | None = Field(default=None, exclude_if=is_none)
    """Who created it: one `Creator`, the direct maker. Absent for one
    the civilization made itself, for an administrator its configuration names."""
    admin: bool = Field(default=False, exclude_if=_not)
    """Whether the civilization's configuration names the identity an
    administrator. Absent, `False`."""


def key(account: Account) -> tuple[str, str]:
    """Keyed by the identity, which does not change while it is listed:
    see `shared.listing.Keyed`."""
    return (account.identity.issuer, account.identity.subject)
