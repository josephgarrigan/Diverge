"""What narrows a list of remote civilizations."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.civilization.endpoints.civilizations.id import CivilizationId
from diverge_sdk.shared.permission.within import mixed

__all__ = ["Filter"]


class Filter(Model):
    """The filter over remote civilizations: every member optional, and every one
    given a condition a civilization passes or does not. In a list request it
    narrows what the civilization sends; in a grant it is how far the grant
    reaches. A filter with no member given passes every civilization.

    # Any one of, every one of

    A member that lists candidates matches a civilization that is any one of
    them. An empty list is absent, and matches every civilization."""

    ids: list[CivilizationId] = Field(default_factory=list[CivilizationId], exclude_if=is_empty)
    """Any one of these IDs."""
    issuers: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The remote at any one of these issuers."""
    creators: list[Creator] = Field(default_factory=list[Creator], exclude_if=is_empty)
    """Added by any one of these."""
    connected: bool | None = Field(default=None, exclude_if=is_none)
    """Whether this civilization has a connection open to it now: `true`, its
    `connections` above `0`; `false`, at `0`; absent, either."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among its tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """At least one of these among its tags."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """Added at or after this."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """Added at or before this."""

    def mixed(self) -> str | None:
        """As a grant's `within`: `ids` names records, and `all_tags` and
        `any_tags` are the tags. Every other member narrows. See
        `shared.permission.Only`."""
        return mixed([bool(self.ids)], bool(self.all_tags) or bool(self.any_tags))
