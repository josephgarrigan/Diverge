"""What narrows a list of accounts."""

from __future__ import annotations


from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.permission.within import mixed

__all__ = ["Filter"]


def _not(value: bool) -> bool:
    """`skip_serializing_if = "std::ops::Not::not"`: skipped when
    false."""
    return not value


class Filter(Model):
    """The filter over accounts: every member optional, and every one
    given a condition an account passes or does not. In a list request
    it is flattened into the request and narrows what the civilization sends.
    A filter with no member given passes every account.

    # Any one of, every one of

    A member that lists candidates matches an account that is any one of
    them, holds any one of them, or was made by any one of them;
    `all_tags` an account that carries every one of them, `any_tags` one
    that carries any one of them. An empty list is absent, and matches
    every account."""

    identities: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """Any one of these identities."""
    own: bool = Field(default=False, alias="self", exclude_if=_not)
    """`True`: only the account the request is served for. As a grant's
    `within`, the account that holds the grant, so a role may allow each
    account what it does to itself, and nothing over any other. Absent, `False`, and every account. `self`
    on the wire."""
    roles: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Holding any one of these roles, by name."""
    connected: bool | None = Field(default=None, exclude_if=is_none)
    """Whether a client is connected as it now: `True`, or none, `False`;
    absent, either."""
    creators: list[Creator] = Field(default_factory=list[Creator], exclude_if=is_empty)
    """Made by any one of these, directly: see `creator.Creator`. Absent
    when empty, and then made by anybody."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among the account's tags, as `tag` put them.
    Absent when empty, and then any tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these among the account's tags; with `all_tags`, both
    hold. Absent when empty, and then any tags."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The earliest `created` to list, inclusive; absent, no earliest."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest `created` to list, inclusive; absent, no latest."""

    def mixed(self) -> str | None:
        """As a grant's `within`: `identities` and `self` name records,
        and `all_tags` and `any_tags` are the tags. Every other member
        narrows. See `shared.permission.Only`."""
        return mixed([bool(self.identities), self.own], bool(self.all_tags) or bool(self.any_tags))
