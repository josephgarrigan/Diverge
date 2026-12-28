"""What narrows a list of tools."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator import Creator
from diverge_sdk.civilization.reference.owner import Owner
from diverge_sdk.shared.containers.info.mode import Mode
from diverge_sdk.shared.containers.info.scope import Scope
from diverge_sdk.shared.permission.tools.key import Key
from diverge_sdk.shared.permission.within import mixed

__all__ = ["Filter"]


class Filter(Model):
    """The filter over tools: every member optional, and every
    one given a condition a tool passes or does not. In a list request it
    is flattened into the request and narrows what the civilization sends; in a
    grant's `within` it is read as a test (`tools` names records,
    `all_tags` and `any_tags` are the tags, every other member narrows).
    A filter with no member given passes every tool.

    A member that lists candidates matches a tool that is of any one of
    them, owned by any one of them, was made by any one of them, or is of
    any one of their modes or scopes; `agents` a tool every one of them
    has; `all_tags` a tool that carries every one of them,
    `any_tags` one that carries any one of them. An empty list is absent,
    and matches every tool."""

    tools: list[Key] = Field(default_factory=list[Key], exclude_if=is_empty)
    """Exactly these tools, each by what names it once and for all: its
    template and whose it is. See `shared.permission.tools.Key`.
    Absent when empty, and then any tool."""
    ids: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Of any one of these templates, by id."""
    owners: list[Owner] = Field(default_factory=list[Owner], exclude_if=is_empty)
    """Owned by any one of these: an agent, by name or once and for all;
    or nobody in particular; see `reference.Owner`.
    Absent when empty, and then any owner."""
    creators: list[Creator] = Field(default_factory=list[Creator], exclude_if=is_empty)
    """Made by any one of these, directly: see `civilization.creator.Creator`.
    Absent when empty, and then made by anybody."""
    modes: list[Mode] = Field(default_factory=list[Mode], exclude_if=is_empty)
    """Of an image whose `mode` is any one of these, lazy or eager: see
    `Mode`. Absent when empty, and then either."""
    scopes: list[Scope] = Field(default_factory=list[Scope], exclude_if=is_empty)
    """Of an image whose `scope` is any one of these: see `Scope`. Absent
    when empty, and then any scope."""
    declared: bool | None = Field(default=None, exclude_if=is_none)
    """Whether some agent's last registration declared it, `True`, or
    none did, `False`; absent, either."""
    listed: bool | None = Field(default=None, exclude_if=is_none)
    """Whether some agent's record lists it, `True`, or none does,
    `False`; absent, either."""
    agents: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Had by every one of these agents, by name, either way. Absent when
    empty, and then by any agents, or none."""
    in_use: bool | None = Field(default=None, exclude_if=is_none)
    """Whether its container runs now (the tool has a `run` on its list
    item), `True`, or not, `False`; absent, either."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among the tool's tags, as `tag` put them. Absent
    when empty, and then any tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these among the tool's tags; with `all_tags`, both hold.
    Absent when empty, and then any tags."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The earliest `created` to list, inclusive; absent, no earliest."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest `created` to list, inclusive; absent, no latest."""

    def mixed(self) -> str | None:
        """As a grant's `within`: `tools` names records, and
        `all_tags` and `any_tags` are the tags. Every other member
        narrows. See `shared.permission.Only`."""
        return mixed([bool(self.tools)], bool(self.all_tags) or bool(self.any_tags))
