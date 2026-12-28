"""What narrows a list of agent templates."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator import Creator
from diverge_sdk.shared.permission.within import mixed

__all__ = ["Filter"]


class Filter(Model):
    """The filter over agent templates: every member optional, and every
    one given a condition a template passes or does not. In a list request
    it is flattened into the request and narrows what the civilization sends;
    in a grant's `within` it is read as a test (`ids` names records,
    `all_tags` and `any_tags` are the tags, every other member narrows).
    A filter with no member given passes every template.

    A member that lists candidates matches a template that is any one of
    them, or was made by any one of them; `all_tags` a template that
    carries every one of them, `any_tags` one that carries any one of
    them. An empty list is absent, and matches every template."""

    ids: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these ids."""
    creators: list[Creator] = Field(default_factory=list[Creator], exclude_if=is_empty)
    """Made by any one of these, directly: see `civilization.creator.Creator`.
    Absent when empty, and then made by anybody."""
    in_use: bool | None = Field(default=None, exclude_if=is_none)
    """Whether some agent of the caller's was made from it (what a
    `delete` answers `in_use` for), `True`, or none, `False`; absent,
    either."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among the template's tags, as `tag` put them.
    Absent when empty, and then any tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these among the template's tags; with `all_tags`, both
    hold. Absent when empty, and then any tags."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The earliest `created` to list, inclusive; absent, no earliest."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest `created` to list, inclusive; absent, no latest."""

    def mixed(self) -> str | None:
        """As a grant's `within`: `ids` names records, and
        `all_tags` and `any_tags` are the tags. Every other member
        narrows. See `shared.permission.Only`."""
        return mixed([bool(self.ids)], bool(self.all_tags) or bool(self.any_tags))
