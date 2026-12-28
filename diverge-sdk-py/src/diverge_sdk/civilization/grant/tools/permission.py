"""One grant's worth over tools."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission.tagging import Tagging
from diverge_sdk.shared.permission.within import Within
from diverge_sdk.shared.permission.tools.over import Over
from diverge_sdk.civilization.endpoints.tools.list.client.request.filter import Filter

__all__ = ["Permission", "PERMISSION", "OverVariant", "TagsVariant"]


class OverVariant(Strict):
    """Over tools that exist: the `Over` actions held, reaching every one
    of them, or only those the `Filter` lets through, read as a test."""

    actions: list[Over]
    """The actions."""
    within: Within[Filter]
    """How far: `"any"`, or the filter as a test."""


class TagsVariant(Strict):
    """Tagging tools: putting tags on, taking them off, or both, reaching
    every one or only those the `Filter` lets through, and touching any
    tag or only the ones listed."""

    actions: list[Tagging]
    """`tag`, `untag`, or both."""
    within: Within[Filter]
    """How far: `"any"`, or the filter as a test."""
    tags: Within[list[str]]
    """Which tags: `"any"`, or only these."""


Permission = Annotated[OverVariant | TagsVariant, Field(union_mode="left_to_right")]
"""What one grant over tools allows, in one of two shapes told apart on
the wire by their very form, as `grant` states them: an object of `Over`
actions and how far they reach; or an object of tagging actions, how far
they reach, and which tags. An object that is neither (an action of one
shape among the other's, a member missing) does not validate. The shapes
are tried in this order, as serde tries them."""

PERMISSION: TypeAdapter[OverVariant | TagsVariant] = TypeAdapter(Permission)
