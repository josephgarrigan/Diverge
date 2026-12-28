"""What narrows a list of roles."""

from __future__ import annotations


from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.civilization.endpoints.accounts.reference import Reference
from diverge_sdk.shared.permission.within import mixed

__all__ = ["Filter"]


class Filter(Model):
    """The filter over roles: every member optional, and every one given
    a condition a role passes or does not. In a list request it is
    flattened into the request and narrows what the civilization sends. A
    filter with no member given passes every role.

    # Any one of, every one of

    A member that lists candidates matches a role that is any one of
    them, is held by any one of them, or was made by any one of them;
    `all_tags` a role that carries every one of them, `any_tags` one that
    carries any one of them. An empty list is absent, and matches every
    role."""

    names: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these names."""
    accounts: list[Reference] = Field(default_factory=list[Reference], exclude_if=is_empty)
    """Held by any one of these accounts: see `accounts.Reference`."""
    creators: list[Creator] = Field(default_factory=list[Creator], exclude_if=is_empty)
    """Made by any one of these, directly: see `creator.Creator`. Absent
    when empty, and then made by anybody."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among the role's tags, as `tag` put them.
    Absent when empty, and then any tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these among the role's tags; with `all_tags`, both
    hold. Absent when empty, and then any tags."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The earliest `created` to list, inclusive; absent, no earliest."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest `created` to list, inclusive; absent, no latest."""

    def mixed(self) -> str | None:
        """As a grant's `within`: `names` names records, and `all_tags`
        and `any_tags` are the tags. Every other member narrows. See
        `shared.permission.Only`."""
        return mixed([bool(self.names)], bool(self.all_tags) or bool(self.any_tags))
